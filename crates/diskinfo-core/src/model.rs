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

/// Protocol of the cable between the Mac and a PCI Express enclosure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EnclosureLink {
    /// Thunderbolt 1, 2 or 3.
    Thunderbolt,
    /// USB4. Thunderbolt 4 and 5 enclosures are USB4 devices too, and look the same here.
    Usb4,
}

impl EnclosureLink {
    /// Decodes the version byte that every Thunderbolt / USB4 router has in its
    /// configuration space. Its top three bits hold the USB4 major version, which is zero
    /// in the routers that came before USB4 (Thunderbolt 1 to 3).
    pub fn from_router_version(version: u8) -> Self {
        if version >> 5 == 0 {
            EnclosureLink::Thunderbolt
        } else {
            EnclosureLink::Usb4
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            EnclosureLink::Thunderbolt => "Thunderbolt",
            EnclosureLink::Usb4 => "USB4",
        }
    }
}

/// The Thunderbolt or USB4 enclosure that holds a drive. macOS itself only reports such
/// drives as "PCI-Express, external". No unique identifier is read, only product names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Enclosure {
    pub link: EnclosureLink,
    pub vendor: Option<String>,
    pub model: Option<String>,
}

impl Enclosure {
    /// "Vendor Model", without repeating the vendor when the model already starts with it.
    pub fn name(&self) -> Option<String> {
        match (&self.vendor, &self.model) {
            (Some(v), Some(m)) if !m.to_lowercase().starts_with(&v.to_lowercase()) => {
                Some(format!("{v} {m}"))
            }
            (_, Some(m)) => Some(m.clone()),
            (Some(v), None) => Some(v.clone()),
            (None, None) => None,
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
    /// Set for drives in a Thunderbolt or USB4 enclosure.
    pub enclosure: Option<Enclosure>,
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

impl Disk {
    /// How the drive is connected, for display: the enclosure's link when it is known
    /// ("USB4"), otherwise the interconnect that macOS reports ("PCI Express").
    pub fn connection_label(&self) -> &'static str {
        match &self.enclosure {
            Some(enclosure) => enclosure.link.label(),
            None => self.interconnect.label(),
        }
    }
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

    #[test]
    fn tells_thunderbolt_from_usb4_by_router_version() {
        // Thunderbolt 1-3 routers leave the USB4 major version (top three bits) at zero.
        for version in [0x00, 0x02, 0x10] {
            assert_eq!(
                EnclosureLink::from_router_version(version),
                EnclosureLink::Thunderbolt
            );
        }
        // USB4 version 1 and version 2.
        for version in [0x20, 0x40] {
            assert_eq!(
                EnclosureLink::from_router_version(version),
                EnclosureLink::Usb4
            );
        }
    }

    #[test]
    fn enclosure_name_does_not_repeat_the_vendor() {
        let name = |vendor: Option<&str>, model: Option<&str>| {
            Enclosure {
                link: EnclosureLink::Usb4,
                vendor: vendor.map(Into::into),
                model: model.map(Into::into),
            }
            .name()
        };
        assert_eq!(name(Some("Acme"), Some("Box 1")).unwrap(), "Acme Box 1");
        assert_eq!(
            name(Some("Acme"), Some("ACME Box 1")).unwrap(),
            "ACME Box 1"
        );
        assert_eq!(name(Some("Acme"), None).unwrap(), "Acme");
        assert_eq!(name(None, None), None);
    }
}
