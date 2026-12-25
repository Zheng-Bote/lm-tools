//! Einfacher Abruf ohne Browser.

use crate::address::{AddressError, Policy, is_public, require_public};
use crate::{Loaded, WebError};
use std::time::Duration;
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, ResponseExt as _};
use url::Url;

const TIME_LIMIT: Duration = Duration::from_secs(30);
pub const MAX_BYTES: u64 = 20 * 1024 * 1024;

/// Prüft jede Adresse unmittelbar vor der Verbindung. Das gilt so auch für
/// Weiterleitungen und für Namen, die beim zweiten Nachschlagen woandershin zeigen.
#[derive(Debug)]
struct Checked {
    resolver: DefaultResolver,
    allowed: Policy,
}

impl Resolver for Checked {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let addresses = self.resolver.resolve(uri, config, timeout)?;
        if addresses.iter().all(|address| (self.allowed)(address.ip())) {
            Ok(addresses)
        } else {
            let host = uri.host().unwrap_or_default().to_owned();
            Err(ureq::Error::Other(Box::new(AddressError::Local(host))))
        }
    }
}

pub fn load(url: &Url, allow_local: bool) -> Result<Loaded, WebError> {
    if allow_local {
        return load_with(url, None);
    }
    require_public(url)?;
    load_with(url, Some(is_public))
}

fn load_with(url: &Url, policy: Option<Policy>) -> Result<Loaded, WebError> {
    let config = Agent::config_builder()
        .timeout_global(Some(TIME_LIMIT))
        .user_agent(concat!("lm-web/", env!("CARGO_PKG_VERSION")))
        .accept("text/html,application/xhtml+xml,text/markdown,text/plain;q=0.9");
    let agent = if let Some(allowed) = policy {
        // Ein Proxy aus der Umgebung würde die Namen selbst auflösen, ungeprüft.
        let config = config.proxy(None).build();
        let resolver = Checked {
            resolver: DefaultResolver::default(),
            allowed,
        };
        Agent::with_parts(config, DefaultConnector::default(), resolver)
    } else {
        Agent::new_with_config(config.build())
    };
    let mut response = agent.get(url.as_str()).call().map_err(classify)?;
    let final_url = response.get_uri().to_string();
    let mime = response
        .body()
        .mime_type()
        .unwrap_or("text/html")
        .to_lowercase();
    let is_html = match mime.as_str() {
        "text/html" | "application/xhtml+xml" => true,
        "text/plain" | "text/markdown" => false,
        _ => return Err(WebError::Unsupported(mime)),
    };
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_BYTES)
        .lossy_utf8(true)
        .read_to_string()
        .map_err(classify)?;
    Ok(Loaded {
        url: final_url,
        body,
        is_html,
    })
}

fn classify(error: ureq::Error) -> WebError {
    match error {
        ureq::Error::StatusCode(status) => WebError::Status(status),
        ureq::Error::Other(inner) => match inner.downcast::<AddressError>() {
            Ok(address) => match *address {
                // Die eingegebene Adresse ist geprüft, also war es eine Weiterleitung.
                AddressError::Local(host) => WebError::Redirect(host),
                other => WebError::Address(other),
            },
            Err(other) => WebError::Load(other.to_string()),
        },
        other => WebError::Load(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{only_v4, sites};

    #[test]
    fn redirects_to_blocked_addresses_are_refused() {
        let (allowed, hits) = sites();
        let url = Url::parse(&format!("{allowed}/redirect")).unwrap();
        let result = load_with(&url, Some(only_v4));
        assert!(matches!(result, Err(WebError::Redirect(_))));
        assert_eq!(hits(), 0);
        // Gegenprobe: Ohne Schutz kommt die Anfrage an.
        assert!(load_with(&url, None).is_ok());
        assert_eq!(hits(), 1);
    }
}
