# Architecture

```text
┌────────────────────────────┐   ┌──────────────────────────────┐
│ diskinfo-cli (`diskinfo`)  │   │ SwiftUI app (app/)           │
│ text / JSON reports        │   │ decodes JSON with Codable    │
└─────────────┬──────────────┘   └───────────────┬──────────────┘
              │                  ┌───────────────┴──────────────┐
              │                  │ diskinfo-ffi (static lib)    │
              │                  │ C ABI: diskinfo_scan_json()  │
              │                  └───────────────┬──────────────┘
              └───────────────┬──────────────────┘
                 ┌────────────┴─────────────┐
                 │ diskinfo-core            │
                 │  model    data types     │  platform independent,
                 │  nvme     log parsing    │  unit-tested anywhere
                 │  error_log  error list   │
                 │  health   ported rules   │
                 │  format   units          │
                 │  macos/   IOKit back end │  macOS only
                 └──────────────────────────┘
```

All logic lives in `diskinfo-core`. Front ends only format what it returns, so the CLI and
the app always show the same verdict.

## Rust ↔ Swift bridge

The app talks to the core through four C functions declared in
`crates/diskinfo-ffi/include/diskinfo.h`:

| Function | Purpose |
|---|---|
| `diskinfo_scan_json(include_virtual, alarm_temp, life_caution)` | Scans and returns a JSON document (never NULL) |
| `diskinfo_scan_report(include_virtual, alarm_temp, life_caution, show_serial)` | Scans and returns the plain-text report ("Copy Report") |
| `diskinfo_string_free(char *)` | Frees either string |
| `diskinfo_core_version()` | Static version string |

The JSON is an envelope `{ "schema_version": 1, "core_version": "…", "disks": [...] }` (or
`"error"` instead of `"disks"`). Each disk is exactly what `diskinfo --json` prints. The Swift
side (`app/Sources/DiskInfo/Models.swift`) decodes it with `Codable` and
`.convertFromSnakeCase`.

Why JSON over a C ABI instead of a binding generator such as UniFFI:

* the boundary is four functions, so there is no generated code to keep in sync;
* the core can add fields without breaking older app builds (unknown keys are ignored);
* the same JSON is already a public, tested output of the CLI.

The scan runs on a background task in the app; panics in the core are caught at the boundary
and returned as an `error` envelope.

## App build

`scripts/build-app.sh`:

1. `cargo build --release -p diskinfo-ffi` builds `libdiskinfo_ffi.a` (static only, so no
   dylib has to ship inside the app).
2. `swift build` compiles `app/`. The `CDiskInfo` system-library module maps the C header
   and links `diskinfo_ffi`. The script passes the library path with `-Xlinker -L…`.
3. The binary, `Info.plist` and an icon drawn by `scripts/make-icon.swift` are assembled
   into `dist/DiskInfo.app`, which is signed ad hoc.
4. Optional packaging: `--zip` writes `dist/DiskInfo.zip` with `ditto`, keeping the bundle's
   signature and permissions; `--dmg` writes `dist/DiskInfo.dmg` with `hdiutil` (compressed,
   read-only, HFS+), holding the app and a link to `/Applications`. Each one gets a `.sha256`
   file. The release workflow builds both, with `--universal`.

No Xcode project is involved. Contributors only need Swift and Cargo.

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
   `nvme.rs`. The Error Information log (01h), when the drive gives it, is parsed by
   `error_log.rs`.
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
3. `SMARTReadData` (falls back to `GetLogPage(0x02)`) and `GetIdentifyData(ns = 0)`,
   then `GetLogPage(0x01)` for the error log. That last one is optional: Apple's internal SSDs
   refuse it (`0xE00002E9`), and the drive is then reported with `error_log: null`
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

### Buffers and concurrency

* The kernel fills the caller's buffer in directly, and apparently writes back whole memory
  pages. With small heap buffers, whatever else lived in the same page was corrupted when
  another thread wrote to it at that moment, and the process crashed at random. The buffers
  are therefore made of whole pages of their own (`macos/page_buffer.rs`). Do not replace
  them with a `Vec`, and do not rely on a lock instead: the app always has other threads.
* A drive accepts one SMART connection at a time. A second one gets `kIOReturnNoResources`
  (`0xE00002BE`), for example when the CLI runs while the app is reading. `open` retries for
  up to half a second, and reads inside one process take turns.

## Thunderbolt and USB4 enclosures

PCI Express is tunnelled through the cable, so macOS reports a drive in such an enclosure as
"PCI-Express, External" and nothing else. `macos/enclosure.rs` finds the enclosure:

