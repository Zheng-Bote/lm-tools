//! `lm-web`: Webseiten laden und mit einem lokalen Modell auswerten.

mod address;
mod ask;
mod browser;
mod extract;
mod http;
mod proxy;
#[cfg(test)]
mod testing;

use address::AddressError;
use clap::{Args, Parser, Subcommand};
use extract::Document;
use lm_cli::{
    ErrorCode, Failure, Language, LanguageArg, Options, Output, Report, Tool, load_engine,
};
use lm_core::tasks::summarize;
use serde_json::json;
use std::process::ExitCode;

/// Eine geladene Seite, noch unverarbeitet.
pub struct Loaded {
    /// Adresse nach allen Weiterleitungen.
    pub url: String,
    pub body: String,
    pub is_html: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum WebError {
    #[error(transparent)]
    Address(#[from] AddressError),
    #[error("die Seite führt zu {0}, einer lokalen oder privaten Adresse")]
    Redirect(String),
    #[error("die Seite ist mit {0} Zeichen zu groß")]
    TooLarge(u64),
    #[error("die Seite ist zu tief verschachtelt oder zu aufwendig")]
    TooComplex,
    #[error("der Server antwortet mit HTTP {0}")]
    Status(u16),
    #[error("die Seite lässt sich nicht laden: {0}")]
    Load(String),
    #[error("Chromium lässt sich nicht starten, ist es installiert? {0}")]
    Browser(String),
    #[error("die Seite war nach {0} Sekunden nicht geladen")]
    Timeout(u64),
    #[error("Inhalte vom Typ {0} werden nicht unterstützt")]
    Unsupported(String),
    #[error("die Seite enthält keinen Text, vielleicht hilft --js")]
    Empty,
}

impl From<WebError> for Failure {
    fn from(error: WebError) -> Self {
        let code = match error {
            WebError::Address(AddressError::Unresolved(_))
            | WebError::Redirect(_)
            | WebError::Status(_)
            | WebError::Load(_)
            | WebError::Browser(_)
            | WebError::Timeout(_) => ErrorCode::External,
            WebError::Address(_) => ErrorCode::Usage,
            WebError::Unsupported(_)
            | WebError::Empty
            | WebError::TooLarge(_)
            | WebError::TooComplex => ErrorCode::Input,
        };
        Self::new(code, error)
    }
}

/// Webseiten als Markdown laden, zusammenfassen und befragen
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Args)]
struct Source {
    /// Adresse der Seite mit http:// oder https://
    url: String,
    /// Mit Chromium laden, für Seiten, die JavaScript brauchen
    #[arg(long)]
    js: bool,
    /// Auch lokale und private Adressen erlauben
    #[arg(long)]
    allow_local: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Hauptinhalt als Markdown ausgeben, ohne Modell
    Fetch {
        #[command(flatten)]
        source: Source,
    },
    /// Seite zusammenfassen
    Summarize {
        #[command(flatten)]
        source: Source,
        /// Sprache der Zusammenfassung
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Frage nur aus dem Inhalt der Seite beantworten
    Ask {
        #[command(flatten)]
        source: Source,
        question: String,
        /// Sprache der Antwort
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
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
            Command::Fetch { .. } => "fetch",
            Command::Summarize { .. } => "summarize",
            Command::Ask { .. } => "ask",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => lm_cli::models(&self.options),
            Command::Fetch { source } => {
                let page = load(source, &self.options, report)?;
                let text = if page.title.is_empty() {
                    page.markdown.clone()
                } else {
                    format!("# {}\n\n{}", page.title, page.markdown)
                };
                Ok(Output {
                    text,
                    data: json!({
                        "url": page.url, "title": page.title, "markdown": page.markdown
                    }),
                })
            }
            Command::Summarize { source, to } => {
                let page = load(source, &self.options, report)?;
                let engine = load_engine(&self.options, report)?;
                let summary = summarize::run(&engine, &page.plain, (*to).into())?;
                Ok(Output {
                    data: json!({ "url": page.url, "title": page.title, "summary": summary }),
                    text: summary,
                })
            }
            Command::Ask {
                source,
                question,
                to,
            } => {
                let page = load(source, &self.options, report)?;
                let engine = load_engine(&self.options, report)?;
                let text = format!("{}\n\n{}", page.title, page.plain);
                let answer = ask::run(&engine, &text, question, (*to).into())?;
                if answer.discarded {
                    report
                        .warnings
                        .push("Antworten ohne belegende Textstelle wurden verworfen".to_owned());
                }
                let text = match &answer.text {
                    // Mit Belegen sieht man sofort, ob die Antwort zur Frage passt.
                    Some(text) => format!("{text}\n\nBelege:\n> {}", quoted(&answer.quotes)),
                    None => "Die Seite enthält dazu nichts.".to_owned(),
                };
                Ok(Output {
                    data: json!({
                        "url": page.url, "title": page.title,
                        "found": answer.text.is_some(), "answer": answer.text,
                        "quotes": answer.quotes
                    }),
                    text,
                })
            }
        }
    }
}

fn quoted(quotes: &[String]) -> String {
    quotes.join("\n\n").replace('\n', "\n> ")
}

fn load(source: &Source, options: &Options, report: &mut Report) -> Result<Document, Failure> {
    let url = address::parse(&source.url).map_err(WebError::from)?;
    let loaded = if source.js {
        browser::load(&url, source.allow_local)?
    } else {
        http::load(&url, source.allow_local)?
    };
    let page = extract::extract(loaded)?;
    if page.whole_page {
        report.warnings.push(
            "kein Hauptinhalt erkannt, die Ausgabe enthält die ganze Seite samt Menüs".to_owned(),
        );
    }
    report.meta.language = options
        .lang
        .map(Into::into)
        .or_else(|| Language::detect(&page.plain));
    Ok(page)
}
