//! Quellen-geerdete Synthese über geladene Vault-Kapitel mit geprüften Zitaten.

use crate::vault::Loaded;
use lm_core::engine::Generator;
use lm_core::language::Language;
use lm_core::tasks::{TaskError, ask};
use serde::Serialize;

/// Ein gegen den Kapiteltext verifiziertes Zitat samt Quelle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CitedQuote {
    pub quote: String,
    pub path: String,
    pub heading: Option<String>,
    pub result: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct VaultAnswer {
    pub text: Option<String>,
    pub quotes: Vec<CitedQuote>,
    pub discarded: bool,
}

/// Beantwortet `question` ausschließlich aus den geladenen `chapters`.
pub fn run(
    generator: &dyn Generator,
    chapters: &[Loaded],
    question: &str,
    language: Language,
) -> Result<VaultAnswer, TaskError> {
    let sources: Vec<&str> = chapters.iter().map(|c| c.content.as_str()).collect();
    let answer = ask::run_sources(generator, &sources, question, language)?;
    let quotes = answer
        .quotes
        .into_iter()
        .filter_map(|item| {
            let chapter = chapters.get(item.source_index)?;
            Some(CitedQuote {
                quote: item.quote,
                path: chapter.path.clone(),
                heading: chapter.heading.clone(),
                result: chapter.result,
            })
        })
        .collect();
    Ok(VaultAnswer {
        text: answer.text,
        quotes,
        discarded: answer.discarded,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lm_core::tasks::fake::Fake;
    use serde_json::json;

    #[test]
    fn attaches_path_and_heading_to_verified_quotes() {
        let chapters = vec![
            Loaded {
                result: 1,
                path: "notes/a.md".to_owned(),
                heading: Some("Setup".to_owned()),
                content: "Der Server lauscht auf Port 9000.".to_owned(),
            },
            Loaded {
                result: 2,
                path: "notes/b.md".to_owned(),
                heading: None,
                content: "Keine Details.".to_owned(),
            },
        ];
        let fake = Fake::new(4096, |request| {
            if request.user.contains("9000") {
                json!({
                    "quotes": ["lauscht auf Port 9000"],
                    "found": true,
                    "answer": "Port 9000"
                })
                .to_string()
            } else {
                json!({ "quotes": [], "found": false, "answer": "" }).to_string()
            }
        });
        let result = run(&fake, &chapters, "Welcher Port?", Language::De).unwrap();
        assert_eq!(result.text.as_deref(), Some("Port 9000"));
        assert_eq!(
            result.quotes,
            vec![CitedQuote {
                quote: "lauscht auf Port 9000".to_owned(),
                path: "notes/a.md".to_owned(),
                heading: Some("Setup".to_owned()),
                result: 1,
            }]
        );
    }
}
