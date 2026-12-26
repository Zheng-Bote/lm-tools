//! `lm-vault`: Markdown-Vault über den MCP-Server `md-mcp` durchsuchen und Kapitel laden.

mod chapter;
mod mcp;
mod vault;

use clap::{Args, Parser, Subcommand};
use lm_cli::{ErrorCode, Failure, Options, Output, Report, Tool};
use mcp::Client;
use serde_json::json;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;
use vault::{Hit, Loaded};

/// Markdown-Vault über den MCP-Server md-mcp durchsuchen und Kapitel laden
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
    /// Vault mit dem Index von md-indexer, sonst das aktuelle Verzeichnis
    #[arg(long, global = true, env = "LM_VAULT", value_name = "PFAD")]
    vault: Option<PathBuf>,
    /// Diese Indexdatei statt der des Vaults verwenden
    #[arg(long, global = true, value_name = "DATEI")]
    db: Option<PathBuf>,
    /// Programm des MCP-Servers
    #[arg(
        long,
        global = true,
        env = "LM_MD_MCP",
        value_name = "PROGRAMM",
        default_value = "md-mcp"
    )]
    server: PathBuf,
    /// So viele Sekunden auf jede Antwort des Servers warten
    #[arg(long, global = true, value_name = "SEKUNDEN", default_value_t = 300,
          value_parser = clap::value_parser!(u64).range(1..=86_400))]
    timeout: u64,
}

#[derive(Subcommand)]
enum Command {
    /// Volltextsuche (FTS5), schnell und ohne Ollama
    Search {
        /// Suchbegriffe in der Syntax von FTS5, etwa '"C++" AND template'
        query: String,
        #[command(flatten)]
        load: Load,
    },
    /// Hybride Suche mit Volltext, Vektoren und Wissensgraph, braucht Ollama
    Retrieve {
        /// Frage oder Thema
        question: String,
        /// Nur in diesem Ordner oder Muster suchen, mehrfach möglich
        #[arg(long, value_name = "PFAD")]
        scope_path: Vec<String>,
        /// Nur Dokumente mit diesem Tag, mehrfach möglich
        #[arg(long, value_name = "TAG")]
        scope_tag: Vec<String>,
        /// Antwortmodus aus der Prompt-Sammlung von md-indexer
        #[arg(long, value_name = "ID")]
        mode: Option<String>,
        #[command(flatten)]
        load: Load,
    },
}

#[derive(Args)]
struct Load {
    /// Höchstens so viele Treffer
    #[arg(long, default_value_t = 20, value_parser = clap::value_parser!(u8).range(1..=100))]
    limit: u8,
    /// Kapitel der Treffer der Reihe nach laden und ausgeben
    #[arg(long)]
    chapters: bool,
    /// Kapitel der Treffer laden und in diese Markdown-Datei speichern
    #[arg(long, short, value_name = "DATEI.md")]
    output: Option<PathBuf>,
    /// Vorhandene Datei überschreiben
    #[arg(long, requires = "output")]
    force: bool,
    /// Längere Kapitel ohne ihre Unterkapitel laden
    #[arg(long, value_name = "ZEICHEN", default_value_t = 100_000)]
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
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        let (query, load) = match &self.command {
            Command::Search { query, load } => (query, load),
            Command::Retrieve { question, load, .. } => (question, load),
        };
        if query.trim().is_empty() {
            return Err(Failure::new(ErrorCode::Usage, "die Suchanfrage ist leer"));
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
        (Some([]), None) => "Keine Kapitel gefunden".to_owned(),
        (Some([]), Some(path)) => {
            report
                .warnings
                .push(format!("{} nicht geschrieben", path.display()));
            "Keine Kapitel gefunden".to_owned()
        }
        (Some(chapters), None) => markdown(query, hits, chapters),
        (Some(chapters), Some(path)) => {
            save(path, &markdown(query, hits, chapters), load.force)?;
            saved = Some(path);
            format!("{} Kapitel gespeichert: {}", chapters.len(), path.display())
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
        return "Keine Treffer".to_owned();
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
    let mut text = format!("# Suchergebnis: {}\n", one_line(query));
    for chapter in chapters {
        let _ = write!(
            text,
            "\n---\n\n> Treffer {}: {} (`{}`)\n\n{}\n",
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
            format!("{}: die Datei muss auf .md enden", path.display()),
        ));
    }
    let error = |message: String| Err(Failure::new(ErrorCode::Input, message));
    if !parent(path).is_dir() {
        return error(format!(
            "{} ist kein vorhandenes Verzeichnis",
            parent(path).display()
        ));
    }
    if path.is_dir() {
        return error(format!("{} ist ein Verzeichnis", path.display()));
    }
    if !force && path.symlink_metadata().is_ok() {
        return error(exists(path));
    }
    Ok(())
}

fn exists(path: &Path) -> String {
    format!(
        "{} gibt es schon, mit --force überschreiben",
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
