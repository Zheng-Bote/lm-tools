//! Abruf mit Chromium, für Seiten, die ihren Inhalt erst mit JavaScript aufbauen.

use crate::address::{Policy, is_public, require_public};
use crate::http::MAX_BYTES;
use crate::proxy::Proxy;
use crate::{Loaded, WebError};
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::cdp::browser_protocol::page::GetFrameTreeParams;
use chromiumoxide::page::Page;
use futures_util::StreamExt as _;
use serde::Deserialize;
use std::time::Duration;
use tokio::time::{sleep, timeout};
use url::Url;

const TIME_LIMIT: Duration = Duration::from_secs(45);
/// So oft wird geprüft, ob sich die Seite noch verändert.
const POLL: Duration = Duration::from_millis(500);
const MAX_POLLS: usize = 12;

fn load_error(error: impl std::fmt::Display) -> WebError {
    WebError::Load(error.to_string())
}

pub fn load(url: &Url, allow_local: bool) -> Result<Loaded, WebError> {
    if allow_local {
        return load_with(url, None);
    }
    require_public(url)?;
    load_with(url, Some(is_public))
}

fn load_with(url: &Url, policy: Option<Policy>) -> Result<Loaded, WebError> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(load_error)?;
    let result = runtime.block_on(run(url, policy));
    // Nicht auf eine hängende Namensauflösung warten.
    runtime.shutdown_background();
    result
}

async fn run(url: &Url, policy: Option<Policy>) -> Result<Loaded, WebError> {
    // Eigenes Profil je Aufruf, damit keine Cookies liegen bleiben. Die Sandbox bleibt an.
    let profile = tempfile::tempdir().map_err(load_error)?;
    let mut config = BrowserConfig::builder()
        .user_data_dir(profile.path())
        .respect_https_errors()
        // Sonst sperrt Chromium Seiten, die es nur unverschlüsselt gibt.
        .disable_https_first()
        .launch_timeout(Duration::from_secs(20));
    let proxy = if let Some(policy) = policy {
        let proxy = Proxy::start(policy).await.map_err(load_error)?;
        config = config
            .arg(("proxy-server", format!("http://{}", proxy.address).as_str()))
            // Ohne das ginge Chromium für localhost am Proxy vorbei.
            .arg(("proxy-bypass-list", "<-loopback>"))
            .arg(("force-webrtc-ip-handling-policy", "disable_non_proxied_udp"));
        Some(proxy)
    } else {
        None
    };
    let config = config.build().map_err(WebError::Browser)?;
    let (mut browser, mut handler) = Browser::launch(config)
        .await
        .map_err(|e| WebError::Browser(e.to_string()))?;
    // Einzelne unbekannte Meldungen des Browsers dürfen die Schleife nicht beenden.
    let events = tokio::spawn(async move { while handler.next().await.is_some() {} });

    let result = timeout(TIME_LIMIT, render(&browser, url, proxy.as_ref()))
        .await
        .unwrap_or(Err(WebError::Timeout(TIME_LIMIT.as_secs())));

    // Auch nach Fehlern beenden, sonst bliebe Chromium im Hintergrund stehen.
    let closed = timeout(Duration::from_secs(5), async {
        browser.close().await.is_ok() && browser.wait().await.is_ok()
    })
    .await;
    if closed != Ok(true) {
        browser.kill().await;
    }
    events.abort();
    result
}

/// Adresse, Status und Inhalt aus einem Aufruf, damit sie zum selben Dokument gehören.
#[derive(Deserialize)]
struct Snapshot {
    url: String,
    status: u16,
    length: u64,
    html: Option<String>,
}

async fn render(browser: &Browser, url: &Url, proxy: Option<&Proxy>) -> Result<Loaded, WebError> {
    let page = browser.new_page("about:blank").await.map_err(load_error)?;
    let result = visit(&page, url).await;
    // Ein gesperrtes Hauptdokument meldet Chromium nur als allgemeinen Fehler oder
    // Status 403. Gesperrte Bilder und Skripte zählen hier nicht.
    if let (Err(WebError::Load(_) | WebError::Status(403)), Some(proxy)) = (&result, proxy)
        && let Some(host) = document_host(&page).await
        && proxy.has_blocked(&host)
    {
        return Err(WebError::Redirect(host));
    }
    result
}

/// Rechnername des Hauptdokuments, auch wenn stattdessen eine Fehlerseite steht.
async fn document_host(page: &Page) -> Option<String> {
    let tree = page.execute(GetFrameTreeParams::default()).await.ok()?;
    let frame = &tree.result.frame_tree.frame;
    let address = frame.unreachable_url.as_ref().unwrap_or(&frame.url);
    Some(Url::parse(address).ok()?.host_str()?.to_owned())
}

async fn visit(page: &Page, url: &Url) -> Result<Loaded, WebError> {
    page.goto(url.as_str()).await.map_err(load_error)?;
    page.wait_for_navigation().await.map_err(load_error)?;

    // Warten, bis die Seite nicht mehr wächst, statt eine feste Zeit zu schlafen.
    let mut last = snapshot(page).await;
    for _ in 0..MAX_POLLS {
        sleep(POLL).await;
        let next = snapshot(page).await;
        let settled =
            matches!((&last, &next), (Ok(a), Ok(b)) if a.url == b.url && a.length == b.length);
        last = next;
        if settled {
            break;
        }
    }
    let Snapshot {
        url,
        status,
        length,
        html,
    } = last?;
    match status {
        // Fehlerseiten des Browsers haben keinen Status.
        0 => Err(WebError::Load("no answer from the server".to_owned())),
        400.. => Err(WebError::Status(status)),
        _ => Ok(Loaded {
            url,
            body: html.ok_or(WebError::TooLarge(length))?,
            is_html: true,
        }),
    }
}

/// Schlägt fehl, solange die Seite gerade zu einer anderen wechselt.
async fn snapshot(page: &Page) -> Result<Snapshot, WebError> {
    let script = format!(
        "(() => {{
            const html = document.documentElement?.outerHTML ?? '';
            const entry = performance.getEntriesByType('navigation')[0];
            return {{
                url: location.href,
                status: entry?.responseStatus ?? 0,
                length: html.length,
                html: html.length > {MAX_BYTES} ? null : html,
            }};
        }})()"
    );
    page.evaluate(script)
        .await
        .map_err(load_error)?
        .into_value()
        .map_err(load_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{only_v4, sites};

    #[test]
    #[ignore = "braucht Chrome oder Chromium"]
    fn chromium_cannot_reach_blocked_addresses() {
        let (allowed, hits) = sites();
        for path in ["/redirect", "/script-redirect", "/tls-redirect"] {
            let url = Url::parse(&format!("{allowed}{path}")).unwrap();
            let result = load_with(&url, Some(only_v4));
            assert!(matches!(result, Err(WebError::Redirect(_))), "{path}");
        }
        let url = Url::parse(&format!("{allowed}/embedded")).unwrap();
        let page = load_with(&url, Some(only_v4)).unwrap();
        assert!(page.body.contains("skript lief"), "{}", page.body);
        // Hier ist nur ein Bild gesperrt, das Hauptdokument antwortet selbst mit 403.
        let forbidden = Url::parse(&format!("{allowed}/embedded-then-403")).unwrap();
        let result = load_with(&forbidden, Some(only_v4));
        assert!(matches!(result, Err(WebError::Status(403))));
        assert_eq!(hits(), 0);
        // Gegenprobe: Ohne Schutz kommt die Seite an.
        assert!(load_with(&url, None).is_ok());
        assert!(hits() > 0);
    }
}
