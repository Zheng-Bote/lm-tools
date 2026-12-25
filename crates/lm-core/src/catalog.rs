//! Eingebauter Katalog der empfohlenen Modelle.

use crate::hardware::{Accelerator, GIB, Hardware};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogEntry {
    pub name: String,
    pub pattern: String,
    pub download: String,
    pub kv_kib_per_token: u64,
    metal_min_ram_gib: Option<u64>,
    cpu_min_ram_gib: Option<u64>,
}

impl CatalogEntry {
    /// Name des Repositorys auf Hugging Face, etwa `Qwen/Qwen3-8B-GGUF`.
    #[must_use]
    pub fn repository(&self) -> &str {
        self.download
            .strip_prefix("https://huggingface.co/")
            .unwrap_or(&self.download)
    }

    /// Ob das Modell auf dieser Hardware überhaupt empfohlen ist.
    #[must_use]
    pub fn suits(&self, hardware: &Hardware) -> bool {
        let minimum = match hardware.accelerator {
            Accelerator::Metal => self.metal_min_ram_gib,
            Accelerator::Cpu => self.cpu_min_ram_gib,
        };
        // Linux meldet etwas weniger als den verbauten RAM, daher 10 % Toleranz.
        minimum.is_some_and(|gib| hardware.ram_bytes >= gib * GIB / 10 * 9)
    }
}

#[derive(Deserialize)]
struct CatalogFile {
    model: Vec<CatalogEntry>,
}

/// Die Einträge in Rangfolge, das beste Modell zuerst.
///
/// # Panics
/// Nur wenn die einkompilierte `models.toml` ungültig ist; ein Test deckt das ab.
#[must_use]
pub fn catalog() -> Vec<CatalogEntry> {
    toml::from_str::<CatalogFile>(include_str!("models.toml"))
        .expect("models.toml ist gültig")
        .model
}
