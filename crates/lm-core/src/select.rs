//! Suche nach GGUF-Dateien und Auswahl des passenden Modells.

use crate::catalog::CatalogEntry;
use crate::hardware::{Accelerator, Hardware};
use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const MAX_DEPTH: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModelFile {
    pub path: PathBuf,
    /// Größe in Bytes, bei geteilten Modellen die Summe aller Teile.
    pub size: u64,
}

impl ModelFile {
    fn file_name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Selection {
    pub model: ModelFile,
    pub name: String,
    pub reason: String,
}

#[derive(Debug, thiserror::Error)]
pub enum SelectError {
    #[error("Modellverzeichnis {path} ist nicht lesbar: {source}")]
    Unreadable { path: PathBuf, source: io::Error },
    #[error(
        "kein passendes Modell gefunden ({found} GGUF-Dateien geprüft). \
         Empfohlen für diese Hardware: {recommended}. Ein anderes Modell lässt sich mit --model angeben"
    )]
    NoMatch { found: usize, recommended: String },
}

/// Sucht rekursiv nach GGUF-Modellen. Projektoren, Folgeteile und
/// unvollständige geteilte Modelle werden übersprungen.
pub fn scan(dir: &Path) -> Result<Vec<ModelFile>, SelectError> {
    let mut paths = Vec::new();
    // Nur das angegebene Verzeichnis muss lesbar sein, einzelne Unterordner nicht.
    let entries = fs::read_dir(dir).map_err(|source| SelectError::Unreadable {
        path: dir.to_path_buf(),
        source,
    })?;
    collect(entries, 0, &mut paths);
    Ok(group(paths))
}

/// Fasst Dateien (Pfad und Größe) zu Modellen zusammen, siehe [`scan`].
#[must_use]
pub fn group(mut paths: Vec<(PathBuf, u64)>) -> Vec<ModelFile> {
    paths.sort();
    paths
        .iter()
        .filter(|(path, _)| {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            !name.contains("mmproj") && split_part(&name).is_none_or(|split| split.part == 1)
        })
        .filter_map(|(path, size)| {
            Some(ModelFile {
                path: path.clone(),
                size: total_size(path, *size, &paths)?,
            })
        })
        .collect()
}

fn collect(entries: fs::ReadDir, depth: usize, found: &mut Vec<(PathBuf, u64)>) {
    for path in entries.flatten().map(|entry| entry.path()) {
        // `metadata` folgt Symlinks; der Hugging-Face-Cache besteht daraus.
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            if depth < MAX_DEPTH
                && let Ok(entries) = fs::read_dir(&path)
            {
                collect(entries, depth + 1, found);
            }
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
        {
            found.push((path, meta.len()));
        }
    }
}

struct SplitPart {
    base: String,
    part: u32,
    total: u32,
}

/// Zerlegt `name-00001-of-00003.gguf` in Stamm, Nummer des Teils und Anzahl.
fn split_part(name: &str) -> Option<SplitPart> {
    let stem = name.strip_suffix(".gguf")?;
    let (rest, total) = stem.rsplit_once("-of-")?;
    let (base, part) = rest.rsplit_once('-')?;
    let (part, total) = (part.parse().ok()?, total.parse().ok()?);
    (1..=total).contains(&part).then(|| SplitPart {
        base: base.to_owned(),
        part,
        total,
    })
}

/// Größe samt aller Teile; `None`, wenn Teile fehlen.
fn total_size(path: &Path, own: u64, all: &[(PathBuf, u64)]) -> Option<u64> {
    let parse = |p: &Path| split_part(&p.file_name()?.to_string_lossy().to_lowercase());
    let Some(first) = parse(path) else {
        return Some(own);
    };
    (1..=first.total)
        .map(|part| {
            all.iter()
                .find(|(p, _)| {
                    p.parent() == path.parent()
                        && parse(p).is_some_and(|other| {
                            other.part == part
                                && other.total == first.total
                                && other.base == first.base
                        })
                })
                .map(|(_, size)| *size)
        })
        .try_fold(0_u64, |sum, size| sum.checked_add(size?))
}

/// Ob der klein geschriebene Dateiname das Chat-Modell meint, nicht etwa die Base-Variante ohne Chat-Vorlage.
#[must_use]
pub fn is_variant_of(name: &str, pattern: &str) -> bool {
    name.split_once(pattern)
        .is_some_and(|(_, rest)| !rest.contains("base"))
}