1. It walks up from the drive to the nearest PCI bridge with a `Thunderbolt Entry ID`
   property: the registry ID of the enclosure's PCIe adapter port. The *nearest* one matters,
   because docks and the Mac's own ports have the property too, further up.
2. The parent of that port is the enclosure's router (`IOThunderboltSwitch` subclasses). A
   router at depth 0 is the Mac's own and is ignored.
3. The router's `Thunderbolt Version` byte tells the protocol. Its top three bits are the
   USB4 major version: zero means Thunderbolt 1 to 3, anything else USB4. Thunderbolt 4 and 5
   enclosures are USB4 devices, so they are reported as USB4.
4. `Device Vendor Name` and `Device Model Name` give the enclosure's name. Its unique ID is
   never read.

In the JSON, `interconnect` keeps the value macOS gives (`pci_express`) and `enclosure` is an
object with `link` (`thunderbolt` or `usb4`), `vendor` and `model`, or `null`. USB4 was checked
with a real enclosure. Thunderbolt 1 to 3 only has a unit test of the version byte.

## USB drives

S.M.A.R.T. over USB needs the host to send ATA or NVMe commands wrapped in SCSI commands, in a
format that depends on the enclosure's bridge chip. macOS has no general way for a program to
send SCSI commands to a disk. What follows was found on macOS 27.3 by reading the I/O Registry
and the system's own storage drivers.

**What macOS supports by itself.** Its SCSI disk driver (`IOSCSIPeripheralDeviceType00`) offers
the same S.M.A.R.T. interfaces as for internal drives when it recognizes the bridge:

| Bridge | How macOS recognizes it | Property on the drive | DiskInfo |
|---|---|---|---|
| ASMedia NVMe (ASM236x family) | Bytes 36-37 of the SCSI INQUIRY answer are `60 23` | `NVMe SMART Capable` | Should work: it is the property and the interface DiskInfo already uses. Not tested, for lack of such an enclosure. The error log may be missing |
| SATA with SCSI/ATA Translation (SAT), at least over UASP | SAT version descriptor in the INQUIRY answer, or the ATA information page (89h) | `SMART Capable` | Detected, but DiskInfo does not read ATA data |
| JMicron and Realtek NVMe | Not recognized | None | Not available. Checked with a JMicron JMS583 enclosure |

**The way around it, and why DiskInfo does not use it.** A program can take the USB device away
from macOS's driver (`IOUSBHost` device capture) and talk to the bridge itself, without a
kernel extension. [mac-smartctl](https://github.com/jamescarruthers/mac-smartctl) does so, and
smartmontools has a [proposal](https://github.com/smartmontools/smartmontools/pull/715) for it.
It needs administrator rights, the Removable Volumes permission, and **every volume of the
drive unmounted** during the read. That suits a command run by hand. It does not suit an app
that reads every drive every few minutes: it would interrupt Time Machine backups and open
files. DiskInfo only reads through interfaces that leave the drive in use, and it does not
install drivers.

## Safety

* The core only **reads**. It never sends commands that change drive state.
* All FFI is confined to `macos/`. Registry objects are wrapped in `IoObject`, which
  releases them on drop. CF objects use the `core-foundation` crate's reference counting.
* Buffers passed to IOKit are always the full size the interface expects (512 or 4096 bytes),
  or, for the error log, the size requested in the call (64 bytes per entry, 4096 at most).

## App-side history

`HistoryStore` (`app/Sources/DiskInfo/History.swift`) appends one sample per drive
(temperature and total bytes written) after every successful refresh, at most one per minute,
and drops samples older than 30 days. It is saved as JSON in
`~/Library/Application Support/DiskInfo/history.json`. Drives are keyed by the first 12 bytes
of a SHA-256 of model and serial number, so the file holds no serial numbers and a drive keeps
its history when its BSD name changes. `TemperatureHistoryView` and `WrittenHistoryView` draw
it with Swift Charts.

`LegacyMigration` (`Migration.swift`) runs once, when the app starts for the first time under
its current name. It copies the preferences of the old bundle identifier
(`io.github.drnagel.DiskInfoMac`, used up to 0.6.0) and the old
`~/Library/Application Support/DiskInfoMac/history.json`, without overwriting anything that
already exists, and records that it ran in the `migratedFromDiskInfoMac` preference.

Per-drive alarm temperatures (`DriveSettings.swift`) are stored in UserDefaults under the same
anonymous key. After each scan the app recomputes the temperature verdict of those drives; the
Rust core always uses the global alarm.
History lives only in the app; the Rust core and the CLI stay stateless.
