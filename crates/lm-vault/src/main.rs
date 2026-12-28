//! `lm-vault`: Markdown-Vault über den MCP-Server `md-mcp` durchsuchen und Kapitel laden.

mod ask;
mod chapter;
mod mcp;
mod vault;

use ask::CitedQuote;
use clap::{Args, Parser, Subcommand};
use lm_cli::{ErrorCode, Failure, LanguageArg, Options, Output, Report, Tool, load_engine};
use mcp::Client;
use serde_json::json;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;
use vault::{Hit, Loaded};

/// Search a Markdown vault via the MCP server md-mcp and load chapters
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    server: Server,
    #[command(flatten)]
    options: Options,
}

#[derive(Args)]
struct Server {
    /// Vault with the md-indexer index, by default the current directory
    #[arg(long, global = true, env = "LM_VAULT", value_name = "PATH")]
    vault: Option<PathBuf>,
    /// Use this index file instead of the vault's
    #[arg(long, global = true, value_name = "FILE")]
    db: Option<PathBuf>,
    /// Program of the MCP server
    #[arg(
        long,
        global = true,
        env = "LM_MD_MCP",
        value_name = "PROGRAM",
        default_value = "md-mcp"
    )]
    server: PathBuf,
    /// Seconds to wait for each answer of the server
    #[arg(long, global = true, value_name = "SECONDS", default_value_t = 300,
          value_parser = clap::value_parser!(u64).range(1..=86_400))]
    timeout: u64,
}

#[derive(Subcommand)]
enum Command {
    /// Full-text search (FTS5), fast and without Ollama
    Search {
        /// Search terms in FTS5 syntax, such as '"C++" AND template'
        query: String,
        #[command(flatten)]
        load: Load,
    },
    /// Hybrid search with full text, vectors, and knowledge graph, needs Ollama
    Retrieve {
        /// Question or topic
        question: String,
        /// Search only in this folder or pattern, repeatable
        #[arg(long, value_name = "PATH")]
        scope_path: Vec<String>,
        /// Only documents with this tag, repeatable
        #[arg(long, value_name = "TAG")]
        scope_tag: Vec<String>,
        /// Answer mode from the prompt collection of md-indexer
        #[arg(long, value_name = "ID")]
        mode: Option<String>,
        #[command(flatten)]
        load: Load,
    },
    /// Answer a question from matching vault chapters with verified citations
    Ask {
        /// Question about the vault
        question: String,
        /// Use full-text search (FTS5) instead of hybrid retrieve, without Ollama
        #[arg(long, conflicts_with_all = ["scope_path", "scope_tag", "mode"])]
        fts: bool,
        /// Search only in this folder or pattern, repeatable
        #[arg(long, value_name = "PATH")]
        scope_path: Vec<String>,
        /// Only documents with this tag, repeatable
        #[arg(long, value_name = "TAG")]
        scope_tag: Vec<String>,
        /// Answer mode from the prompt collection of md-indexer
        #[arg(long, value_name = "ID")]
        mode: Option<String>,
        /// Maximum number of hits
        #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u8).range(1..=100))]
        limit: u8,
        /// Load longer chapters without their subsections
        #[arg(long, value_name = "CHARS", default_value_t = 100_000)]
        max_chars: usize,
        /// Language of the answer
        #[arg(long, default_value_t = LanguageArg::De)]
        to: LanguageArg,
    },
    /// Show hardware, models found, and the selection
    Models,
}

