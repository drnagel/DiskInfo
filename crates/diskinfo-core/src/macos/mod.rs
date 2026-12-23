//! macOS back end: enumerates physical drives in the I/O Registry and reads their
//! health data.
//!
//! Registry layout (simplified):
//!
//! ```text
//! IONVMeController / AppleANS*NVMeController      <- may carry "NVMe SMART Capable"
//!   IONVMeBlockStorageDevice (IOBlockStorageDevice) <- "Device/Protocol Characteristics"
//!     IOBlockStorageDriver
//!       IOMedia (Whole = true, "BSD Name" = disk0)   <- size, BSD name
//! ```

mod enclosure;
mod ffi;
mod nvme_smart;
mod page_buffer;
mod registry;

use std::sync::Mutex;

use crate::error_log::NvmeErrorLog;
use crate::model::{Disk, HealthReport, Interconnect, Protocol};
use crate::nvme::{NvmeIdentify, NvmeSmartLog};
use crate::{build_nvme_smart, Error, ScanOptions};

use ffi::{ATA_SMART_CAPABLE_KEY, NVME_SMART_CAPABLE_KEY};
use nvme_smart::NvmeSmartClient;
use registry::{services_of_class, IoObject};

/// How far up the registry to look for the SMART-capable entry.
const MAX_PARENT_LEVELS: usize = 8;
/// How deep to look for the whole-disk IOMedia below a block storage device.
const MAX_CHILD_DEPTH: usize = 4;

pub fn scan(opts: &ScanOptions) -> Result<Vec<Disk>, Error> {
    let devices = services_of_class(b"IOBlockStorageDevice\0").map_err(Error)?;
    let mut disks: Vec<Disk> = devices.iter().map(|d| read_device(d, opts)).collect();

    if !opts.include_virtual {
        // Skip disk images and devices without media (e.g. an empty card reader).
        disks.retain(|d| d.interconnect != Interconnect::Virtual && d.bsd_name.is_some());
    }
    disks.sort_by_key(|d| bsd_sort_key(d.bsd_name.as_deref()));
    Ok(disks)
}

/// Sorts `disk2` before `disk10`; drives without a BSD name go last.
fn bsd_sort_key(name: Option<&str>) -> (u32, String) {
    match name {
        Some(n) => (
            n.trim_start_matches("disk").parse().unwrap_or(u32::MAX - 1),
            n.to_string(),
        ),
        None => (u32::MAX, String::new()),
    }
}

