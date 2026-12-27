//! `diagram-gen`: Gantt- und Swimlane-Diagramme offline als SVG.
//!
//! Ersetzt das gleichnamige Python-Werkzeug aus agent-kit. Optionen, Exit-Codes, Felder
//! von `--json` und die SVGs müssen damit übereinstimmen (ADR 0004). Deshalb gilt der
//! JSON-Contract der übrigen Werkzeuge hier nicht.

mod date;
mod gantt;
mod model;
mod parser;
mod svg;
mod swimlane;
mod text;

use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use clap::{ArgGroup, Parser};
use serde_json::Value;

use model::Diagram;
use parser::{Format, Kind};

/// Create deterministic offline SVGs for Gantt and swimlane diagrams
#[derive(Parser)]
#[command(name = "diagram-gen", version, infer_long_args = true)]
#[command(group = ArgGroup::new("source").required(true).args(["input", "stdin"]))]
#[command(group = ArgGroup::new("target").required(true).args(["out", "stdout"]))]
struct Args {
    /// Input file (JSON or pipe syntax)
    #[arg(long, short, value_name = "FILE")]
    input: Option<PathBuf>,
    /// Read the input from stdin
    #[arg(long)]
    stdin: bool,
    /// Input format
    #[arg(long, value_enum, default_value = "auto")]
    format: Format,
    /// Diagram type; overrides the type in the input
    #[arg(long = "type", value_enum)]
    kind: Option<Kind>,
    /// Mark this day in Gantt charts; overrides the date in the input
    #[arg(long, value_name = "YYYY-MM-DD")]
    today: Option<String>,
    /// Write the SVG to this file (atomically)
    #[arg(long, short, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Write the SVG to stdout
    #[arg(long)]
    stdout: bool,
    /// Only check whether --out is up to date (exit code 1 if not)
    #[arg(long, requires = "out")]
    check: bool,
    /// Print the result as JSON
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    match run(&Args::parse()) {
        Ok(code) => code,
        Err(message) => {
            // Ist auch stderr geschlossen, bleibt nur der Exit-Code.
            let _ = writeln!(io::stderr(), "diagram-gen: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &Args) -> Result<ExitCode, String> {
    let text = read_input(args.input.as_deref())?;
    let diagram = parser::parse(&text, args.format, args.kind, args.today.as_deref())
        .map_err(|error| format!("input error: {error}"))?;
    let (kind, svg) = match &diagram {
        Diagram::Gantt(plan) => ("gantt", gantt::render(plan)),
        Diagram::Swimlane(diagram) => ("swimlane", swimlane::render(diagram)),
    };

    if let Some(c) = svg.chars().find(|c| !svg::is_xml_char(*c)) {
        return Err(format!(
            "input error: the character U+{:04X} is not allowed in an SVG",
            u32::from(c)
        ));
    }

    let Some(out) = &args.out else {
        print(&svg)?;
        return Ok(ExitCode::SUCCESS);
    };
    let out = normalize(out);
    let file = out.display();
    if !out
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"))
    {
        return Err(format!("the output path must end in .svg: {file}"));
    }

    // Felder in der Reihenfolge der Python-Version.
    let mut fields: Vec<(&str, Value)> =
        vec![("file", file.to_string().into()), ("type", kind.into())];
    let drift = if args.check {
        find_drift(&out, &svg)?
    } else {
        write_atomic(&out, &svg).map_err(|error| format!("cannot write {file}: {error}"))?;
        None
    };
    match drift {
        Some(reason) => {
            fields.extend([("status", "drift".into()), ("reason", reason.into())]);
        }
        None if args.check => fields.push(("status", "ok".into())),
        None => fields.extend([("status", "written".into()), ("bytes", svg.len().into())]),
    }

    if args.json {
        print(&to_json(&fields))?;
    } else if let Some(reason) = drift {
        let _ = writeln!(io::stderr(), "diagram-gen: {file} is {reason}");
    } else {
        let status = if args.check { "ok" } else { "written" };
        print(&format!("diagram-gen: {status} ({file})\n"))?;
    }
    Ok(ExitCode::from(u8::from(drift.is_some())))
}

fn read_input(path: Option<&Path>) -> Result<String, String> {
    let Some(path) = path else {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| format!("cannot read stdin: {error}"))?;
        return Ok(text);
    };
    let path = normalize(path);
    std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// Grund der Abweichung, oder `None`, wenn die Datei aktuell ist.
fn find_drift(path: &Path, svg: &str) -> Result<Option<&'static str>, String> {
    if !path.is_file() {
        return Ok(Some("missing"));
    }
    let bytes =
        std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let Ok(current) = String::from_utf8(bytes) else {
        return Ok(Some("outdated"));
    };
    // Git kann Zeilenenden umwandeln; das ist keine Abweichung. Auch Texte im neuen SVG
    // können `\r` enthalten, deshalb gilt die Regel für beide Seiten.
    let normalized = |text: &str| text.replace("\r\n", "\n").replace('\r', "\n");
    Ok((normalized(&current) != normalized(svg)).then_some("outdated"))
}

fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    let dir = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let mut file = tempfile::Builder::new()
        .prefix(".diagram-gen-")
        .suffix(".tmp")
        .tempfile_in(dir)?;
    file.write_all(content.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

/// Löst `~/` auf, falls die Shell es nicht getan hat, und entfernt überflüssige `./`.
fn normalize(path: &Path) -> PathBuf {
    let path = match (path.strip_prefix("~"), std::env::home_dir()) {
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path.to_owned(),
    };
    path.components()
        .filter(|component| *component != Component::CurDir)
        .collect()
}

fn to_json(fields: &[(&str, Value)]) -> String {
    let fields: Vec<_> = fields
        .iter()
        .map(|(key, value)| format!("  \"{key}\": {value}"))
        .collect();
    format!("{{\n{}\n}}\n", fields.join(",\n"))
}

fn print(text: &str) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|error| format!("cannot write to stdout: {error}"))
}
