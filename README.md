# DiskInfo

**A free, open-source disk health monitor for macOS, inspired by CrystalDiskInfo.**

DiskInfo reads the S.M.A.R.T. / NVMe health data of the drives in your Mac and tells
you, at a glance, whether each one is **Good**, **Caution** or **Bad**, how hot it is, how
much life it has left and how much data has been written to it.

It aims to give macOS users what CrystalDiskInfo gives Windows users: all the important
information on one clear screen, for free.

> [!NOTE]
> DiskInfo is an independent project. It is **not affiliated with, endorsed by or
> derived from the binaries of CrystalDiskInfo** or Crystal Dew World. Its health rules are
> ported from CrystalDiskInfo's open-source code under the MIT License; see
> [Credits](#credits).

---

## Project status

| Phase | What | Status |
|---|---|---|
| 1 | Rust engine + `diskinfo` command-line tool (NVMe) | ✅ Working |
| 2 | More NVMe data (sensors, thermal limits, throttling) | ✅ Sensors and throttling done; error log planned |
| 3 | Native SwiftUI app with a CrystalDiskInfo-style layout | ✅ Released (see [Download](#download)) |
| 4 | Menu bar temperature, alerts, history | ✅ Menu bar, alerts, history graphs, per-drive alarm |
| 5 | Everyday use: open at login, Spanish, update notice | ✅ Done |

See [docs/ROADMAP.md](docs/ROADMAP.md) for details.

## What it can read

| Drive | Health data | Notes |
|---|---|---|
| Apple Silicon internal SSD | ✅ | Through Apple's NVMe SMART interface in IOKit |
| NVMe SSD in a Thunderbolt / USB4 enclosure | ✅ usually | Shown as "PCI Express (external)" |
| Internal NVMe SSD in Intel Macs | ✅ | Same interface as above |
| SATA drives (older Intel Macs) | ❌ not planned | Detected and listed, without health data |
| USB drives and USB-SATA/NVMe bridges | ❌ usually not | macOS does not pass S.M.A.R.T. commands through USB without a third-party kernel driver |
| Disk images, network volumes | ❌ | No physical drive behind them |

No administrator rights (`sudo`) are needed.

## The `diskinfo` command

### Example

```text
$ diskinfo disk0
DiskInfo 0.1.0 - disk health report

------------------------------------------------------------------------------
 (1) APPLE SSD AP1024Z : 1.00 TB  [disk0]
------------------------------------------------------------------------------
               Model : APPLE SSD AP1024Z
            Firmware : 1234.56.
       Serial Number : 0B************** (--show-serial to reveal)
           Interface : NVM Express
          Connection : Apple Fabric (internal)
            Standard : NVM Express
            Features : S.M.A.R.T., TRIM, VolatileWriteCache
               Media : SSD
    Total Host Reads : 48.2 TB
   Total Host Writes : 39.9 TB
      Power On Count : 1,284 count
      Power On Hours : 3,912 hours
       Health Status : Good (97 %)
         Temperature : 38 °C (Good)

  S.M.A.R.T.
  ID  Status   Attribute Name                            Raw Value
  01  Good     Critical Warning                          0x00
  02  Good     Composite Temperature                     311 K (38 °C)
  03  Good     Available Spare                           100 %
  04  Good     Available Spare Threshold                 99 %
  05  Good     Percentage Used                           3 %
  06  Good     Data Units Read                           94162000 (48.2 TB)
  07  Good     Data Units Written                        77871000 (39.9 TB)
  ...
```

*(Sample values; your output will differ.)*

```text
$ diskinfo --brief
DISK     HEALTH           TEMP    SIZE       INTERFACE      MODEL
disk0    Good (97 %)      38 °C   1.00 TB    Apple Fabric   APPLE SSD AP1024Z
disk6    Good (100 %)     45 °C   2.00 TB    PCI Express    EXAMPLE NVMe SSD 2TB
```

In a terminal the status words are colored green, yellow or red, like CrystalDiskInfo.

### Options

| Option | Meaning |
|---|---|
| `diskinfo` | Full report for every physical drive |
| `diskinfo disk0` (or `diskinfo 0`) | Report for one drive |
| `--brief`, `-b` | One summary line per drive |
| `--json` | Machine-readable JSON (same data as the text report) |
| `--show-serial` | Show full serial numbers (masked by default) |
| `--all` | Also list disk images and devices without media |
| `--alarm-temp <°C>` | Temperature considered "Bad" (default 60, CrystalDiskInfo's SSD default) |
| `--life-caution <%>` | Remaining life at or below which health is "Caution" (default 10) |
| `--no-color` | Plain output (the `NO_COLOR` environment variable is honored too) |

Exit codes: `0` success, `1` the requested drive was not found, `2` drives could not be enumerated.

### Privacy

* DiskInfo never connects to the network and collects no telemetry.
* Serial numbers are **masked by default** (`0B**************`) in both text and JSON, so you
  can paste a report into a bug report or forum safely. Use `--show-serial` only for yourself.

## How the health status is decided

DiskInfo uses CrystalDiskInfo's rules for NVMe drives, in this order:

1. Virtual controllers (Parallels, VMware, QEMU) → **Unknown**
2. Any *Critical Warning* bit set → **Bad**
3. *Available Spare* below its threshold → **Bad**
4. *Available Spare* equal to its threshold (and the threshold is not 100 %) → **Caution**
5. Remaining life (`100 − Percentage Used`) at or below 10 % → **Caution**
6. Otherwise → **Good**

As on Windows, a worn but working drive stays **Good**: 80 % or 30 % remaining life is Good,
and only 10 % or less is Caution. One deliberate exception: Apple SSDs use a 99 % spare
threshold, which would trip rules 3 and 4 on almost new drives, so for them DiskInfo skips
those two rules and trusts the drive's own critical-warning bit instead.

Temperature is rated separately: **Bad** at or above 60 °C (configurable), otherwise **Good**.
The full rules, with the reasoning and source references, are in
[docs/HEALTH_RULES.md](docs/HEALTH_RULES.md).

## The app

The DiskInfo app shows the same data in a single window laid out like CrystalDiskInfo:

| Light mode — S.M.A.R.T. table | Dark mode — temperature history |
|---|---|
| ![DiskInfo in light mode showing the S.M.A.R.T. table](docs/screenshots/light-smart.jpg) | ![DiskInfo in dark mode showing a drive's temperature history](docs/screenshots/dark-temperature.jpg) |

<sub>The temperature curve in the screenshot is demo data.</sub>

* **Drive tabs** along the top, one per drive, each with its status color, status word,
  temperature and device name, so all drives can be checked at a glance.
* Large **Health Status** and **Temperature** tiles in green, yellow, red or gray.
* An **information grid**: firmware, serial number (masked unless you turn it on), interface,
  connection, standard, features, total reads and writes, power-on count and hours.
* The **S.M.A.R.T. table** with a status dot per attribute.
* A plain-language explanation whenever a drive is not "Good".
* Automatic refresh (every 10 minutes by default, like CrystalDiskInfo), **⌘R** to refresh
  now, **⌘[** / **⌘]** to switch drives, and a Settings window for thresholds.
* **Copy Report** (**⇧⌘C** or the toolbar button) puts a text report of every drive on the
  clipboard, the same text the `diskinfo` command prints, with serials masked unless you turned
  them on.
* A **menu bar item** with a dot in the worst status color and the highest temperature. Its menu
  lists every drive. While it is on, DiskInfo keeps checking your drives after you close the
  window, like CrystalDiskInfo in the Windows tray.
* **Notifications** when a drive gets worse: its health drops (Good → Caution → Bad) or it reaches
  the alarm temperature. Both can be turned off in Settings.
* A **temperature history graph** per drive (24 hours, 7 days or 30 days) with minimum,
  average and maximum, and the alarm temperature as a dashed line. A reading is stored on every
  refresh in `~/Library/Application Support/DiskInfo/history.json`, kept for 30 days. Drives
  are identified there by a hash, never by serial number, and the history can be cleared in
  Settings.
* A **data written graph**: how much was written to the drive per hour (24 hours) or per day
  (7 and 30 days), from the drive's own total-writes counter.
* A **per-drive alarm temperature** (Settings > Alarm temperature per drive), for example a
  lower one for an external enclosure. The drive's temperature tile then shows its alarm.
  Copy Report and the `diskinfo` command use the global alarm temperature.
* A **Thermal** view with every temperature the drive reports: all of its sensors, the
  manufacturer's own warning and critical limits, time spent above them, and how often and
  how long the drive throttled itself to cool down.
* **English and Spanish.** By default the app follows the macOS language; Settings > Display >
  Language can force one (applies after a restart). Copy Report and the `diskinfo` command stay
  in English.
* **Open at login** (off by default, Settings > Monitoring): DiskInfo then starts quietly
  in the menu bar, with no window and no Dock icon.
* **New version notice.** A few seconds after launch, at most once a day, the app asks GitHub
  for the latest release number and shows a link if there is a newer one. It downloads and
  installs nothing, never delays the window, and can be turned off in Settings.
* **Light and dark mode.** By default the app follows macOS (System Settings > Appearance), just
  as CrystalDiskInfo follows Windows; Settings > Display can force Light or Dark. Light mode uses
  a soft gray window with white, outlined fields, close to CrystalDiskInfo's default look.

### Download

Get **DiskInfo.dmg** from the [latest release](https://github.com/drnagel/DiskInfo/releases/latest)
(universal: Apple Silicon and Intel, macOS 13 or later), open it and drag **DiskInfo** onto
**Applications**. The same app is also published as **DiskInfo.zip**: unzip it and move
**DiskInfo.app** to your Applications folder.

The app is signed ad hoc but **not notarized yet**, so macOS will block the first launch.
Right-click the app and choose **Open**, or run:

```bash
xattr -dr com.apple.quarantine /Applications/DiskInfo.app
```

#### Coming from DiskInfoMac

Up to version 0.6.0 the app was called **DiskInfoMac** (bundle identifier
`io.github.drnagel.DiskInfoMac`). From 0.7.0 it is **DiskInfo**
(`io.github.drnagel.DiskInfo`), and the repository moved from `drnagel/DiskInfoMac` to
`drnagel/DiskInfo` (GitHub redirects the old links).

- On its first launch, DiskInfo copies the old app's settings and history, so nothing has to
  be set up again.
- **Open at login** has to be turned on again in Settings, because macOS ties it to the old app.
- After checking that DiskInfo works, you can delete `DiskInfoMac.app` from Applications.

For scripts and installers, the newest build is always at
`https://github.com/drnagel/DiskInfo/releases/latest/download/DiskInfo.zip`, with its
checksum in `DiskInfo.zip.sha256` (the zip has `DiskInfo.app` at its root). `DiskInfo.dmg` and
`DiskInfo.dmg.sha256` sit next to them.

Releases are built by GitHub Actions (`.github/workflows/release.yml`) when a version tag
such as `v0.2.0` is pushed.

## Building from source

Requirements: macOS 13 or later, a Rust toolchain (1.80+) from <https://rustup.rs>, and
the Xcode command-line tools (for Swift and the app).

```bash
git clone https://github.com/drnagel/DiskInfo.git
cd DiskInfo

# The app -> dist/DiskInfo.app
scripts/build-app.sh
open dist/DiskInfo.app

# Optional: also the release packages -> dist/DiskInfo.zip and dist/DiskInfo.dmg
scripts/build-app.sh --zip --dmg

# The command-line tool -> target/release/diskinfo
cargo build --release
./target/release/diskinfo
```

The app is signed ad hoc, which is enough to run it on the Mac that built it. To keep it,
drag `dist/DiskInfo.app` to `/Applications`.

To install the command into `~/.cargo/bin`:

```bash
cargo install --path crates/diskinfo-cli
```

Run the tests (they do not need any particular hardware):

```bash
cargo test
```

## Project layout

```text
crates/
  diskinfo-core/   Library: IOKit access, NVMe parsing, health rules (no UI)
  diskinfo-cli/    The `diskinfo` command
  diskinfo-ffi/    C interface (static library + header) used by the app
app/               SwiftUI app (Swift package)
scripts/
  build-app.sh     Builds and bundles dist/DiskInfo.app
  make-icon.swift  Draws the app icon from code
docs/
  ARCHITECTURE.md  How the pieces fit and how IOKit is used
  HEALTH_RULES.md  Exact health rules and where they come from
  ROADMAP.md       Planned phases
```

The CLI and the app call the same Rust core, so they always show the same verdict.

## Contributing

Bug reports with the output of `diskinfo --json` (serials stay masked) are very welcome,
especially from drives and enclosures not listed above. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

* **CrystalDiskInfo** by hiyohiyo (Crystal Dew World), MIT License — the health rules,
  default thresholds and NVMe attribute naming are ported from its source code.
  See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
* **smartmontools** — its documentation of how macOS exposes NVMe health data was a valuable
  reference. No smartmontools code is included.

## License

[MIT](LICENSE)
