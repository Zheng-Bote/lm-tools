//! Gemeinsame Aufgaben. Sie kennen nur den Trait `Generator` und sind so ohne Modell testbar.

pub mod ask;
pub mod classify;
pub mod extract;
pub mod summarize;

use crate::engine::{EngineError, Generator, Request};
use serde::de::DeserializeOwned;
pub use summarize::condense;

/// Reserve für Chat-Vorlage, Schlussanweisung und Ungenauigkeit beim Zählen.
const TEMPLATE_RESERVE: usize = 256;
/// Darunter lohnt sich kein Aufruf mehr.
pub const MIN_INPUT: usize = 128;

#[derive(Debug, thiserror::Error)]
pub enum TaskError {
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("the model context of {0} tokens is too small for this task")]
    ContextTooSmall(usize),
    #[error("the model did not return a valid result: {0}")]
    InvalidOutput(String),
}

/// Platz für Text und Antwort neben den Anweisungen in `system`.
#[must_use]
pub fn available(generator: &dyn Generator, system: &str) -> usize {
    generator
        .context_size()
        .saturating_sub(TEMPLATE_RESERVE + generator.count_tokens(system))
}

/// Platz für Eingabetext, wenn `output` Tokens für die Antwort frei bleiben sollen.
pub fn input_budget(
    generator: &dyn Generator,
    system: &str,
    output: usize,
) -> Result<usize, TaskError> {
    let budget = available(generator, system).saturating_sub(output);
    if budget < MIN_INPUT {
        return Err(TaskError::ContextTooSmall(generator.context_size()));
    }
    Ok(budget)
}

/// Erzeugt JSON nach dem Schema der Anfrage und liest es ein.
pub fn generate_json<T: DeserializeOwned>(
    generator: &dyn Generator,
    request: &Request<'_>,
) -> Result<T, TaskError> {
    debug_assert!(request.json_schema.is_some());
    let raw = generator.generate(request)?;
    serde_json::from_str(&raw).map_err(|e| TaskError::InvalidOutput(e.to_string()))
}

/// Ersatz für das Modell in Tests, auch für andere Crates (Feature `testing`).
#[cfg(any(test, feature = "testing"))]
pub mod fake {
    use super::{EngineError, Generator};
    use crate::engine::Request;
    use std::cell::RefCell;

    type Reply = Box<dyn Fn(&Request<'_>) -> String>;

    /// Zählt Wörter als Tokens und merkt sich alle Eingaben.
    pub struct Fake {
        pub context: usize,
        pub reply: Reply,
        pub seen: RefCell<Vec<String>>,
    }

    impl Fake {
        pub fn new(context: usize, reply: impl Fn(&Request<'_>) -> String + 'static) -> Self {
            Self {
                context,
                reply: Box::new(reply),
                seen: RefCell::default(),
            }
        }
    }

    impl Generator for Fake {
        fn generate(&self, request: &Request<'_>) -> Result<String, EngineError> {
            let prompt: usize = [request.system, request.user, request.instruction]
                .iter()
                .map(|part| self.count_tokens(part))
                .sum();
            assert!(prompt + request.max_tokens <= self.context);
            self.seen.borrow_mut().push(request.user.to_owned());
            Ok((self.reply)(request))
        }

        fn count_tokens(&self, text: &str) -> usize {
            text.split_whitespace().count()
        }

        fn context_size(&self) -> usize {
            self.context
        }
    }
}
