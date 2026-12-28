//! `lm-audit`: lokaler Policy- und Compliance-Scanner (TOML-Regeln + optionales LLM-Review).

mod policy;
mod review;
mod scan;

use clap::{Args, Parser, Subcommand};
use lm_cli::{
    ErrorCode, Failure, LanguageArg, Options, Output, Report, Tool, load_engine, read_bytes,
};
use policy::{Rule, Severity};
use review::SemanticFinding;
use scan::{Finding, Summary};
use serde_json::json;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

/// Scan files or code against local TOML policies and optional local semantic review
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Args)]
struct PolicyArgs {
    /// Custom policy file (TOML)
    #[arg(long, env = "LM_POLICIES", value_name = "FILE")]
    policy: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Show active policy rules and validate the policy file, without a model
    Rules {
        #[command(flatten)]
        policy: PolicyArgs,
    },
    /// Scan files, directories, or stdin deterministically, without a model
    Scan {
        /// Files or directories to scan; reads stdin if omitted
        paths: Vec<PathBuf>,
        /// Read input text from stdin
        #[arg(long, conflicts_with = "paths")]
        stdin: bool,
        #[command(flatten)]
        policy: PolicyArgs,
        /// Minimum severity to include in results
        #[arg(long, value_enum, default_value_t = Severity::Low)]
        min_severity: Severity,
    },
    /// Run deterministic scan plus local LLM semantic review on a file or stdin
    Review {
        /// File to review, reads stdin if omitted
        file: Option<PathBuf>,
        #[command(flatten)]
        policy: PolicyArgs,
        /// Minimum severity to include in results
        #[arg(long, value_enum, default_value_t = Severity::Low)]
        min_severity: Severity,
        /// Language of semantic descriptions and suggestions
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
            Command::Rules { .. } => "rules",
            Command::Scan { .. } => "scan",
            Command::Review { .. } => "review",
            Command::Models => "models",
        }
    }

    fn run(&self, report: &mut Report) -> Result<Output, Failure> {
        match &self.command {
            Command::Models => lm_cli::models(&self.options),
            Command::Rules { policy } => {
                let rules = load_policy(policy)?;
                let mut text = String::new();
                for rule in &rules {
                    let _ = writeln!(
                        text,
                        "{:<18} {:<8} {}",
                        rule.id,
                        rule.severity.as_str(),
                        rule.description
                    );
                }
                Ok(Output {
                    text,
                    data: json!({ "rules": rules }),
                })
            }
            Command::Scan {
                paths,
                stdin,
                policy,
                min_severity,
            } => {
                let rules = load_policy(policy)?;
                let scanned = if *stdin || paths.is_empty() {
                    let bytes = read_bytes(None)?;
                    let text = String::from_utf8_lossy(&bytes);
                    scan::scan_text("<stdin>", &text, &rules, *min_severity)
                } else {
                    scan::scan_paths(paths, &rules, *min_severity)
                        .map_err(|e| Failure::new(ErrorCode::Input, e))?
                };
                report.warnings.extend(scanned.warnings);
                let summary = Summary::from_findings(scanned.files_scanned, &scanned.findings);
                Ok(Output {
                    text: render_scan(&scanned.findings, &summary),
                    data: json!({
                        "findings": scanned.findings,
                        "summary": summary,
                    }),
                })
            }
            Command::Review {
                file,
                policy,
                min_severity,
                to,
            } => {
                let rules = load_policy(policy)?;
                let bytes = read_bytes(file.as_deref())?;
                if bytes.len() > scan::MAX_FILE_BYTES {
                    return Err(Failure::new(
                        ErrorCode::Input,
                        format!("input exceeds {} bytes", scan::MAX_FILE_BYTES),
                    ));
                }
                let text = String::from_utf8(bytes)
                    .map_err(|_| Failure::new(ErrorCode::Input, "input is not UTF-8 text"))?;
                if text.trim().is_empty() {
                    return Err(Failure::new(ErrorCode::Input, "no input text found"));
                }
                let label = file
                    .as_ref()
                    .map_or_else(|| "<stdin>".to_owned(), |path| path.display().to_string());
                let scanned = scan::scan_text(&label, &text, &rules, *min_severity);
                let summary = Summary::from_findings(scanned.files_scanned, &scanned.findings);
                let engine = load_engine(&self.options, report)?;
                let semantic = review::run(&engine, &text, &rules, *min_severity, (*to).into())?;
                Ok(Output {
                    text: render_review(&scanned.findings, &semantic, &summary),
                    data: json!({
                        "findings": scanned.findings,
                        "semantic_findings": semantic,
                        "summary": summary,
                    }),
                })
            }
        }
    }
}

fn load_policy(args: &PolicyArgs) -> Result<Vec<Rule>, Failure> {
    let Some(path) = &args.policy else {
        return policy::parse(policy::DEFAULT).map_err(|e| Failure::new(ErrorCode::Internal, e));
    };
    let error = |e: String| Failure::new(ErrorCode::Input, format!("{}: {e}", path.display()));
    let text = std::fs::read_to_string(path).map_err(|e| error(e.to_string()))?;
    policy::parse(&text).map_err(error)
}

fn render_scan(findings: &[Finding], summary: &Summary) -> String {
    let mut text = format!(
        "Scanned {} file(s): {} finding(s) (critical={}, high={}, medium={}, low={})\n",
        summary.files_scanned,
        summary.total,
        summary.by_severity.critical,
        summary.by_severity.high,
        summary.by_severity.medium,
        summary.by_severity.low,
    );
    for finding in findings {
        let _ = writeln!(
            text,
            "  [{}] {} {}:{}: {}",
            finding.severity.as_str(),
            finding.rule_id,
            finding.file,
            finding.line,
            finding.excerpt
        );
        if let Some(hint) = &finding.hint {
            let _ = writeln!(text, "    hint: {hint}");
        }
    }
    text
}

fn render_review(findings: &[Finding], semantic: &[SemanticFinding], summary: &Summary) -> String {
    let mut text = render_scan(findings, summary);
    let _ = writeln!(text, "\nSemantic findings ({}):", semantic.len());
    for item in semantic {
        let _ = writeln!(
            text,
            "  [{}] {}: {}",
            item.severity.as_str(),
            item.rule_id,
            item.description
        );
        if !item.suggestion.is_empty() {
            let _ = writeln!(text, "    suggestion: {}", item.suggestion);
        }
    }
    text
}
