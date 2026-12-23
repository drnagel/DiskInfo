<div align="center">

<img src="docs/images/icon.png" width="128" height="128" alt="DiskInfo icon">

# DiskInfo

**Disk health for your Mac, at a glance.**<br>
A free, open-source S.M.A.R.T. / NVMe monitor for macOS, inspired by CrystalDiskInfo.

[![Latest release](https://img.shields.io/github/v/release/drnagel/DiskInfo?label=release&color=2ea043)](https://github.com/drnagel/DiskInfo/releases/latest)
[![CI](https://github.com/drnagel/DiskInfo/actions/workflows/ci.yml/badge.svg)](https://github.com/drnagel/DiskInfo/actions/workflows/ci.yml)
![macOS 13+](https://img.shields.io/badge/macOS-13%2B-0a84ff?logo=apple&logoColor=white)
![Apple Silicon and Intel](https://img.shields.io/badge/Apple%20Silicon%20%2B%20Intel-universal-555)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

**[⬇︎ Download DiskInfo.dmg](https://github.com/drnagel/DiskInfo/releases/latest/download/DiskInfo.dmg)**
&nbsp;·&nbsp; [All releases](https://github.com/drnagel/DiskInfo/releases)
&nbsp;·&nbsp; [Features](#features)
&nbsp;·&nbsp; [Install](#install)
&nbsp;·&nbsp; [Command line](#the-diskinfo-command)

<br>

<img src="docs/screenshots/light-smart.png" width="640" alt="DiskInfo showing an Apple SSD in Good health, with its S.M.A.R.T. attributes">

</div>

<br>

DiskInfo reads the health data of the drives in your Mac and tells you whether each one is
**Good**, **Caution** or **Bad**, how hot it is, how much life it has left and how much data
has been written to it. It gives macOS users what CrystalDiskInfo gives Windows users: all the
important information on one clear screen, for free.

<table>
  <tr>
    <td width="33%" align="center"><img src="docs/screenshots/dark-temperature.png" alt="Temperature history graph in dark mode"></td>
    <td width="33%" align="center"><img src="docs/screenshots/dark-written.png" alt="Data written per hour in dark mode"></td>
    <td width="33%" align="center"><img src="docs/screenshots/light-thermal.png" alt="Thermal view with sensors, limits and throttling"></td>
  </tr>
  <tr>
    <td align="center"><b>Temperature history</b><br><sub>24 hours, 7 or 30 days, with the alarm line</sub></td>
    <td align="center"><b>Data written</b><br><sub>Per hour or per day, from the drive's own counter</sub></td>
    <td align="center"><b>Thermal</b><br><sub>Every sensor, limits and throttling</sub></td>
  </tr>
</table>

<sub>The graphs in these screenshots use demo data. Serial numbers are masked by default.</sub>

> [!NOTE]
> DiskInfo is an independent project, **not affiliated with or endorsed by CrystalDiskInfo**
> or Crystal Dew World. Its health rules are ported from CrystalDiskInfo's open-source code
> under the MIT License; see [Credits](#credits).

## Features

### 🩺 Health at a glance
- **Drive tabs** along the top, one per drive, with its status color, temperature and name.
- Large **Health Status** and **Temperature** tiles in green, yellow, red or gray.
- An **information grid**: firmware, serial number (masked), interface, connection, standard,
  features, total reads and writes, power-on count and hours.
- The **S.M.A.R.T. table** with a status dot per attribute, and a plain-language explanation
  whenever a drive is not Good.

### 📈 History and details
- **Temperature history** with minimum, average and maximum, and the alarm temperature as a
  dashed line.
- **Data written** per hour or per day, from the drive's total-writes counter.
- **Thermal** view: all sensors, the manufacturer's warning and critical limits, time spent
  above them, and how often the drive throttled itself to cool down.
- **Errors** view: the last errors the drive logged, newest first, telling harmless refused
  commands apart from real read and write failures. Apple's internal SSDs do not share this log.
- History stays on your Mac for 30 days (`~/Library/Application Support/DiskInfo/history.json`).
  Drives are identified there by a hash, never by serial number.

### 🔔 Always watching
- A **menu bar item** with a dot in the worst status color and the highest temperature. While
  it is on, DiskInfo keeps checking after you close the window, like CrystalDiskInfo in the
  Windows tray.
- **Notifications** when a drive gets worse (Good → Caution → Bad) or reaches its alarm
  temperature.
- **Per-drive alarm temperature**, for example a lower one for an external enclosure.
- **Open at login** (off by default): DiskInfo starts quietly in the menu bar, with no window
  and no Dock icon.

### 🖥️ Feels at home on macOS
- **Light and dark mode**, following macOS or forced in Settings. Light mode uses a soft gray
  window with outlined fields, close to CrystalDiskInfo's classic look.
- **English and Spanish**, following the macOS language or chosen in Settings.
- **Copy Report** (⇧⌘C) puts a text report of every drive on the clipboard, serials masked.
- Keyboard shortcuts: **⌘R** refresh, **⌘[** / **⌘]** switch drives, **⌘,** Settings.
- A **new version notice**, at most once a day, a few seconds after launch. It downloads
  nothing, never delays the window, and can be turned off.

### 🔒 Private by design
- No telemetry, no account, no administrator password. The only network request is the
  optional daily version check to GitHub.
- Serial numbers are **masked by default** everywhere, so reports are safe to paste in a forum
  or a bug report.

## Install

1. Download **[DiskInfo.dmg](https://github.com/drnagel/DiskInfo/releases/latest/download/DiskInfo.dmg)**
   (universal: Apple Silicon and Intel, macOS 13 or later).
2. Open it and drag **DiskInfo** onto **Applications**.
3. The app is signed ad hoc but **not notarized**, so the first time, right-click it in
   Applications and choose **Open**. Or run:

   ```bash
   xattr -dr com.apple.quarantine /Applications/DiskInfo.app
   ```

Every release also has **DiskInfo.zip** with the same app. For scripts and installers, the
newest build is always at
`https://github.com/drnagel/DiskInfo/releases/latest/download/DiskInfo.zip` (the zip has
`DiskInfo.app` at its root), with its checksum in `DiskInfo.zip.sha256`. `DiskInfo.dmg` and
`DiskInfo.dmg.sha256` sit next to them. Releases are built by GitHub Actions
(`.github/workflows/release.yml`) when a version tag is pushed.

<details>
<summary><b>Coming from DiskInfoMac?</b></summary>

<br>

Up to version 0.6.0 the app was called **DiskInfoMac** (bundle identifier
`io.github.drnagel.DiskInfoMac`). From 0.7.0 it is **DiskInfo**
(`io.github.drnagel.DiskInfo`), and the repository moved from `drnagel/DiskInfoMac` to
`drnagel/DiskInfo` (GitHub redirects the old links).

- On its first launch, DiskInfo copies the old app's settings and history, so nothing has to
  be set up again.
- **Open at login** has to be turned on again in Settings, because macOS ties it to the old app.
- After checking that DiskInfo works, you can delete `DiskInfoMac.app` from Applications.

</details>

## What it can read

| Drive | Health data | Notes |
|---|:---:|---|
| Apple Silicon internal SSD | ✅ | Through Apple's NVMe SMART interface in IOKit |
| Internal NVMe SSD in Intel Macs | ✅ | Same interface |
| NVMe SSD in a Thunderbolt / USB4 enclosure | ✅ usually | Shown as "Thunderbolt" or "USB4", with the enclosure's name. Thunderbolt 4 and 5 enclosures are USB4 devices and show as "USB4" |
| SATA drives (older Intel Macs) | ❌ | Listed, without health data (not planned) |
| USB drives and USB-SATA/NVMe bridges | ❌ usually | It depends on the enclosure's bridge chip. macOS itself supports some ASMedia NVMe bridges, which should work but have not been tested; JMicron and Realtek ones are not supported ([details](docs/ARCHITECTURE.md#usb-drives)) |
| Disk images, network volumes | ❌ | No physical drive behind them |

## How the health status is decided

DiskInfo uses CrystalDiskInfo's rules for NVMe drives, in this order:

| # | Condition | Result |
|:---:|---|---|
| 1 | Virtual controller (Parallels, VMware, QEMU) | ⚪ Unknown |
| 2 | Any *Critical Warning* bit set | 🔴 Bad |
| 3 | *Available Spare* below its threshold | 🔴 Bad |
| 4 | *Available Spare* equal to its threshold (threshold not 100 %) | 🟡 Caution |
| 5 | Remaining life (`100 − Percentage Used`) at or below 10 % | 🟡 Caution |
| 6 | Otherwise | 🟢 Good |

As on Windows, a worn but working drive stays **Good**: 80 % or 30 % remaining life is Good,
and only 10 % or less is Caution. One deliberate exception: Apple SSDs use a 99 % spare
threshold, which would trip rules 3 and 4 on almost new drives, so for them DiskInfo skips
those two rules and trusts the drive's own critical-warning bit instead.

Temperature is rated separately: **Bad** at or above 60 °C (configurable), otherwise **Good**.
The full rules, with the reasoning and source references, are in
[docs/HEALTH_RULES.md](docs/HEALTH_RULES.md).

## The `diskinfo` command

The same engine is available as a command-line tool, with the same verdicts as the app.

```text
$ diskinfo --brief
DISK     HEALTH           TEMP    SIZE       INTERFACE      MODEL
disk0    Good (97 %)      38 °C   1.00 TB    Apple Fabric   APPLE SSD AP1024Z
disk6    Good (100 %)     45 °C   2.00 TB    PCI Express    EXAMPLE NVMe SSD 2TB
```

In a terminal the status words are colored green, yellow or red, like CrystalDiskInfo.

<details>
<summary><b>Full report example</b></summary>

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

</details>

<details>
<summary><b>Options and exit codes</b></summary>

<br>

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

Exit codes: `0` success, `1` the requested drive was not found, `2` drives could not be
enumerated. No administrator rights (`sudo`) are needed.

</details>

To install the command into `~/.cargo/bin` from a clone of this repository:

```bash
cargo install --path crates/diskinfo-cli
```

## Building from source

Requirements: macOS 13 or later, a Rust toolchain (1.80+) from <https://rustup.rs>, and the
Xcode command-line tools (for Swift).

```bash
git clone https://github.com/drnagel/DiskInfo.git
cd DiskInfo

scripts/build-app.sh               # the app -> dist/DiskInfo.app
open dist/DiskInfo.app

scripts/build-app.sh --zip --dmg   # also the release packages -> dist/DiskInfo.zip, .dmg

cargo build --release              # the command -> target/release/diskinfo
cargo test                         # tests need no particular hardware
```

The app is signed ad hoc, which is enough to run it on the Mac that built it. To keep it,
drag `dist/DiskInfo.app` to `/Applications`.

<details>
<summary><b>Project layout</b></summary>

```text
crates/
  diskinfo-core/   Library: IOKit access, NVMe parsing, health rules (no UI)
  diskinfo-cli/    The `diskinfo` command
  diskinfo-ffi/    C interface (static library + header) used by the app
app/               SwiftUI app (Swift package)
scripts/
  build-app.sh     Builds and bundles dist/DiskInfo.app (and optionally the zip and dmg)
  make-icon.swift  Draws the app icon from code
  make-social-preview.swift  Draws docs/images/social-preview.png (link preview image)
docs/
  ARCHITECTURE.md  How the pieces fit and how IOKit is used
  HEALTH_RULES.md  Exact health rules and where they come from
  ROADMAP.md       Planned phases
```

The command and the app call the same Rust core, so they always show the same verdict.

</details>

## Roadmap

| Phase | What | Status |
|:---:|---|---|
| 1 | Rust engine + `diskinfo` command-line tool (NVMe) | ✅ Done |
| 2 | More NVMe data (sensors, thermal limits, throttling, error log) | ✅ Done |
| 3 | Native SwiftUI app with a CrystalDiskInfo-style layout | ✅ Done |
| 4 | Menu bar temperature, alerts, history | ✅ Done |
| 5 | Everyday use: open at login, Spanish, update notice | ✅ Done |

Details in [docs/ROADMAP.md](docs/ROADMAP.md).

## Contributing

Bug reports with the output of `diskinfo --json` (serials stay masked) are very welcome,
especially from drives and enclosures not listed above. Translations too. See
[CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

- **[CrystalDiskInfo](https://github.com/hiyohiyo/CrystalDiskInfo)** by hiyohiyo (Crystal Dew
  World), MIT License: the health rules, default thresholds and NVMe attribute naming are
  ported from its source code. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **smartmontools**: its documentation of how macOS exposes NVMe health data was a valuable
  reference. No smartmontools code is included.

## License

[MIT](LICENSE) · DiskInfo contributors
