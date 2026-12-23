//! Finds the Thunderbolt or USB4 enclosure that holds a drive.
//!
//! PCI Express is tunnelled through the cable, so macOS reports a drive in such an
//! enclosure like any other PCI Express drive, only external. The PCI bridge that ends the
//! tunnel does keep a link to the enclosure:
//!
//! ```text
//! IOThunderboltSwitch...                 <- the enclosure's router: names and version
//!   IOThunderboltPort (PCIe adapter)     <- registry entry ID = "Thunderbolt Entry ID"
//!
//! IOPCIDevice (bridge)                   <- "Thunderbolt Entry ID"
//!   IOPCIDevice (bridge)
//!     IOPCIDevice (NVMe controller)
//!       IONVMeController
//!         IONVMeBlockStorageDevice
//! ```

use super::registry::{service_with_id, IoObject};
use crate::model::{Enclosure, EnclosureLink};

/// Levels to climb from the block storage device to the bridge that ends the tunnel.
const MAX_BRIDGE_LEVELS: usize = 16;
/// Levels to climb from the PCIe adapter to its router.
const MAX_ROUTER_LEVELS: usize = 4;

/// The enclosure of a PCI Express or SATA drive, or `None` for a drive inside the Mac or
/// when macOS does not say. The nearest bridge is the right one: with chained devices, the
/// ones further up belong to a dock and to the Mac itself.
///
/// Do not call it for USB drives. One plugged into a Thunderbolt dock would find the dock.
pub fn find(device: &IoObject) -> Option<Enclosure> {
    let bridge = device.self_or_ancestor_with("Thunderbolt Entry ID", MAX_BRIDGE_LEVELS)?;
    let port = service_with_id(bridge.u64_property("Thunderbolt Entry ID")?)?;
    let router = port.self_or_ancestor_of_class(b"IOThunderboltSwitch\0", MAX_ROUTER_LEVELS)?;
    // Depth 0 is the Mac's own router.
    if router.u64_property("Depth")? == 0 {
        return None;
    }
    let version = u8::try_from(router.u64_property("Thunderbolt Version")?).ok()?;
    let text = |key: &str| router.string_property(key).filter(|s| !s.is_empty());
    Some(Enclosure {
        link: EnclosureLink::from_router_version(version),
        vendor: text("Device Vendor Name"),
        model: text("Device Model Name"),
    })
}
