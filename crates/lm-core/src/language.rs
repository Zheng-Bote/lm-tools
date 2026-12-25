//! Deutsch und Englisch: Erkennung und Benennung.

use serde::Serialize;
use std::fmt;
use whatlang::{Detector, Lang};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    De,
    En,
}

impl Language {
    /// Erkennt, welche der beiden Sprachen besser passt. `None` bei Text ohne Buchstaben.
    #[must_use]
    pub fn detect(text: &str) -> Option<Self> {
        match Detector::with_allowlist(vec![Lang::Deu, Lang::Eng]).detect_lang(text)? {
            Lang::Deu => Some(Self::De),
            _ => Some(Self::En),
        }
    }

    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::De => Self::En,
            Self::En => Self::De,
        }
    }

    /// Englischer Name für die Prompts.
    #[must_use]
    pub fn english_name(self) -> &'static str {
        match self {
            Self::De => "German",
            Self::En => "English",
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::De => "de",
            Self::En => "en",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_both_languages() {
        let de = "Der Zug fährt heute leider nicht, weil die Strecke gesperrt ist.";
        let en = "The train is not running today because the line is closed.";
        assert_eq!(Language::detect(de), Some(Language::De));
        assert_eq!(Language::detect(en), Some(Language::En));
        assert_eq!(Language::detect("123 456"), None);
    }
}
