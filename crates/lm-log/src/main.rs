//! `lm-log`: Logs auswerten und mit einem lokalen Modell zusammenfassen.

mod parse;
mod report;

use clap::{Parser, Subcommand};
use lm_cli::{
    ErrorCode, Failure, LanguageArg, Options, Output, Report, Tool, load_engine, read_bytes,
};
use parse::{Level, Stats};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Logs auswerten und Berichte erzeugen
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
    /// Einträge zählen und gleichartige Meldungen zusammenfassen, ohne Modell
    Stats {
        /// Logdatei, ohne Angabe wird stdin gelesen
        file: Option<PathBuf>,
        /// Höchstzahl der ausgegebenen Gruppen
        #[arg(long, default_value_t = 20)]
        top: usize,
    },
    /// Auswertung samt Bericht über die Probleme
    Report {
        /// Logdatei, ohne Angabe wird stdin gelesen
        file: Option<PathBuf>,
        /// Höchstzahl der ausgegebenen Gruppen
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// Sprache des Berichts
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
            Command::Stats { .. } => "stats",
            Command::Report { .. } => "report",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => lm_cli::models(&self.options),
            Command::Stats { file, top } => {
                let stats = analyze(file.as_deref(), report)?;
                Ok(Output {
                    text: render(&stats, *top),
                    data: data(stats, *top),
                })
            }
            Command::Report { file, top, to } => {
                let stats = analyze(file.as_deref(), report)?;
                let engine = load_engine(&self.options, report)?;
                let result = report::run(&engine, &stats.groups, (*to).into())?;
                if result.groups_used < result.groups_relevant {
                    report.warnings.push(format!(
                        "der Bericht berücksichtigt nur die {} wichtigsten von {} Meldungsgruppen",
                        result.groups_used, result.groups_relevant
                    ));
                }
                let text = format!("{}\n\n{}", result.text, render(&stats, *top));
                let mut data = data(stats, *top);
                data["report"] = json!(result.text);
                Ok(Output { text, data })
            }
        }
    }
}

fn analyze(file: Option<&Path>, report: &mut Report) -> Result<Stats, Failure> {
    let bytes = read_bytes(file)?;
    // Logs enthalten öfter kaputte Zeichen; deswegen nicht abbrechen.
    let text = String::from_utf8_lossy(&bytes);
    if matches!(text, std::borrow::Cow::Owned(_)) {
        report
            .warnings
            .push("ungültige UTF-8-Zeichen wurden ersetzt".to_owned());
    }
    let stats = parse::analyze(&text);
    if stats.entries == 0 {
        return Err(Failure::new(
            ErrorCode::Input,
            "keine Logeinträge vorhanden",
        ));
    }
    Ok(stats)
}

fn data(mut stats: Stats, top: usize) -> Value {
    let total = stats.groups.len();
    stats.groups.truncate(top);
    let mut data = json!(stats);
    data["groups_total"] = json!(total);
    data
}

fn render(stats: &Stats, top: usize) -> String {
    let mut text = format!("{} Zeilen, {} Einträge", stats.lines, stats.entries);
    if let (Some(first), Some(last)) = (&stats.first_timestamp, &stats.last_timestamp) {
        let _ = write!(text, ", {first} bis {last}");
    }
    text.push('\n');
    for level in Level::ALL {
        let count = stats.levels[level.name()];
        if count > 0 {
            let _ = writeln!(text, "  {:<8}{count:>8}", level.name());
        }
    }
    let _ = writeln!(
        text,
        "\nMeldungen ({} von {}):",
        top.min(stats.groups.len()),
        stats.groups.len()
    );
    for group in stats.groups.iter().take(top) {
        let _ = writeln!(
            text,
            "  {:>6}x {:<8}{} (Zeile {})",
            group.count,
            group.level.name(),
            group.template,
            group.first_line
        );
    }
    text
}
