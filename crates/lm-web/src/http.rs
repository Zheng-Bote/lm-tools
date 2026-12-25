//! Einfacher Abruf ohne Browser.

use crate::address::{AddressError, is_public};
use crate::{Loaded, WebError};
use std::time::Duration;
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, ResponseExt as _};
use url::Url;

const TIME_LIMIT: Duration = Duration::from_secs(30);
const MAX_BYTES: u64 = 20 * 1024 * 1024;

/// Prüft jede Adresse unmittelbar vor der Verbindung. Das gilt so auch für
/// Weiterleitungen und für Namen, die beim zweiten Nachschlagen woandershin zeigen.
#[derive(Debug, Default)]
struct PublicOnly(DefaultResolver);

impl Resolver for PublicOnly {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let addresses = self.0.resolve(uri, config, timeout)?;
        if addresses.iter().all(|address| is_public(address.ip())) {
            Ok(addresses)
        } else {
            let host = uri.host().unwrap_or_default().to_owned();
            Err(ureq::Error::Other(Box::new(AddressError::Local(host))))
        }
    }
}

pub fn load(url: &Url, allow_local: bool) -> Result<Loaded, WebError> {
    let config = Agent::config_builder()
        .timeout_global(Some(TIME_LIMIT))
        .user_agent(concat!("lm-web/", env!("CARGO_PKG_VERSION")))
        .accept("text/html,application/xhtml+xml,text/markdown,text/plain;q=0.9")
        .build();
    let agent = if allow_local {
        Agent::new_with_config(config)
    } else {
        Agent::with_parts(config, DefaultConnector::default(), PublicOnly::default())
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
            Ok(address) => WebError::Address(*address),
            Err(other) => WebError::Load(other.to_string()),
        },
        other => WebError::Load(other.to_string()),
    }
}
