//! `lm-text`: Texte mit einem lokalen Modell bearbeiten.

mod tasks;

use clap::{Args, Parser, Subcommand};
use lm_cli::{
    ErrorCode, Failure, InputLanguage, Language, LanguageArg, Options, Output, Report, Tool,
    load_engine, read_text,
};
use lm_core::tasks::classify::{self, Category};
use lm_core::tasks::summarize;
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;

/// Summarize, translate, tag, and categorize texts locally
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Args)]
struct Input {
    /// Text file, reads stdin if omitted
    file: Option<PathBuf>,
    #[command(flatten)]
    language: InputLanguage,
}

impl Input {
    fn read(&self, report: &mut Report) -> Result<(String, Language), Failure> {
        read_text(self.file.as_deref(), &self.language, report)
    }
}

#[derive(Subcommand)]
enum Command {
    /// Summarize a text
    Summarize {
        #[command(flatten)]
        input: Input,
    },
    /// Translate a text between German and English
    Translate {
        #[command(flatten)]
        input: Input,
        /// Target language, by default the other one
        #[arg(long)]
        to: Option<LanguageArg>,
    },
    /// Assign tags
    Tag {
        #[command(flatten)]
        input: Input,
        /// Maximum number of tags
        #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u8).range(1..=5))]
        max: u8,
    },
    /// Assign a text to one of the given categories
    Categorize {
        #[command(flatten)]
        input: Input,
        /// Possible categories, separated by commas
        #[arg(long, required = true, value_delimiter = ',')]
        categories: Vec<String>,
    },
    /// Show hardware, models found, and the selection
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
            Command::Summarize { input } => {
                let (text, language) = input.read(report)?;
                let engine = load_engine(options, report)?;
                let summary = summarize::run(&engine, &text, language)?;
                Ok(Output {
                    data: json!({ "summary": summary }),
                    text: summary,
                })
            }
            Command::Translate { input, to } => {
                let (text, from) = input.read(report)?;
                let to = to.map_or(from.other(), Language::from);
                if from == to {
                    return Err(Failure::new(
                        ErrorCode::Input,
                        format!(
                            "the text is already in the target language ({to}); set the source language with --lang"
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
            Command::Tag { input, max } => {
                let (text, language) = input.read(report)?;
                let engine = load_engine(options, report)?;
                let tags = tasks::tag::run(&engine, &text, language, *max)?;
                Ok(Output {
                    text: tags.join("\n"),
                    data: json!({ "tags": tags }),
                })
            }
            Command::Categorize { input, categories } => {
                let categories = categories_from(categories)?;
                let (text, language) = input.read(report)?;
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
            "--categories needs at least two different categories",
        ));
    }
    Ok(categories.into_iter().map(Category::from).collect())
}
