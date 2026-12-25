//! Erkennung der Hardware, soweit sie für die Modellauswahl zählt.

use serde::Serialize;
use sysinfo::{MemoryRefreshKind, RefreshKind, System};

pub const GIB: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Accelerator {
    Metal,
    Cpu,
}

#[derive(Debug, Clone, Serialize)]
pub struct Hardware {
    pub ram_bytes: u64,
    pub cores: usize,
    pub accelerator: Accelerator,
}

impl Hardware {
    pub fn detect() -> Result<Self, sysinfo::Error> {
        let system = System::new_with_specifics(
            RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram()),
        )?;
        // `available_parallelism` kennt anders als sysinfo die Grenzen von Containern.
        let available = std::thread::available_parallelism().map_or(1, usize::from);
        let cores = System::physical_core_count().map_or(available, |c| c.min(available));
        // Intel-Macs haben zwar Metal, aber keinen gemeinsamen Speicher; dort rechnet die CPU.
        let accelerator = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            Accelerator::Metal
        } else {
            Accelerator::Cpu
        };
        Ok(Self {
            ram_bytes: system.total_memory(),
            cores,
            accelerator,
        })
    }

    /// Speicher, den Modell und Kontext zusammen höchstens belegen sollen.
    #[must_use]
    pub fn memory_budget(&self) -> u64 {
        let percent = match self.accelerator {
            Accelerator::Metal => 70,
            Accelerator::Cpu => 50,
        };
        self.ram_bytes / 100 * percent
    }
}
