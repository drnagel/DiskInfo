//! # diskinfo-core
//!
//! The engine behind DiskInfo: finds the physical drives of a Mac, reads their
//! S.M.A.R.T. / NVMe health data through IOKit, and evaluates their health with
//! rules ported from CrystalDiskInfo.
//!
//! Everything except the [`scan`] back end is platform independent, so parsing and
//! health rules are unit-tested on any OS.
//!
//! ```no_run
//! let disks = diskinfo_core::scan(&diskinfo_core::ScanOptions::default())?;
//! for disk in &disks {
//!     println!("{}: {}", disk.model, disk.health.status.label());
//! }
//! # Ok::<(), diskinfo_core::Error>(())
//! ```

pub mod error_log;
pub mod format;
pub mod health;
pub mod model;
pub mod nvme;
pub mod report;

#[cfg(target_os = "macos")]
mod macos;

pub use health::Thresholds;
pub use model::{
    mask_serial, Disk, Enclosure, EnclosureLink, HealthReport, HealthStatus, Interconnect,
    Protocol, SmartData,
};

use error_log::NvmeErrorLog;
use nvme::{NvmeIdentify, NvmeSmartLog};

/// Error returned when drives cannot be enumerated at all.
/// (Per-drive problems are reported in [`Disk::smart_unavailable_reason`] instead.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Options for [`scan`].
#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    /// Also list virtual devices (mounted disk images) and devices without media
    /// (such as an empty card reader).
    pub include_virtual: bool,
    pub thresholds: Thresholds,
}

/// Lists the physical drives of this Mac with their health data.
pub fn scan(opts: &ScanOptions) -> Result<Vec<Disk>, Error> {
    #[cfg(target_os = "macos")]
    {
        macos::scan(opts)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = opts;
        Err(Error("DiskInfo can only read drives on macOS".into()))
    }
}

/// Turns raw NVMe structures into the attribute table, the health verdict and the
/// feature list. Shared by the platform back end and the tests.
pub(crate) fn build_nvme_smart(
    model: &str,
    identify: Option<NvmeIdentify>,
    log: NvmeSmartLog,
    error_log: Option<NvmeErrorLog>,
    thresholds: &Thresholds,
) -> (SmartData, HealthReport, Vec<String>) {
    let vendor = identify.as_ref().map(|id| id.pci_vendor_id);
    let mut attributes = nvme::attributes(&log);
    health::annotate_nvme_attributes(model, vendor, &log, &mut attributes, thresholds);
    let report = health::evaluate_nvme(model, vendor, &log, thresholds);

    let mut features = vec!["S.M.A.R.T.".to_string()];
    if let Some(id) = &identify {
        if id.supports_trim {
            features.push("TRIM".into());
        }
        if id.volatile_write_cache {
            features.push("VolatileWriteCache".into());
        }
    }

    (
        SmartData::Nvme {
            identify,
            log,
            error_log,
            attributes,
        },
        report,
        features,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nvme::tests::{sample_identify, sample_log};

    #[test]
    fn builds_nvme_report_end_to_end() {
        let identify = NvmeIdentify::parse(&sample_identify()).unwrap();
        let log = NvmeSmartLog::parse(&sample_log()).unwrap();
        let (smart, report, features) = build_nvme_smart(
            &identify.model.clone(),
            Some(identify),
            log,
            None,
            &Thresholds::SSD,
        );
        assert_eq!(report.status, HealthStatus::Good);
        assert_eq!(features, vec!["S.M.A.R.T.", "TRIM", "VolatileWriteCache"]);
        let json = serde_json::to_value(&smart).unwrap();
        assert_eq!(json["kind"], "nvme");
        assert_eq!(json["attributes"].as_array().unwrap().len(), 15);
    }
}
