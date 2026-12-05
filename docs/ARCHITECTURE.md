# Architecture

```text
┌────────────────────────────┐   ┌──────────────────────────────┐
│ diskinfo-cli (`diskinfo`)  │   │ SwiftUI app (phase 3)        │
│ text / JSON reports        │   │ via UniFFI bindings          │
└─────────────┬──────────────┘   └───────────────┬──────────────┘
              └───────────────┬──────────────────┘
                 ┌────────────┴─────────────┐
                 │ diskinfo-core            │
                 │  model    data types     │  platform independent,
                 │  nvme     log parsing    │  unit-tested anywhere
                 │  health   ported rules   │
                 │  format   units          │
                 │  macos/   IOKit back end │  macOS only
                 └──────────────────────────┘
```

All logic lives in `diskinfo-core`. Front ends only format what it returns, so the CLI and
the future app always show the same verdict.

## Data flow

1. `scan()` asks IOKit for every `IOBlockStorageDevice` (one per physical drive, plus disk
   images).
2. For each device it reads, from the I/O Registry:
   * `Device Characteristics` → model, firmware, serial, medium type,
   * `Protocol Characteristics` → interconnect (Apple Fabric, PCI-Express, USB, ...) and
     whether the drive is internal,
   * the whole-disk `IOMedia` child → BSD name (`disk0`) and size.
3. It walks up from the device to the first entry with the `NVMe SMART Capable` property
   and opens Apple's NVMe SMART user client on it (see below).
4. The raw 512-byte health log and the 4096-byte Identify Controller data are parsed by
   `nvme.rs`.
5. `health.rs` applies the CrystalDiskInfo rules and builds the attribute table.
6. The result is a list of `Disk` values (serializable with serde).

Per-drive problems never abort the scan. They end up in `Disk::smart_unavailable_reason`,
and the drive is rated "Unknown".

## The NVMe SMART user client

macOS has no public `ioctl` for NVMe admin commands. Instead, the NVMe storage family offers
a CFPlugIn (COM-style) user client:

| Item | Value |
|---|---|
| Marker property | `"NVMe SMART Capable" = Yes` |
| Plug-in type | `kIONVMeSMARTUserClientTypeID` AA0FA6F9-C2D6-457F-B10B-59A13253292F |
| Interface | `kIONVMeSMARTInterfaceID` CCD1DB19-FD9A-4DAF-BF95-12454B230AB6 |

Opening sequence (`macos/nvme_smart.rs`):

1. `IOCreatePlugInInterfaceForService(entry, pluginType, kIOCFPlugInInterfaceID, ...)`
2. `QueryInterface(kIONVMeSMARTInterfaceID)` → `IONVMeSMARTInterface **`
3. `SMARTReadData` (falls back to `GetLogPage(0x02)`) and `GetIdentifyData(ns = 0)`
4. `Release` + `IODestroyPlugInInterface` on drop

The vtable layout is declared in `macos/ffi.rs`:

| Offset | Slot |
|---|---|
| 0-31 | IUnknown (`_reserved`, `QueryInterface`, `AddRef`, `Release`) |
| 32 / 34 | `version`, `revision` (u16) |
| 40 | `SMARTReadData(iface, *mut [u8; 512])` |
| 48 | `GetIdentifyData(iface, *mut [u8; 4096], ns)` |
| 56, 64 | reserved |
| 72 | `GetLogPage(iface, buf, log_id, num_dwords_zero_based)` |

No root privileges or entitlements are required for this interface.

## Why USB drives show "Unknown"

S.M.A.R.T. over USB needs the host to send ATA or NVMe commands wrapped in SCSI
(SAT / vendor pass-through). macOS's USB mass-storage driver does not expose that to user
space. The only way is a third-party kernel extension (for example the old SAT SMART
Driver), and current macOS versions discourage those. DiskInfoMac does not install drivers.

## Safety

* The core only **reads**. It never sends commands that change drive state.
* All FFI is confined to `macos/`. Registry objects are wrapped in `IoObject`, which
  releases them on drop. CF objects use the `core-foundation` crate's reference counting.
* Buffers passed to IOKit are always the full size the interface expects (512 or 4096 bytes).