#[derive(Args)]
struct Load {
    /// Maximum number of hits
    #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u8).range(1..=100))]
    limit: u8,
    /// Load the chapters of the hits in order and print them
    #[arg(long)]
    chapters: bool,
    /// Load the chapters of the hits and save them to this Markdown file
    #[arg(long, short, value_name = "FILE.md")]
    output: Option<PathBuf>,
    /// Overwrite an existing file
    #[arg(long, requires = "output")]
    force: bool,
    /// Load longer chapters without their subsections
    #[arg(long, value_name = "CHARS", default_value_t = 100_000)]
    max_chars: usize,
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
            Command::Search { .. } => "search",
            Command::Retrieve { .. } => "retrieve",
            Command::Ask { .. } => "ask",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => return lm_cli::models(&self.options),
            Command::Ask {
                question,
                fts,
                scope_path,
                scope_tag,
                mode,
                limit,
                max_chars,
                to,
            } => {
                if question.trim().is_empty() {
                    return Err(Failure::new(ErrorCode::Usage, "the question is empty"));
                }
                let mut client = self.server.connect(self.options.verbose)?;
                let limit = usize::from(*limit);
                let mut hits = if *fts {
                    vault::search(&mut client, question, limit)?
                } else {
                    vault::retrieve(
                        &mut client,
                        question,
                        scope_path,
                        scope_tag,
                        mode.as_deref(),
                    )?
                };
                hits.truncate(limit);
                if hits.is_empty() {
                    return Ok(ask_output(question, None, &[], &hits));
                }
                let chapters = vault::load(&mut client, &hits, *max_chars, &mut report.warnings)?;
                if chapters.is_empty() {
                    return Ok(ask_output(question, None, &[], &hits));
                }
                let engine = load_engine(&self.options, report)?;
                let answer = ask::run(&engine, &chapters, question, (*to).into())?;
                if answer.discarded {
                    report
                        .warnings
                        .push("answers without a supporting quote were discarded".to_owned());
                }
                return Ok(ask_output(
                    question,
                    answer.text.as_deref(),
                    &answer.quotes,
                    &hits,
                ));
            }
            Command::Search { .. } | Command::Retrieve { .. } => {}
        }

        let (query, load) = match &self.command {
            Command::Search { query, load } => (query, load),
            Command::Retrieve { question, load, .. } => (question, load),
            Command::Ask { .. } | Command::Models => {
                return Err(Failure::new(ErrorCode::Internal, "unexpected command"));
            }
        };
        if query.trim().is_empty() {
            return Err(Failure::new(ErrorCode::Usage, "the search query is empty"));
        }
        // Vor der Suche prüfen, sie kann lange dauern.
        if let Some(path) = &load.output {
            check_target(path, load.force)?;
        }

        let mut client = self.server.connect(self.options.verbose)?;
        let limit = usize::from(load.limit);
        let mut hits = match &self.command {
            Command::Search { .. } => vault::search(&mut client, query, limit)?,
            Command::Retrieve {
                scope_path,
                scope_tag,
                mode,
                ..
            } => vault::retrieve(&mut client, query, scope_path, scope_tag, mode.as_deref())?,
            Command::Ask { .. } | Command::Models => {
                return Err(Failure::new(ErrorCode::Internal, "unexpected command"));
            }
        };
        hits.truncate(limit);

        let chapters = if load.chapters || load.output.is_some() {
            Some(vault::load(
                &mut client,
                &hits,
                load.max_chars,
                &mut report.warnings,
            )?)
        } else {
            None
        };
        finish(query, &hits, chapters.as_deref(), load, report)
    }
}

impl Server {
    fn connect(&self, verbose: bool) -> Result<Client, Failure> {
        let mut args: Vec<OsString> = Vec::new();
        for (name, value) in [("--vault", &self.vault), ("--db", &self.db)] {
            if let Some(value) = value {
                args.extend([name.into(), value.into()]);
            }
        }
        Client::start(
            &self.server,
            &args,
            Duration::from_secs(self.timeout),
            verbose,
        )
    }
}

fn finish(
    query: &str,
    hits: &[Hit],
    chapters: Option<&[Loaded]>,
    load: &Load,
    report: &mut Report,
) -> Result<Output, Failure> {
    let mut saved = None;
    let text = match (chapters, &load.output) {
        (None, _) => list(hits),
        (Some([]), None) => "No chapters found".to_owned(),
        (Some([]), Some(path)) => {
            report
                .warnings
                .push(format!("{} not written", path.display()));
            "No chapters found".to_owned()
        }
        (Some(chapters), None) => markdown(query, hits, chapters),
        (Some(chapters), Some(path)) => {
            save(path, &markdown(query, hits, chapters), load.force)?;
            saved = Some(path);
            format!("{} chapters saved: {}", chapters.len(), path.display())
        }
    };
    Ok(Output {
        text,
        data: json!({
            "query": query,
            "results": hits,
            "chapters": chapters,
            "output": saved,
        }),
    })
}

