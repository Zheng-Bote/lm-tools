//! `lm-log`: Logs auswerten und mit einem lokalen Modell zusammenfassen.

mod anomaly;
mod parse;
mod report;

use anomaly::DEFAULT_BUCKET_SECS;
use clap::{Parser, Subcommand};
use lm_cli::{
    ErrorCode, Failure, InputGuard, LanguageArg, Options, Output, Report, Tool, check_input,
    load_engine, read_bytes,
};
use parse::{Level, Stats};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Analyze logs and write reports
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
    /// Count entries and group similar messages, without a model
    Stats {
        /// Log file, reads stdin if omitted
        file: Option<PathBuf>,
        /// Maximum number of groups shown
        #[arg(long, default_value_t = 20)]
        top: usize,
        /// Time bucket size in seconds for spike detection (60 to 86400)
        #[arg(
            long,
            default_value_t = DEFAULT_BUCKET_SECS,
            value_name = "SECONDS",
            value_parser = clap::value_parser!(u64).range(60..=86_400)
        )]
        bucket: u64,
    },
    /// Analysis with a report on the problems
    Report {
        /// Log file, reads stdin if omitted
        file: Option<PathBuf>,
        /// Maximum number of groups shown
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// Time bucket size in seconds for spike detection (60 to 86400)
        #[arg(
            long,
            default_value_t = DEFAULT_BUCKET_SECS,
            value_name = "SECONDS",
            value_parser = clap::value_parser!(u64).range(60..=86_400)
        )]
        bucket: u64,
        #[command(flatten)]
        guard: InputGuard,
        /// Language of the report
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
            Command::Stats { .. } => "stats",
            Command::Report { .. } => "report",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => lm_cli::models(&self.options),
            Command::Stats { file, top, bucket } => {
                let stats = analyze(file.as_deref(), *bucket, None, report)?;
                Ok(Output {
                    text: render(&stats, *top),
                    data: data(stats, *top),
                })
            }
            Command::Report {
                file,
                top,
                bucket,
                guard,
                to,
            } => {
                let stats = analyze(file.as_deref(), *bucket, Some(guard), report)?;
                let engine = load_engine(&self.options, report)?;
                let result = report::run(&engine, &stats.groups, &stats.anomalies, (*to).into())?;
                if result.groups_used < result.groups_relevant {
                    report.warnings.push(format!(
                        "the report covers only the {} most important of {} message groups",
                        result.groups_used, result.groups_relevant
                    ));
                }
                if let Some(warning) = lm_core::verify::warning(&result.unverified_numbers) {
                    report.warnings.push(warning);
                }
                let text = format!("{}\n\n{}", result.text, render(&stats, *top));
                let mut data = data(stats, *top);
                data["report"] = json!(result.text);
                data["unverified_numbers"] = json!(result.unverified_numbers);
                Ok(Output { text, data })
            }
        }
    }
}

fn analyze(
    file: Option<&Path>,
    bucket: u64,
    guard: Option<&InputGuard>,
    report: &mut Report,
) -> Result<Stats, Failure> {
    let bytes = read_bytes(file)?;
    // Logs enthalten öfter kaputte Zeichen; deswegen nicht abbrechen.
    let text = String::from_utf8_lossy(&bytes);
    if matches!(text, std::borrow::Cow::Owned(_)) {
        report
            .warnings
            .push("invalid UTF-8 characters were replaced".to_owned());
    }
    if let Some(guard) = guard {
        check_input(&text, guard, report)?;
    }
    let stats = parse::analyze_with_bucket(&text, bucket);
    if stats.entries == 0 {
        return Err(Failure::new(ErrorCode::Input, "no log entries found"));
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
    let mut text = format!("{} lines, {} entries", stats.lines, stats.entries);
    if let (Some(first), Some(last)) = (&stats.first_timestamp, &stats.last_timestamp) {
        let _ = write!(text, ", {first} to {last}");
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
        "\nMessages ({} of {}):",
        top.min(stats.groups.len()),
        stats.groups.len()
    );
    for group in stats.groups.iter().take(top) {
        let _ = writeln!(
            text,
            "  {:>6}x {:<8}{} (line {})",
            group.count,
            group.level.name(),
            group.template,
            group.first_line
        );
    }
    if !stats.anomalies.is_empty() {
        let _ = writeln!(text, "\nAnomalies ({}):", stats.anomalies.len());
        for anomaly in &stats.anomalies {
            let _ = writeln!(
                text,
                "  {}  {:>4}x (baseline {:.2}, score {:.2})",
                anomaly.bucket, anomaly.count, anomaly.baseline, anomaly.score
            );
        }
    }
    text
}