fn read_device(device: &IoObject, opts: &ScanOptions) -> Disk {
    let chars = device.dict_property("Device Characteristics");
    let proto = device.dict_property("Protocol Characteristics");

    let interconnect = proto
        .as_ref()
        .and_then(|p| p.string("Physical Interconnect"))
        .map(|s| Interconnect::from_iokit(&s))
        .unwrap_or(Interconnect::Other);
    let internal = proto
        .as_ref()
        .and_then(|p| p.string("Physical Interconnect Location"))
        .map(|s| s == "Internal");
    let solid_state = chars
        .as_ref()
        .and_then(|c| c.string("Medium Type"))
        .map(|s| s == "Solid State");

    let media = device.find_descendant(
        &|o: &IoObject| o.conforms_to(b"IOMedia\0") && o.bool_property("Whole").unwrap_or(false),
        MAX_CHILD_DEPTH,
    );

    let mut disk = Disk {
        bsd_name: media.as_ref().and_then(|m| m.string_property("BSD Name")),
        model: chars
            .as_ref()
            .and_then(|c| c.string("Product Name"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown drive".to_string()),
        firmware: chars
            .as_ref()
            .and_then(|c| c.string("Product Revision Level"))
            .filter(|s| !s.is_empty()),
        serial: chars
            .as_ref()
            .and_then(|c| c.string("Serial Number"))
            .filter(|s| !s.is_empty()),
        vendor: chars
            .as_ref()
            .and_then(|c| c.string("Vendor Name"))
            .filter(|s| !s.is_empty()),
        size_bytes: media.as_ref().and_then(|m| m.u64_property("Size")),
        interconnect,
        enclosure: match interconnect {
            Interconnect::Usb | Interconnect::AppleFabric | Interconnect::Virtual => None,
            _ => enclosure::find(device),
        },
        internal,
        solid_state,
        protocol: Protocol::None,
        features: Vec::new(),
        standard: None,
        smart: None,
        health: HealthReport::unknown("S.M.A.R.T. data not read"),
        smart_unavailable_reason: None,
    };

    if let Some(entry) = device.self_or_ancestor_with(NVME_SMART_CAPABLE_KEY, MAX_PARENT_LEVELS) {
        disk.protocol = Protocol::Nvme;
        disk.standard = Some("NVM Express".into());
        match read_nvme(&entry) {
            Ok(data) => apply_nvme(&mut disk, data, opts),
            Err(e) => set_unavailable(
                &mut disk,
                format!("NVMe health data could not be read: {e}"),
            ),
        }
    } else if device
        .self_or_ancestor_with(ATA_SMART_CAPABLE_KEY, MAX_PARENT_LEVELS)
        .is_some()
    {
        disk.protocol = Protocol::Ata;
        disk.features.push("S.M.A.R.T.".into());
        set_unavailable(
            &mut disk,
            "the drive offers ATA/SATA S.M.A.R.T. data, but DiskInfo cannot read it yet",
        );
    } else {
        let reason = match interconnect {
            Interconnect::Usb => {
                "S.M.A.R.T. data cannot be read through this USB device: macOS does not support it"
            }
            Interconnect::Virtual => "virtual device (disk image) has no S.M.A.R.T. data",
            _ => "the drive does not expose S.M.A.R.T. data to macOS",
        };
        set_unavailable(&mut disk, reason);
    }
    disk
}

/// Everything read from one NVMe drive. Only the health log is required for a verdict.
struct NvmeData {
    identify: Option<NvmeIdentify>,
    log: NvmeSmartLog,
    error_log: Option<NvmeErrorLog>,
}

/// One NVMe read at a time. The user client of a drive can refuse a second connection while
/// the first is open, and the drive would then be shown as "Unknown" until the next scan.
static NVME_PLUGIN: Mutex<()> = Mutex::new(());

fn read_nvme(entry: &IoObject) -> Result<NvmeData, String> {
    // The lock protects no data of ours, so a panic elsewhere does not matter.
    let _guard = NVME_PLUGIN.lock().unwrap_or_else(|e| e.into_inner());
    let client = NvmeSmartClient::open(entry)?;
    let log = NvmeSmartLog::parse(&client.smart_log()?)?;
    let identify = client
        .identify_controller()
        .ok()
        .and_then(|buf| NvmeIdentify::parse(&buf).ok())
        .filter(|id| !id.model.is_empty());
    let capacity = identify.as_ref().map_or(1, |id| id.error_log_capacity);
    let error_log = client
        .error_log(capacity)
        .ok()
        .map(|buf| NvmeErrorLog::parse(&buf, capacity));
    Ok(NvmeData {
        identify,
        log,
        error_log,
    })
}

fn apply_nvme(disk: &mut Disk, data: NvmeData, opts: &ScanOptions) {
    let NvmeData {
        identify,
        log,
        error_log,
    } = data;
    if let Some(id) = &identify {
        disk.model = id.model.clone();
        if !id.firmware.is_empty() {
            disk.firmware = Some(id.firmware.clone());
        }
        if !id.serial.is_empty() {
            disk.serial = Some(id.serial.clone());
        }
        disk.standard = Some(id.standard());
        if disk.size_bytes.is_none() {
            disk.size_bytes = id.total_capacity_bytes;
        }
    }
    // Every drive that answers here is an SSD.
    disk.solid_state.get_or_insert(true);

    let (smart, health, features) =
        build_nvme_smart(&disk.model, identify, log, error_log, &opts.thresholds);
    disk.features = features;
    disk.smart = Some(smart);
    disk.health = health;
}

fn set_unavailable(disk: &mut Disk, reason: impl Into<String>) {
    let reason = reason.into();
    disk.health = HealthReport::unknown(reason.clone());
    disk.smart_unavailable_reason = Some(reason);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_bsd_names_numerically() {
        let mut names = vec![Some("disk10"), None, Some("disk2"), Some("disk0")];
        names.sort_by_key(|n| bsd_sort_key(*n));
        assert_eq!(
            names,
            vec![Some("disk0"), Some("disk2"), Some("disk10"), None]
        );
    }

    /// Heap corruption here shows up as a crash of the whole test run (see `page_buffer`).
    /// On machines without a readable NVMe drive it only checks that scans agree.
    #[test]
    fn concurrent_scans_are_safe_and_agree() {
        let read = || -> Vec<_> {
            scan(&ScanOptions::default())
                .unwrap()
                .into_iter()
                .map(|d| (d.bsd_name, d.smart.is_some(), d.enclosure))
                .collect()
        };
        let expected = read();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| (0..10).for_each(|_| assert_eq!(read(), expected)));
            }
        });
    }
}