/// Kleinere Zahl = bevorzugte Quantisierung. Metal hat Luft für Qualität, die CPU braucht Tempo.
fn quantization_rank(name: &str, accelerator: Accelerator) -> usize {
    let order = match accelerator {
        Accelerator::Metal => [
            "q8_0", "q6_k", "q5_k_m", "q5_k_s", "q5_0", "q4_k_m", "q4_k_s", "q4_0", "q3_k_m",
        ],
        Accelerator::Cpu => [
            "q4_k_m", "q4_k_s", "q4_0", "q5_k_m", "q5_k_s", "q5_0", "q6_k", "q8_0", "q3_k_m",
        ],
    };
    order
        .iter()
        .position(|quant| name.contains(quant))
        .unwrap_or(order.len())
}

/// Dateinamen aller Teile eines Modells; bei ungeteilten nur der Name selbst.
/// Schreibweise und Stellenzahl bleiben erhalten.
#[must_use]
pub fn part_names(first: &str) -> Vec<String> {
    let lower = first.to_lowercase();
    let whole = || vec![first.to_owned()];
    // Kleinschreibung kann bei Nicht-ASCII die Positionen verschieben.
    if !first.is_ascii() {
        return whole();
    }
    let (Some(split), Some(of)) = (split_part(&lower), lower.rfind("-of-")) else {
        return whole();
    };
    let digits = split.base.len() + 1..of;
    (1..=split.total)
        .map(|part| {
            let width = digits.len();
            format!(
                "{}{part:0width$}{}",
                &first[..digits.start],
                &first[digits.end..]
            )
        })
        .collect()
}

/// Speicherbedarf des Modells samt Kontext.
fn memory(file: &ModelFile, entry: &CatalogEntry, context_tokens: u32) -> u64 {
    file.size + entry.kv_kib_per_token * 1024 * u64::from(context_tokens)
}

/// Die beste Datei dieses Modells, die samt Kontext ins Speicherbudget passt.
#[must_use]
pub fn best_file<'a>(
    files: &'a [ModelFile],
    entry: &CatalogEntry,
    hardware: &Hardware,
    context_tokens: u32,
) -> Option<&'a ModelFile> {
    files
        .iter()
        .filter(|file| is_variant_of(&file.file_name(), &entry.pattern))
        .filter(|file| memory(file, entry, context_tokens) <= hardware.memory_budget())
        .min_by_key(|file| quantization_rank(&file.file_name(), hardware.accelerator))
}

/// Wählt das ranghöchste Modell, das samt Kontext ins Speicherbudget passt.
pub fn select(
    files: &[ModelFile],
    catalog: &[CatalogEntry],
    hardware: &Hardware,
    context_tokens: u32,
) -> Result<Selection, SelectError> {
    let budget = hardware.memory_budget();
    let suitable = || catalog.iter().filter(|entry| entry.suits(hardware));

    for entry in suitable() {
        if let Some(model) = best_file(files, entry, hardware, context_tokens) {
            return Ok(Selection {
                model: model.clone(),
                name: entry.name.clone(),
                reason: format!(
                    "bestes vorhandenes Modell für diese Hardware; braucht etwa {} von {} GiB Budget",
                    gib(memory(model, entry, context_tokens)),
                    gib(budget)
                ),
            });
        }
    }

    Err(SelectError::NoMatch {
        found: files.len(),
        recommended: suitable().next().map_or_else(
            || "keines aus dem Katalog".to_owned(),
            |entry| format!("{} ({})", entry.name, entry.download),
        ),
    })
}

