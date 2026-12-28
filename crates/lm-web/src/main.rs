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
    ErrorCode, Failure, InputGuard, InputLanguage, Language, LanguageArg, Options, Output, Report,
    Tool, check_input, load_engine,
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
    #[error("the page leads to {0}, a local or private address")]
    Redirect(String),
    #[error("the page of {0} characters is too large")]
    TooLarge(u64),
    #[error("the page is nested too deeply or too complex")]
    TooComplex,
    #[error("the server answered with HTTP {0}")]
    Status(u16),
    #[error("cannot load the page: {0}")]
    Load(String),
    #[error("cannot start Chromium, is it installed? {0}")]
    Browser(String),
    #[error("the page did not load within {0} seconds")]
    Timeout(u64),
    #[error("content of type {0} is not supported")]
    Unsupported(String),
    #[error("the page contains no text, --js may help")]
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

/// Load web pages as Markdown, summarize them, and ask questions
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
    /// Address of the page with http:// or https://
    url: String,
    /// Load with Chromium, for pages that need JavaScript
    #[arg(long)]
    js: bool,
    /// Also allow local and private addresses
    #[arg(long)]
    allow_local: bool,
    #[command(flatten)]
    input: InputLanguage,
}

#[derive(Subcommand)]
enum Command {
    /// Print the main content as Markdown, without a model
    Fetch {
        #[command(flatten)]
        source: Source,
    },
    /// Summarize a page
    Summarize {
        #[command(flatten)]
        source: Source,
        #[command(flatten)]
        guard: InputGuard,
        /// Language of the summary
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Answer a question only from the content of the page
    Ask {
        #[command(flatten)]
        source: Source,
        /// Question about the page
        question: String,
        #[command(flatten)]
        guard: InputGuard,
        /// Language of the answer
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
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
                let page = load(source, report)?;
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
            Command::Summarize { source, guard, to } => {
                let page = load(source, report)?;
                check_input(&page.plain, guard, report)?;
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
                guard,
                to,
            } => {
                let page = load(source, report)?;
                let text = format!("{}\n\n{}", page.title, page.plain);
                check_input(&text, guard, report)?;
                let engine = load_engine(&self.options, report)?;
                let answer = ask::run(&engine, &text, question, (*to).into())?;
                if answer.discarded {
                    report
                        .warnings
                        .push("answers without a supporting quote were discarded".to_owned());
                }
                let text = match &answer.text {
                    // Mit Belegen sieht man sofort, ob die Antwort zur Frage passt.
                    Some(text) => format!("{text}\n\nQuotes:\n> {}", quoted(&answer.quotes)),
                    None => "The page says nothing about this.".to_owned(),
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

fn load(source: &Source, report: &mut Report) -> Result<Document, Failure> {
    let url = address::parse(&source.url).map_err(WebError::from)?;
    let loaded = if source.js {
        browser::load(&url, source.allow_local)?
    } else {
        http::load(&url, source.allow_local)?
    };
    let page = extract::extract(loaded)?;
    if page.whole_page {
        report.warnings.push(
            "no main content detected, the output contains the whole page including menus"
                .to_owned(),
        );
    }
    report.meta.language = source
        .input
        .lang
        .map(Into::into)
        .or_else(|| Language::detect(&page.plain));
    Ok(page)
}
