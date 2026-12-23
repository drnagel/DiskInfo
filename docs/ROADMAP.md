# Roadmap

## Phase 1 — engine and CLI ✅

- [x] Enumerate physical drives through IOKit
- [x] Read the NVMe health log and Identify data (no root needed)
- [x] Port CrystalDiskInfo's NVMe health and temperature rules
- [x] `diskinfo` CLI with full, brief and JSON output; serials masked by default
- [x] Unit tests for parsing and rules, CI on macOS

## Phase 2 — more NVMe data

- [x] All temperature sensors, the drive's warning/critical limits (WCTEMP/CCTEMP), time above
      them and thermal throttling counters (app "Thermal" view and CLI report)
- [x] NVMe error log (log page 01h), in the app's "Errors" view, the CLI report and the JSON
- [x] Tell Thunderbolt and USB4 enclosures apart, and show the enclosure's name
- [x] Investigate USB bridges that can be read without a kernel extension: macOS supports some
      by itself, the rest would need the drive unmounted (see "USB drives" in ARCHITECTURE.md)
- [ ] Confirm the health data of an NVMe drive in an ASMedia USB enclosure on real hardware
- Not planned: ATA/SATA S.M.A.R.T. (written off when only older Intel Macs with internal SATA
  drives seemed to benefit. macOS also offers it for SATA drives in many USB enclosures, so
  this could be reconsidered; it needs such a drive to test with)

## Phase 3 — macOS app (SwiftUI) ✅

- [x] Rust ↔ Swift bridge (`diskinfo-ffi`: C ABI returning JSON)
- [x] CrystalDiskInfo-style main window: drive tabs with status and temperature, large
      health and temperature tiles, the drive information grid and the S.M.A.R.T. table
- [x] Light and dark mode (follows macOS, or forced in Settings), native controls, keyboard shortcuts
- [x] Settings: alarm temperature, life threshold, auto refresh, serial numbers
- [x] App bundle built by `scripts/build-app.sh`, icon drawn from code (drive platter, read arm
      and health ring)
- [x] Screenshots in the README
- [x] Universal binary (Apple Silicon + Intel)
- [x] GitHub release workflow (`DiskInfo.zip` + SHA-256 on every `v*` tag)
- [ ] Developer ID signing and notarization, Homebrew cask
- [x] "Copy Report" (text, like CrystalDiskInfo's Edit > Copy), shared with the CLI

## Phase 4 — monitoring ✅

- [x] Menu bar item with temperature and health color; keeps monitoring with the window closed
- [x] Notifications when health drops or the temperature reaches the alarm
- [x] Temperature history graph (24 h / 7 d / 30 d, stored locally for 30 days)
- [x] Data written graph (per hour or per day, from the total-writes counter)
- [x] Per-drive alarm temperature
- [x] Apple SSD exception to the spare-threshold rule (see HEALTH_RULES.md)

## Phase 5 — everyday use ✅

- [x] Optional open at login, starting in the menu bar only
- [x] English and Spanish, with a language override in Settings
- [x] Background check for new versions (once a day, can be turned off)
