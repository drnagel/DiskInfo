# Roadmap

## Phase 1 — engine and CLI ✅

- [x] Enumerate physical drives through IOKit
- [x] Read the NVMe health log and Identify data (no root needed)
- [x] Port CrystalDiskInfo's NVMe health and temperature rules
- [x] `diskinfo` CLI with full, brief and JSON output; serials masked by default
- [x] Unit tests for parsing and rules, CI on macOS

## Phase 2 — more drives

- [ ] ATA/SATA S.M.A.R.T. via `IOATASMARTInterface` (attributes, thresholds, vendor tables
      from CrystalDiskInfo)
- [ ] Per-temperature-sensor display and NVMe error log (log page 01h)
- [ ] Detect Thunderbolt vs. USB4 enclosures more precisely
- [ ] Investigate USB bridges that expose pass-through without a kernel extension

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
- [x] GitHub release workflow (`DiskInfoMac.zip` + SHA-256 on every `v*` tag)
- [ ] Developer ID signing and notarization, Homebrew cask
- [x] "Copy Report" (text, like CrystalDiskInfo's Edit > Copy), shared with the CLI

## Phase 4 — monitoring 🚧

- [x] Menu bar item with temperature and health color; keeps monitoring with the window closed
- [x] Notifications when health drops or the temperature reaches the alarm
- [x] Temperature history graph (24 h / 7 d / 30 d, stored locally for 30 days)
- [ ] Written-data history graph (the counter is already recorded with each sample)
- [ ] Per-drive thresholds

## Open questions

- **Apple SSD spare threshold.** Apple drives use a 99 % spare threshold, so CrystalDiskInfo's
  "spare equals threshold → Caution" rule fires very early on them (see
  [HEALTH_RULES.md](HEALTH_RULES.md#notes-for-apple-ssds)). We may add an option, or an
  Apple-specific rule, once there is more data from real machines.
