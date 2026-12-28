//! Fragen an den Inhalt einer Seite (nutzt die gemeinsame Zitatprüfung aus `lm-core`).

use lm_core::engine::Generator;
use lm_core::language::Language;
use lm_core::tasks::{TaskError, ask};

pub use lm_core::tasks::ask::Answer;

pub fn run(
    generator: &dyn Generator,
    text: &str,
    question: &str,
    language: Language,
) -> Result<Answer, TaskError> {
    ask::run(generator, text, question, language)
}