fn list(hits: &[Hit]) -> String {
    if hits.is_empty() {
        return "No hits".to_owned();
    }
    let mut text = String::new();
    for (index, hit) in hits.iter().enumerate() {
        let _ = write!(text, "{}. {}", index + 1, hit.name());
        if let Some(section) = &hit.section {
            let _ = write!(text, " – {}", one_line(section));
        }
        let _ = writeln!(text, "\n   {}", hit.path);
        let snippet = one_line(&hit.snippet.replace("<b>", "").replace("</b>", ""));
        if !snippet.is_empty() {
            let _ = writeln!(text, "   {snippet}");
        }
        text.push('\n');
    }
    text.truncate(text.trim_end().len());
    text
}

/// Alle Kapitel als ein Markdown-Text, jedes mit seiner Quelle.
fn markdown(query: &str, hits: &[Hit], chapters: &[Loaded]) -> String {
    let mut text = format!("# Search results: {}\n", one_line(query));
    for chapter in chapters {
        let _ = write!(
            text,
            "\n---\n\n> Hit {}: {} (`{}`)\n\n{}\n",
            chapter.result,
            one_line(hits[chapter.result - 1].name()),
            one_line(&chapter.path),
            chapter.content
        );
    }
    text
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ask_output(
    question: &str,
    answer: Option<&str>,
    quotes: &[CitedQuote],
    sources: &[Hit],
) -> Output {
    let text = match answer {
        Some(answer) => {
            let mut out = format!("{answer}\n\nSources:");
            for cited in quotes {
                let heading = cited
                    .heading
                    .as_deref()
                    .map(|h| format!(" ({})", one_line(h)))
                    .unwrap_or_default();
                let _ = writeln!(out, "\n- Hit {}: `{}`{heading}", cited.result, cited.path);
                let quote = cited.quote.replace('\n', "\n  > ");
                let _ = write!(out, "  > {quote}");
            }
            out
        }
        None => "The vault says nothing about this.".to_owned(),
    };
    Output {
        text,
        data: json!({
            "question": question,
            "found": answer.is_some(),
            "answer": answer,
            "quotes": quotes,
            "sources": sources,
        }),
    }
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// Das Verzeichnis wird nicht angelegt, wie bei `lm-models`.
fn check_target(path: &Path, force: bool) -> Result<(), Failure> {
    if !path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
    {
        return Err(Failure::new(
            ErrorCode::Usage,
            format!("{}: the file name must end in .md", path.display()),
        ));
    }
    let error = |message: String| Err(Failure::new(ErrorCode::Input, message));
    if !parent(path).is_dir() {
        return error(format!(
            "{} is not an existing directory",
            parent(path).display()
        ));
    }
    if path.is_dir() {
        return error(format!("{} is a directory", path.display()));
    }
    if !force && path.symlink_metadata().is_ok() {
        return error(exists(path));
    }
    Ok(())
}

fn exists(path: &Path) -> String {
    format!(
        "{} already exists, use --force to overwrite it",
        path.display()
    )
}

/// Schreibt erst eine Nachbardatei, damit nie eine halbe Datei stehen bleibt.
fn save(path: &Path, text: &str, force: bool) -> Result<(), Failure> {
    let error = |e: std::io::Error| {
        let message = if e.kind() == std::io::ErrorKind::AlreadyExists {
            exists(path)
        } else {
            format!("{}: {e}", path.display())
        };
        Failure::new(ErrorCode::Input, message)
    };
    let mut builder = tempfile::Builder::new();
    builder.prefix(".lm-vault-").suffix(".part");
    #[cfg(unix)]
    {
        // Übliche Rechte nach umask statt nur für den Besitzer.
        use std::os::unix::fs::PermissionsExt as _;
        builder.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let mut file = builder.tempfile_in(parent(path)).map_err(error)?;
    file.write_all(text.as_bytes()).map_err(error)?;
    // Eine private Datei bleibt beim Überschreiben privat.
    if force && let Ok(metadata) = path.metadata() {
        file.as_file()
            .set_permissions(metadata.permissions())
            .map_err(error)?;
    }
    file.as_file().sync_all().map_err(error)?;
    let result = if force {
        file.persist(path)
    } else {
        file.persist_noclobber(path)
    };
    result.map(|_| ()).map_err(|e| error(e.error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_keeps_a_file_that_appeared_meanwhile() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, "fremd").unwrap();
        let failure = save(&path, "neu", false).unwrap_err();
        assert_eq!(failure.code, ErrorCode::Input);
        assert!(failure.message.contains("--force"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "fremd");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn overwriting_keeps_the_permissions() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        std::fs::write(&path, "alt").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        save(&path, "neu", true).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "neu");
        let mode = path.metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
