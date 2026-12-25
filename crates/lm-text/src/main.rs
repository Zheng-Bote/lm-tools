//! `lm-text`: Texte mit einem lokalen Modell bearbeiten.

mod tasks;

use clap::{Args, Parser, Subcommand, ValueEnum};
use lm_core::catalog::catalog;
use lm_core::contract::{Envelope, ErrorCode, ErrorInfo, Meta, Tool};
use lm_core::engine::{DEFAULT_CONTEXT, LlamaEngine};
use lm_core::hardware::Hardware;
use lm_core::language::Language;
use lm_core::select::{self, ModelFile};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::io::{self, IsTerminal, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const TOOL: Tool = Tool {
    name: env!("CARGO_PKG_NAME"),
    version: env!("CARGO_PKG_VERSION"),
};

/// Texte lokal zusammenfassen, übersetzen, verschlagworten und kategorisieren
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    options: Options,
}

#[derive(Args)]
struct Options {
    /// Verzeichnis mit GGUF-Modellen, wird rekursiv durchsucht
    #[arg(long, global = true, env = "LM_MODELS_DIR", value_name = "PFAD")]
    models_dir: Option<PathBuf>,
    /// Genau diese GGUF-Datei verwenden
    #[arg(long, global = true, value_name = "DATEI")]
    model: Option<PathBuf>,
    /// Sprache der Eingabe, sonst wird sie erkannt
    #[arg(long, global = true, value_name = "SPRACHE")]
    lang: Option<LanguageArg>,
    /// Ausgabe im einheitlichen JSON-Contract lm-tools/v1
    #[arg(long, global = true)]
    json: bool,
    /// Meldungen von llama.cpp auf stderr zeigen
    #[arg(long, short, global = true)]
    verbose: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum LanguageArg {
    De,
    En,
}

impl From<LanguageArg> for Language {
    fn from(arg: LanguageArg) -> Self {
        match arg {
            LanguageArg::De => Self::De,
            LanguageArg::En => Self::En,
        }
    }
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

impl Command {
    fn name(&self) -> &'static str {
        match self {
            Self::Summarize { .. } => "summarize",
            Self::Translate { .. } => "translate",
            Self::Tag { .. } => "tag",
            Self::Categorize { .. } => "categorize",
            Self::Models => "models",
        }
    }
}

struct Failure {
    code: ErrorCode,
    message: String,
}

impl Failure {
    fn new(code: ErrorCode, message: impl ToString) -> Self {
        Self {
            code,
            message: message.to_string(),
        }
    }
}

/// Ergebnis eines Befehls: für Menschen als Text, für Programme als `data`.
struct Output {
    text: String,
    data: Value,
}

/// Was unterwegs für den Umschlag anfällt, auch wenn der Befehl scheitert.
#[derive(Default)]
struct Report {
    meta: Meta,
    warnings: Vec<String>,
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => return usage_error(&error),
    };
    let started = Instant::now();
    let mut report = Report::default();
    let result = run(&cli, &mut report);
    report.meta.duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    if !cli.options.json {
        for warning in &report.warnings {
            eprintln!("Hinweis: {warning}");
        }
    }
    let command = cli.command.name();
    let (code, stdout) = match result {
        Ok(output) if cli.options.json => {
            let envelope = Envelope::ok(TOOL, command, output.data, report.warnings, report.meta);
            (0, to_json(&envelope))
        }
        Ok(output) => (0, output.text),
        Err(failure) => {
            let code = failure.code.exit_code();
            if cli.options.json {
                let info = ErrorInfo {
                    code: failure.code,
                    message: failure.message,
                };
                let envelope =
                    Envelope::error(TOOL, Some(command), info, report.warnings, report.meta);
                (code, to_json(&envelope))
            } else {
                eprintln!("Fehler: {}", failure.message);
                return ExitCode::from(code);
            }
        }
    };
    print(&stdout, code)
}

/// Schreibt auf stdout. Schließt der Leser vorzeitig (`| head`), ist das kein Fehler.
fn print(text: &str, code: u8) -> ExitCode {
    let mut stdout = io::stdout().lock();
    let written = stdout
        .write_all(text.as_bytes())
        .and_then(|()| {
            if text.ends_with('\n') {
                Ok(())
            } else {
                stdout.write_all(b"\n")
            }
        })
        .and_then(|()| stdout.flush());
    match written {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            eprintln!("Fehler: Ausgabe nicht möglich: {error}");
            ExitCode::from(ErrorCode::Internal.exit_code())
        }
        _ => ExitCode::from(code),
    }
}

/// Auch falsche Parameter folgen dem JSON-Contract, sofern `--json` angegeben ist.
fn usage_error(error: &clap::Error) -> ExitCode {
    let wants_json = std::env::args_os()
        .take_while(|arg| arg != "--")
        .any(|arg| arg == "--json");
    if !error.use_stderr() || !wants_json {
        // Hilfe und Version landen auf stdout, Fehler auf stderr.
        let _ = error.print();
        return ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(1));
    }
    let info = ErrorInfo {
        code: ErrorCode::Usage,
        message: error.to_string().trim().to_owned(),
    };
    let envelope = Envelope::error(TOOL, None, info, Vec::new(), Meta::default());
    print(&to_json(&envelope), ErrorCode::Usage.exit_code())
}

fn to_json(envelope: &Envelope) -> String {
    serde_json::to_string_pretty(envelope).expect("der Umschlag ist immer serialisierbar")
}

