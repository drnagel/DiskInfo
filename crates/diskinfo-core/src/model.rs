//! Platform-independent data model shared by the CLI and (later) the GUI.

use serde::Serialize;

use crate::error_log::NvmeErrorLog;
use crate::nvme::{NvmeAttribute, NvmeIdentify, NvmeSmartLog};

/// Overall health verdict, using the same three levels (plus "unknown")
/// that CrystalDiskInfo shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Good,
    Caution,
    Bad,
    Unknown,
}

impl HealthStatus {
    pub fn label(self) -> &'static str {
        match self {
            HealthStatus::Good => "Good",
            HealthStatus::Caution => "Caution",
            HealthStatus::Bad => "Bad",
            HealthStatus::Unknown => "Unknown",
        }
    }
}

/// How the drive is attached to the Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Interconnect {
    /// Apple Silicon internal storage (ANS controller on the SoC fabric).
    AppleFabric,
    PciExpress,
    Sata,
    Usb,
    Thunderbolt,
    Virtual,
    Other,
}

impl Interconnect {
    pub fn from_iokit(value: &str) -> Self {
        match value.trim() {
            "Apple Fabric" => Interconnect::AppleFabric,
            "PCI-Express" | "PCI" | "PCIe" => Interconnect::PciExpress,
            "SATA" | "Serial ATA" | "ATA" => Interconnect::Sata,
            "USB" => Interconnect::Usb,
            "Thunderbolt" => Interconnect::Thunderbolt,
            "Virtual Interface" | "File" => Interconnect::Virtual,
            _ => Interconnect::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Interconnect::AppleFabric => "Apple Fabric",
            Interconnect::PciExpress => "PCI Express",
            Interconnect::Sata => "SATA",
            Interconnect::Usb => "USB",
            Interconnect::Thunderbolt => "Thunderbolt",
            Interconnect::Virtual => "Virtual",
            Interconnect::Other => "Other",
        }
    }
}

/// Which health protocol the drive exposes through macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    Nvme,
    Ata,
    None,
}

/// S.M.A.R.T. data that could be read from a drive.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SmartData {
    Nvme {
        identify: Option<NvmeIdentify>,
        log: NvmeSmartLog,
        /// `None` when the drive or macOS refuses the request (e.g. Apple's internal SSDs).
        error_log: Option<NvmeErrorLog>,
        attributes: Vec<NvmeAttribute>,
    },
}

/// One physical drive as seen by macOS, plus whatever health data could be read.
#[derive(Debug, Clone, Serialize)]
pub struct Disk {
    /// BSD device name of the whole disk, e.g. `disk0`.
    pub bsd_name: Option<String>,
    pub model: String,
    pub firmware: Option<String>,
    /// Serial number. Front ends should mask it by default (see [`mask_serial`]).
    pub serial: Option<String>,
    pub vendor: Option<String>,
    pub size_bytes: Option<u64>,
    pub interconnect: Interconnect,
    /// True when macOS reports the drive as internal.
    pub internal: Option<bool>,
    pub solid_state: Option<bool>,
    pub protocol: Protocol,
    /// Supported features in the style of CrystalDiskInfo ("S.M.A.R.T.", "TRIM", ...).
    pub features: Vec<String>,
    /// Interface standard, e.g. "NVM Express 1.4".
    pub standard: Option<String>,
    pub smart: Option<SmartData>,
    pub health: HealthReport,
    /// Human-readable explanation when S.M.A.R.T. data is not available.
    pub smart_unavailable_reason: Option<String>,
}

/// Result of evaluating a drive's health with CrystalDiskInfo's rules.
#[derive(Debug, Clone, Serialize)]
pub struct HealthReport {
    pub status: HealthStatus,
    /// Remaining life in percent (100 = new), when the drive reports it.
    pub life_percent: Option<u8>,
    pub temperature_celsius: Option<i32>,
    pub temperature_status: HealthStatus,
    /// Short reasons for a non-good verdict.
    pub reasons: Vec<String>,
}

impl HealthReport {
    pub fn unknown(reason: impl Into<String>) -> Self {
        HealthReport {
            status: HealthStatus::Unknown,
            life_percent: None,
            temperature_celsius: None,
            temperature_status: HealthStatus::Unknown,
            reasons: vec![reason.into()],
        }
    }
}

/// Mask a serial number so reports can be shared publicly
/// (keeps the first two characters, e.g. `0B********`).
pub fn mask_serial(serial: &str) -> String {
    let chars: Vec<char> = serial.chars().collect();
    if chars.len() <= 2 {
        return "*".repeat(chars.len());
    }
    let visible: String = chars[..2].iter().collect();
    format!("{visible}{}", "*".repeat(chars.len() - 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_serials() {
        assert_eq!(mask_serial("ABCDEF1234"), "AB********");
        assert_eq!(mask_serial("AB"), "**");
        assert_eq!(mask_serial(""), "");
    }

    #[test]
    fn maps_iokit_interconnects() {
        assert_eq!(
            Interconnect::from_iokit("Apple Fabric"),
            Interconnect::AppleFabric
        );
        assert_eq!(Interconnect::from_iokit("USB"), Interconnect::Usb);
        assert_eq!(
            Interconnect::from_iokit("Virtual Interface"),
            Interconnect::Virtual
        );
        assert_eq!(Interconnect::from_iokit("Something"), Interconnect::Other);
    }
}
