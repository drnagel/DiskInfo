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

## Why USB drives show "Unknown"

S.M.A.R.T. over USB needs the host to send ATA or NVMe commands wrapped in SCSI
(SAT / vendor pass-through). macOS's USB mass-storage driver does not expose that to user
space. The only way is a third-party kernel extension (for example the old SAT SMART
Driver), and current macOS versions discourage those. DiskInfo does not install drivers.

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
