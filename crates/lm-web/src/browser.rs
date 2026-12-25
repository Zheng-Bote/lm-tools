//! Abruf mit Chromium, für Seiten, die ihren Inhalt erst mit JavaScript aufbauen.

use crate::address::{self, require_public};
use crate::{Loaded, WebError};
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::page::Page;
use futures_util::StreamExt as _;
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
    if !allow_local {
        require_public(url)?;
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(load_error)?;
    runtime.block_on(run(url, allow_local))
}

async fn run(url: &Url, allow_local: bool) -> Result<Loaded, WebError> {
    // Eigenes Profil je Aufruf, damit keine Cookies liegen bleiben. Die Sandbox bleibt an.
    let profile = tempfile::tempdir().map_err(load_error)?;
    let config = BrowserConfig::builder()
        .user_data_dir(profile.path())
        .launch_timeout(Duration::from_secs(20))
        .build()
        .map_err(WebError::Browser)?;
    let (mut browser, mut handler) = Browser::launch(config)
        .await
        .map_err(|e| WebError::Browser(e.to_string()))?;
    // Einzelne unbekannte Meldungen des Browsers dürfen die Schleife nicht beenden.
    let events = tokio::spawn(async move { while handler.next().await.is_some() {} });

    let result = timeout(TIME_LIMIT, render(&browser, url, allow_local))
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

async fn render(browser: &Browser, url: &Url, allow_local: bool) -> Result<Loaded, WebError> {
    let page = browser.new_page("about:blank").await.map_err(load_error)?;
    page.goto(url.as_str()).await.map_err(load_error)?;
    page.wait_for_navigation().await.map_err(load_error)?;
    let body = settled_content(&page).await?;

    let status: u16 = page
        .evaluate("performance.getEntriesByType('navigation')[0]?.responseStatus ?? 0")
        .await
        .map_err(load_error)?
        .into_value()
        .unwrap_or(0);
    if status >= 400 {
        return Err(WebError::Status(status));
    }
    let final_url = page
        .url()
        .await
        .map_err(load_error)?
        .unwrap_or_else(|| url.to_string());
    if !allow_local {
        // Eine Weiterleitung kann auf eine lokale Adresse geführt haben.
        require_public(&address::parse(&final_url)?)?;
    }
    Ok(Loaded {
        url: final_url,
        body,
        is_html: true,
    })
}

/// Wartet, bis die Seite nicht mehr wächst, statt eine feste Zeit zu schlafen.
async fn settled_content(page: &Page) -> Result<String, WebError> {
    let mut content = page.content().await.map_err(load_error)?;
    for _ in 0..MAX_POLLS {
        sleep(POLL).await;
        let next = page.content().await.map_err(load_error)?;
        let settled = next.len() == content.len();
        content = next;
        if settled {
            break;
        }
    }
    Ok(content)
}