fn run(cli: &Cli, report: &mut Report) -> Result<Output, Failure> {
    let hardware = Hardware::detect().map_err(|e| Failure::new(ErrorCode::Internal, e))?;
    let options = &cli.options;
    match &cli.command {
        Command::Models => models(options, &hardware),
        Command::Summarize { file } => {
            let (text, language) = input(file.as_deref(), options, report)?;
            let engine = engine(options, &hardware, report)?;
            let summary = tasks::summarize::run(&engine, &text, language).map_err(generation)?;
            Ok(Output {
                data: json!({ "summary": summary }),
                text: summary,
            })
        }
        Command::Translate { file, to } => {
            let (text, from) = input(file.as_deref(), options, report)?;
            let to = to.map_or(from.other(), Language::from);
            if from == to {
                return Err(Failure::new(
                    ErrorCode::Input,
                    format!(
                        "der Text ist bereits in der Zielsprache ({to}); Ausgangssprache mit --lang angeben"
                    ),
                ));
            }
            let engine = engine(options, &hardware, report)?;
            let translation =
                tasks::translate::run(&engine, &text, from, to).map_err(generation)?;
            Ok(Output {
                data: json!({ "translation": translation, "from": from, "to": to }),
                text: translation,
            })
        }
        Command::Tag { file, max } => {
            let (text, language) = input(file.as_deref(), options, report)?;
            let engine = engine(options, &hardware, report)?;
            let tags = tasks::tag::run(&engine, &text, language, *max).map_err(generation)?;
            Ok(Output {
                text: tags.join("\n"),
                data: json!({ "tags": tags }),
            })
        }
        Command::Categorize { file, categories } => {
            let categories = categories_from(categories)?;
            let (text, language) = input(file.as_deref(), options, report)?;
            let engine = engine(options, &hardware, report)?;
            let category = tasks::categorize::run(&engine, &text, language, &categories)
                .map_err(generation)?;
            Ok(Output {
                data: json!({ "category": category }),
                text: category,
            })
        }
    }
}

fn generation(error: tasks::TaskError) -> Failure {
    Failure::new(ErrorCode::Generation, error)
}

fn categories_from(raw: &[String]) -> Result<Vec<String>, Failure> {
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
    Ok(categories)
}

fn input(
    file: Option<&Path>,
    options: &Options,
    report: &mut Report,
) -> Result<(String, Language), Failure> {
    let mut bytes = Vec::new();
    let source = match file {
        Some(path) => {
            bytes = std::fs::read(path)
                .map_err(|e| Failure::new(ErrorCode::Input, format!("{}: {e}", path.display())))?;
            path.display().to_string()
        }
        None => {
            if io::stdin().is_terminal() {
                eprintln!("Lese Text von stdin, Ende mit Strg-D");
            }
            io::stdin()
                .read_to_end(&mut bytes)
                .map_err(|e| Failure::new(ErrorCode::Input, format!("stdin: {e}")))?;
            "stdin".to_owned()
        }
    };
    let text = String::from_utf8(bytes)
        .map_err(|_| Failure::new(ErrorCode::Input, format!("{source}: kein UTF-8-Text")))?;
    if text.trim().is_empty() {
        return Err(Failure::new(
            ErrorCode::Input,
            format!("{source}: kein Text vorhanden"),
        ));
    }
    let language = options
        .lang
        .map(Language::from)
        .or_else(|| Language::detect(&text));
    let language = language.unwrap_or_else(|| {
        report
            .warnings
            .push("Sprache nicht erkannt, Deutsch angenommen".to_owned());
        Language::De
    });
    report.meta.language = Some(language);
    Ok((text, language))
}

fn engine(
    options: &Options,
    hardware: &Hardware,
    report: &mut Report,
) -> Result<LlamaEngine, Failure> {
    let path = if let Some(path) = &options.model {
        path.clone()
    } else {
        let files = scan(options)?;
        select::select(&files, &catalog(), hardware, DEFAULT_CONTEXT)
            .map_err(|e| Failure::new(ErrorCode::Model, e))?
            .model
            .path
    };
    report.meta.model = path.file_name().map(|n| n.to_string_lossy().into_owned());
    LlamaEngine::load(&path, hardware, options.verbose)
        .map_err(|e| Failure::new(ErrorCode::Model, e))
}

fn scan(options: &Options) -> Result<Vec<ModelFile>, Failure> {
    let dir = options.models_dir.as_deref().ok_or_else(|| {
        Failure::new(
            ErrorCode::Usage,
            "kein Modell angegeben: --models-dir, LM_MODELS_DIR oder --model setzen",
        )
    })?;
    select::scan(dir).map_err(|e| Failure::new(ErrorCode::Model, e))
}

fn models(options: &Options, hardware: &Hardware) -> Result<Output, Failure> {
    let files = scan(options)?;
    let selection = select::select(&files, &catalog(), hardware, DEFAULT_CONTEXT);

    let mut text = format!(
        "Hardware: {:?}, {} Kerne, {} GiB RAM, Budget {} GiB\n\nGefundene Modelle:\n",
        hardware.accelerator,
        hardware.cores,
        select::gib(hardware.ram_bytes),
        select::gib(hardware.memory_budget())
    );
    for file in &files {
        let _ = writeln!(
            text,
            "  {:>6} GiB  {}",
            select::gib(file.size),
            file.path.display()
        );
    }
    if files.is_empty() {
        text.push_str("  keine\n");
    }
    let (selected, hint) = match selection {
        Ok(selection) => {
            let _ = write!(
                text,
                "\nAuswahl: {}\n  {}",
                selection.model.path.display(),
                selection.reason
            );
            (Some(selection), None)
        }
        Err(error) => {
            let _ = write!(text, "\nAuswahl: {error}");
            (None, Some(error.to_string()))
        }
    };
    Ok(Output {
        text,
        data: json!({
            "hardware": hardware,
            "memory_budget_bytes": hardware.memory_budget(),
            "models": files,
            "selected": selected,
            "hint": hint,
        }),
    })
}
