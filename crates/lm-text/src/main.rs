//! `lm-text`: Texte mit einem lokalen Modell bearbeiten.

mod tasks;

use clap::{Parser, Subcommand};
use lm_cli::{
    ErrorCode, Failure, Language, LanguageArg, Options, Output, Report, Tool, load_engine,
    read_text,
};
use lm_core::tasks::classify::{self, Category};
use lm_core::tasks::summarize;
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;

/// Texte lokal zusammenfassen, übersetzen, verschlagworten und kategorisieren
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Subcommand)]
enum Command {
    /// Text zusammenfassen
    Summarize {
        /// Textdatei, ohne Angabe wird stdin gelesen
        file: Option<PathBuf>,
    },
    /// Text zwischen Deutsch und Englisch übersetzen
    Translate {
        /// Textdatei, ohne Angabe wird stdin gelesen
        file: Option<PathBuf>,
        /// Zielsprache, ohne Angabe die jeweils andere
        #[arg(long)]
        to: Option<LanguageArg>,
    },
    /// Schlagwörter vergeben
    Tag {
        /// Textdatei, ohne Angabe wird stdin gelesen
        file: Option<PathBuf>,
        /// Höchstzahl der Tags
        #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u8).range(1..=5))]
        max: u8,
    },
    /// Text einer vorgegebenen Kategorie zuordnen
    Categorize {
        /// Textdatei, ohne Angabe wird stdin gelesen
        file: Option<PathBuf>,
        /// Mögliche Kategorien, durch Komma getrennt
        #[arg(long, required = true, value_delimiter = ',')]
        categories: Vec<String>,
    },
    /// Hardware, gefundene Modelle und Auswahl anzeigen
    Models,
}

fn main() -> ExitCode {
    lm_cli::main::<Cli>()
}

impl lm_cli::Cli for Cli {
    const TOOL: Tool = Tool {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
    };

    fn options(&self) -> &Options {
        &self.options
    }

    fn command(&self) -> &'static str {
        match self.command {
            Command::Summarize { .. } => "summarize",
            Command::Translate { .. } => "translate",
            Command::Tag { .. } => "tag",
            Command::Categorize { .. } => "categorize",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        let options = &self.options;
        match &self.command {
            Command::Models => lm_cli::models(options),
            Command::Summarize { file } => {
                let (text, language) = read_text(file.as_deref(), options, report)?;
                let engine = load_engine(options, report)?;
                let summary = summarize::run(&engine, &text, language)?;
                Ok(Output {
                    data: json!({ "summary": summary }),
                    text: summary,
                })
            }
            Command::Translate { file, to } => {
                let (text, from) = read_text(file.as_deref(), options, report)?;
                let to = to.map_or(from.other(), Language::from);
                if from == to {
                    return Err(Failure::new(
                        ErrorCode::Input,
                        format!(
                            "der Text ist bereits in der Zielsprache ({to}); Ausgangssprache mit --lang angeben"
                        ),
                    ));
                }
                let engine = load_engine(options, report)?;
                let translation = tasks::translate::run(&engine, &text, from, to)?;
                Ok(Output {
                    data: json!({ "translation": translation, "from": from, "to": to }),
                    text: translation,
                })
            }
            Command::Tag { file, max } => {
                let (text, language) = read_text(file.as_deref(), options, report)?;
                let engine = load_engine(options, report)?;
                let tags = tasks::tag::run(&engine, &text, language, *max)?;
                Ok(Output {
                    text: tags.join("\n"),
                    data: json!({ "tags": tags }),
                })
            }
            Command::Categorize { file, categories } => {
                let categories = categories_from(categories)?;
                let (text, language) = read_text(file.as_deref(), options, report)?;
                let engine = load_engine(options, report)?;
                let category = classify::run(&engine, &text, language, &categories)?;
                Ok(Output {
                    data: json!({ "category": category }),
                    text: category,
                })
            }
        }
    }
}

fn categories_from(raw: &[String]) -> Result<Vec<Category>, Failure> {
    let mut categories: Vec<String> = Vec::new();
    for name in raw.iter().map(|c| c.trim()).filter(|c| !c.is_empty()) {
        if !categories.iter().any(|known| known == name) {
            categories.push(name.to_owned());
        }
    }
    if categories.len() < 2 {
        return Err(Failure::new(
            ErrorCode::Usage,
            "--categories braucht mindestens zwei verschiedene Kategorien",
        ));
    }
    Ok(categories.into_iter().map(Category::from).collect())
}
