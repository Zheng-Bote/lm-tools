//! `lm-models`: empfohlene Modelle auflisten und herunterladen.

mod hub;

use clap::{Parser, Subcommand};
use hub::{Hub, HubError, RemoteFile};
use lm_cli::{ErrorCode, Failure, Options, Output, Report, Tool, detect_hardware, models_dir};
use lm_core::catalog::{CatalogEntry, catalog};
use lm_core::engine::DEFAULT_CONTEXT;
use lm_core::hardware::{Hardware, free_space};
use lm_core::select::{self, best_file, gib};
use serde_json::json;
use std::fmt::Write as _;
use std::io::{IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// So viel Platz soll nach dem Download frei bleiben.
const DISK_RESERVE: u64 = 2 * 1024 * 1024 * 1024;

/// List and download recommended models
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
    /// Catalog with suitability for this hardware and installed files
    List,
    /// Download a model from Hugging Face into the model directory
    Download {
        /// Name from the catalog, by default the model recommended for this hardware
        name: Option<String>,
        /// Quantization such as Q4_K_M, by default the best fit
        #[arg(long)]
        quant: Option<String>,
        /// Only show what would be downloaded
        #[arg(long)]
        dry_run: bool,
    },
}

fn main() -> ExitCode {
    lm_cli::main::<Cli>()
}

impl From<HubError> for Failure {
    fn from(error: HubError) -> Self {
        let code = match error {
            HubError::Http { .. }
            | HubError::Interrupted(_)
            | HubError::WrongRange(_)
            | HubError::Checksum(_) => ErrorCode::External,
            HubError::File { .. } | HubError::Busy(_) | HubError::Different(_) => ErrorCode::Input,
        };
        Self::new(code, error)
    }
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
            Command::List => "list",
            Command::Download { .. } => "download",
        }
    }

    fn run(&self, _: &mut Report) -> Result<Output, Failure> {
        let hardware = detect_hardware()?;
        match &self.command {
            Command::List => list(&self.options, &hardware),
            Command::Download {
                name,
                quant,
                dry_run,
            } => {
                let dir = target_dir(&self.options)?;
                let entry = find(name.as_deref(), &hardware)?;
                download(
                    &Hub::new(),
                    dir,
                    &entry,
                    quant.as_deref(),
                    &hardware,
                    *dry_run,
                )
            }
        }
    }
}

fn list(options: &Options, hardware: &Hardware) -> Result<Output, Failure> {
    // Ohne Verzeichnis ist der Katalog trotzdem nützlich.
    let files = match &options.models_dir {
        Some(dir) => select::scan(dir).map_err(|e| Failure::new(ErrorCode::Model, e))?,
        None => Vec::new(),
    };
    let mut text = String::new();
    let mut models = Vec::new();
    let mut recommended = true;
    for entry in catalog() {
        let suits = entry.suits(hardware);
        let installed = best_file(&files, &entry, hardware, DEFAULT_CONTEXT);
        let note = match (suits, recommended) {
            (true, true) => "recommended",
            (true, false) => "suitable",
            (false, _) => "not recommended",
        };
        let _ = writeln!(
            text,
            "{:<24}{note:<17}{}",
            entry.name,
            installed.map_or("-".to_owned(), |file| file.path.display().to_string())
        );
        models.push(json!({
            "name": entry.name,
            "repository": entry.repository(),
            "suitable": suits,
            "recommended": suits && recommended,
            "installed": installed.map(|file| &file.path),
        }));
        if suits {
            recommended = false;
        }
    }
    Ok(Output {
        text,
        data: json!({ "hardware": hardware, "models": models }),
    })
}

/// Das Verzeichnis wird nicht angelegt: Ist ein externes Laufwerk nicht eingehängt,
/// landete das Modell sonst unbemerkt auf der Systemplatte.
fn target_dir(options: &Options) -> Result<&Path, Failure> {
    let dir = models_dir(options)?;
    if dir.is_dir() {
        Ok(dir)
    } else {
        Err(Failure::new(
            ErrorCode::Input,
            format!(
                "{} does not exist; please create it or mount the drive",
                dir.display()
            ),
        ))
    }
}

fn find(name: Option<&str>, hardware: &Hardware) -> Result<CatalogEntry, Failure> {
    let mut entries = catalog();
    let position = match name {
        Some(name) => entries
            .iter()
            .position(|entry| entry.name.eq_ignore_ascii_case(name)),
        None => entries.iter().position(|entry| entry.suits(hardware)),
    };
    position
        .map(|index| entries.swap_remove(index))
        .ok_or_else(|| {
            let names: Vec<String> = catalog().into_iter().map(|entry| entry.name).collect();
            Failure::new(
                ErrorCode::Usage,
                match name {
                    Some(name) => format!("{name:?} is not in the catalog: {}", names.join(", ")),
                    None => "there is no recommendation for this hardware, please give a name"
                        .to_owned(),
                },
            )
        })
}