/// Bytes als GiB mit einer Nachkommastelle.
#[must_use]
pub fn gib(bytes: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let value = bytes as f64 / crate::hardware::GIB as f64;
    format!("{value:.1}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::catalog;
    use crate::hardware::GIB;

    const CTX: u32 = 8192;

    fn hardware(accelerator: Accelerator, ram_gib: u64) -> Hardware {
        Hardware {
            ram_bytes: ram_gib * GIB,
            cores: 8,
            accelerator,
        }
    }

    fn file(name: &str, size_mib: u64) -> ModelFile {
        ModelFile {
            path: PathBuf::from(name),
            size: size_mib * 1024 * 1024,
        }
    }

    fn all_files() -> Vec<ModelFile> {
        vec![
            file("Qwen3-1.7B-Q8_0.gguf", 1_800),
            file("Qwen3-4B-Q4_K_M.gguf", 2_500),
            file("Qwen3-8B-Q4_K_M.gguf", 5_000),
            file("Qwen3-8B-Q8_0.gguf", 8_700),
            file("Unbekannt-70B-Q4_K_M.gguf", 40_000),
        ]
    }

    fn chosen(hw: &Hardware) -> String {
        let selection = select(&all_files(), &catalog(), hw, CTX).unwrap();
        selection.model.path.display().to_string()
    }

    #[test]
    fn mac_studio_prefers_8b_in_high_quality() {
        assert_eq!(
            chosen(&hardware(Accelerator::Metal, 64)),
            "Qwen3-8B-Q8_0.gguf"
        );
    }

    #[test]
    fn small_mac_falls_back_to_smaller_quantization() {
        // 70 % von 16 GiB = 11,2 GiB: Q8_0 passt samt Kontext noch, bei 13 GiB nicht mehr.
        let files = vec![
            file("Qwen3-8B-Q8_0.gguf", 11_000),
            file("Qwen3-8B-Q4_K_M.gguf", 5_000),
        ];
        let hw = hardware(Accelerator::Metal, 16);
        let selection = select(&files, &catalog(), &hw, CTX).unwrap();
        assert_eq!(selection.model.path, PathBuf::from("Qwen3-8B-Q4_K_M.gguf"));
    }

    #[test]
    fn cpu_uses_small_models() {
        assert_eq!(
            chosen(&hardware(Accelerator::Cpu, 64)),
            "Qwen3-4B-Q4_K_M.gguf"
        );
        assert_eq!(
            chosen(&hardware(Accelerator::Cpu, 16)),
            "Qwen3-1.7B-Q8_0.gguf"
        );
    }

    #[test]
    fn missing_model_names_recommendation() {
        let files = vec![file("Unbekannt-70B-Q4_K_M.gguf", 40_000)];
        let hw = hardware(Accelerator::Metal, 64);
        let error = select(&files, &catalog(), &hw, CTX)
            .unwrap_err()
            .to_string();
        assert!(error.contains("Qwen3-8B"), "{error}");
        assert!(error.contains("--model"), "{error}");
    }

    #[test]
    fn scan_joins_split_models_and_skips_projectors() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("repo");
        fs::create_dir(&sub).unwrap();
        for (name, size) in [
            ("big-00001-of-00002.gguf", 10),
            ("big-00002-of-00002.gguf", 7),
            ("mmproj-big.gguf", 3),
            ("single.GGUF", 5),
            ("readme.txt", 9),
        ] {
            fs::write(sub.join(name), vec![0; size]).unwrap();
        }
        let found: Vec<_> = scan(dir.path())
            .unwrap()
            .into_iter()
            .map(|f| (f.file_name(), f.size))
            .collect();
        assert_eq!(
            found,
            [
                ("big-00001-of-00002.gguf".to_owned(), 17),
                ("single.gguf".to_owned(), 5)
            ]
        );
    }

    #[test]
    fn scan_skips_incomplete_split_models() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            "a-00001-of-00003.gguf",
            "a-00003-of-00003.gguf",
            "a-00001-of-00002.gguf",
            "a-00002-of-00002.gguf",
            "Qwen3-8B-mmproj-F16.gguf",
        ] {
            fs::write(dir.path().join(name), "xy").unwrap();
        }
        let found = scan(dir.path()).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].file_name(), "a-00001-of-00002.gguf");
        assert_eq!(found[0].size, 4);
    }

    #[test]
    fn base_models_are_not_selected() {
        let files = vec![file("Qwen3-8B-Base-Q8_0.gguf", 5_000)];
        let hw = hardware(Accelerator::Metal, 64);
        assert!(select(&files, &catalog(), &hw, CTX).is_err());
    }

    #[test]
    fn part_names_cover_all_parts() {
        assert_eq!(part_names("A-Q8.gguf"), ["A-Q8.gguf"]);
        assert_eq!(
            part_names("A-00001-of-00002.gguf"),
            ["A-00001-of-00002.gguf", "A-00002-of-00002.gguf"]
        );
        assert_eq!(
            part_names("A-1-of-2-0001-OF-0002.GGUF"),
            ["A-1-of-2-0001-OF-0002.GGUF", "A-1-of-2-0002-OF-0002.GGUF"]
        );
    }

    #[test]
    fn scan_reports_missing_directory() {
        let error = scan(Path::new("/gibt/es/nicht")).unwrap_err();
        assert!(matches!(error, SelectError::Unreadable { .. }));
    }
}
