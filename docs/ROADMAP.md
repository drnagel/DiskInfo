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

## Phase 3 — macOS app (SwiftUI)

- [ ] UniFFI bindings for `diskinfo-core`
- [ ] CrystalDiskInfo-style main window: drive tabs with status and temperature, large
      health and temperature tiles, the drive information grid and the S.M.A.R.T. table
- [ ] Light and dark mode, native controls
- [ ] Signed and notarized `.app` / `.dmg` releases, Homebrew cask

## Phase 4 — monitoring

- [ ] Menu bar item with temperature and health color
- [ ] Notifications when health or temperature changes
- [ ] Temperature and written-data history graphs
- [ ] Per-drive thresholds

## Open questions

- **Apple SSD spare threshold.** Apple drives use a 99 % spare threshold, so CrystalDiskInfo's
  "spare equals threshold → Caution" rule fires very early on them (see
  [HEALTH_RULES.md](HEALTH_RULES.md#notes-for-apple-ssds)). We may add an option, or an
  Apple-specific rule, once there is more data from real machines.