/// Wählt unter den Dateien im Netz dieselbe, die später auch die Werkzeuge wählen.
fn choose(
    remote: &[RemoteFile],
    entry: &CatalogEntry,
    quant: Option<&str>,
    hardware: &Hardware,
) -> Result<Vec<RemoteFile>, Failure> {
    let quant = quant.map(str::to_lowercase);
    let candidates: Vec<(PathBuf, u64)> = remote
        .iter()
        .filter(|file| {
            quant
                .as_ref()
                .is_none_or(|quant| has_quant(&file.name.to_lowercase(), quant))
        })
        .filter(|file| select::is_variant_of(&file.name.to_lowercase(), &entry.pattern))
        .map(|file| (PathBuf::from(&file.name), file.size))
        .collect();
    let models = select::group(candidates);
    let error = |message: String| Failure::new(ErrorCode::Model, message);
    if models.is_empty() {
        return Err(error(format!(
            "{} contains no matching GGUF file{}",
            entry.repository(),
            quant.map_or(String::new(), |q| format!(" with quantization {q}"))
        )));
    }
    let model = best_file(&models, entry, hardware, DEFAULT_CONTEXT).ok_or_else(|| {
        error(format!(
            "{} does not fit into the memory budget of {} GiB",
            entry.name,
            gib(hardware.memory_budget())
        ))
    })?;
    select::part_names(&model.path.to_string_lossy())
        .iter()
        .map(|name| {
            remote
                .iter()
                .find(|file| file.name == *name)
                .cloned()
                .ok_or_else(|| error(format!("{name} is missing in the repository")))
        })
        .collect()
}

/// `q5_0` soll nicht auf einen Teil eines längeren Namens passen.
fn has_quant(name: &str, quant: &str) -> bool {
    name.split(['-', '.']).any(|part| part == quant)
}

fn download(
    hub: &Hub,
    dir: &Path,
    entry: &CatalogEntry,
    quant: Option<&str>,
    hardware: &Hardware,
    dry_run: bool,
) -> Result<Output, Failure> {
    let repository = entry.repository();
    let files = choose(&hub.files(repository)?, entry, quant, hardware)?;
    let target = dir.join(entry.name.to_lowercase());
    let size = files
        .iter()
        .try_fold(0_u64, |sum, file| sum.checked_add(file.size))
        .ok_or_else(|| {
            Failure::new(
                ErrorCode::External,
                "implausible file sizes in the repository",
            )
        })?;

    // Vorhandenes zählt nicht zum Platzbedarf.
    let present: u64 = files
        .iter()
        .map(|file| {
            [file.name.clone(), format!("{}.part", file.name)]
                .iter()
                .filter_map(|name| std::fs::metadata(target.join(name)).ok())
                // Zu große Teildateien verwirft der Download und beginnt von vorn.
                .map(|meta| meta.len())
                .filter(|len| *len <= file.size)
                .max()
                .unwrap_or(0)
        })
        .sum();
    let missing = size - present;
    if missing > 0
        && let Some(free) = free_space(if target.exists() { &target } else { dir })
        && free < missing + DISK_RESERVE
    {
        return Err(Failure::new(
            ErrorCode::Input,
            format!(
                "not enough space: {} GiB free, {} GiB needed plus 2 GiB reserve",
                gib(free),
                gib(missing)
            ),
        ));
    }

    let mut status = "planned";
    if !dry_run {
        std::fs::create_dir_all(&target).map_err(|source| {
            Failure::from(HubError::File {
                path: target.clone(),
                source,
            })
        })?;
        status = "present";
        for file in &files {
            if hub.download(repository, file, &target, &mut progress(file))? {
                status = "downloaded";
            }
        }
    }
    let names: Vec<&str> = files.iter().map(|file| file.name.as_str()).collect();
    let label = match status {
        "planned" => "would download",
        "present" => "already present",
        _ => "downloaded and verified",
    };
    Ok(Output {
        text: format!(
            "{label}: {} ({} GiB) from {}\n{}",
            names.join(", "),
            gib(size),
            entry.download,
            target.display()
        ),
        data: json!({
            "name": entry.name,
            "repository": repository,
            "path": target,
            "files": names,
            "size_bytes": size,
            "status": status,
        }),
    })
}

/// Zeigt den Fortschritt in ganzen Prozent, nur im Terminal.
fn progress(file: &RemoteFile) -> impl FnMut(u64) + '_ {
    let visible = std::io::stderr().is_terminal();
    let mut shown = None;
    move |done| {
        let percent = done.saturating_mul(100) / file.size.max(1);
        if visible && shown != Some(percent) {
            shown = Some(percent);
            let end = if done >= file.size { "\n" } else { "" };
            eprint!("\r{}: {percent}%{end}", file.name);
            let _ = std::io::stderr().flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantization_matches_whole_segments() {
        assert!(has_quant("qwen3-8b-q5_0.gguf", "q5_0"));
        assert!(has_quant(
            "qwen2.5-7b-instruct-q4_k_m-00001-of-00002.gguf",
            "q4_k_m"
        ));
        assert!(!has_quant("qwen3-8b-q4_k_m.gguf", "q4_k"));
        assert!(!has_quant("qwen3-8b-fp16.gguf", "q8_0"));
    }

    #[test]
    fn every_catalog_entry_names_a_repository() {
        for entry in catalog() {
            assert_eq!(entry.repository().split('/').count(), 2, "{}", entry.name);
        }
    }
}
