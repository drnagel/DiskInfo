# CLAUDE.md

Notes for Claude Code sessions working on this repository: where the project stands, the
decisions already made, and what comes next. Read this first, then `docs/ARCHITECTURE.md`.

## What this is

DiskInfo is a free, open-source disk health app for macOS, inspired by CrystalDiskInfo
(not affiliated with it). It reads NVMe S.M.A.R.T. / health data, temperatures and thermal
counters, and shows them in a CrystalDiskInfo-style window, a menu bar item and a CLI.

- Repository: https://github.com/drnagel/DiskInfo (renamed from `DiskInfoMac`; GitHub
  redirects the old URLs, including the API URL the v0.6.0 update checker uses).
- Rust core (`crates/diskinfo-core`), CLI (`crates/diskinfo-cli`, binary `diskinfo`),
  C ABI returning JSON (`crates/diskinfo-ffi`), SwiftUI app (`app/`, Swift package
  `DiskInfo`).
- Bundle identifier: `io.github.drnagel.DiskInfo` (was `io.github.drnagel.DiskInfoMac`).
- macOS 13 or later, universal binary (Apple Silicon + Intel).

## Current state (version 0.8.0)

- Latest release: **v0.8.0**, with `DiskInfo.dmg`, `DiskInfo.zip` and a `.sha256` for each,
  built by `.github/workflows/release.yml` on every `v*` tag.
- Phases 1, 3, 4 and 5 of `docs/ROADMAP.md` are done; phase 2 only lacks a test on real
  hardware (an ASMedia USB enclosure).
- On `main`, not released yet:
  - Drives in Thunderbolt / USB4 enclosures show the link and the enclosure's name
    (`macos/enclosure.rs`, `Disk::enclosure`).
  - Fix for random crashes: the kernel corrupted memory next to the small buffers used for
    NVMe reads when another thread was active. Buffers now own whole pages
    (`macos/page_buffer.rs`). Every release up to 0.8.0 has the bug.
  - A drive that another program is reading is retried instead of shown as "Unknown".
- New in 0.8.0: the NVMe error log (`crates/diskinfo-core/src/error_log.rs`, app view
  `ErrorLogView.swift`). Apple's internal SSDs refuse log page 01h; other NVMe drives answer.
- The README was redesigned: icon, badges and screenshots at the top
  (`docs/images/icon.png`, `docs/screenshots/*.png`).
- `docs/images/social-preview.png` (1280 × 640) is drawn by
  `scripts/make-social-preview.swift`. GitHub has no API for the social preview: it must be
  uploaded by hand in the repository's Settings → General → Social preview. The current
  image is uploaded; repeat it if the image changes.
- The app is also installed through the catalog of the separate MacOSUtil project
  (https://github.com/drnagel/MacOSUtil, `Catalog/apps.json`): its entry uses
  `github: drnagel/DiskInfo`, `appName: DiskInfo.app`,
  `bundleId: io.github.drnagel.DiskInfo`. MacOSUtil downloads the **first `.zip` asset** of
  the latest release and checks that `DiskInfo.app` is at the zip's root, so the zip must
  stay in every release, next to the DMG.

## Decisions already made

- **Name:** the app, binary, package and folders are called `DiskInfo` (no "Mac" suffix).
- **Migration from DiskInfoMac:** `app/Sources/DiskInfo/Migration.swift` (`LegacyMigration`)
  runs once at launch. It copies the old preferences domain (skipping `NS*` keys and never
  overwriting existing values) and the old `Application Support/DiskInfoMac/history.json`,
  then sets the `migratedFromDiskInfoMac` preference. "Open at login" cannot be migrated:
  macOS ties it to the old app, so users turn it on again.
- **Packaging:** `scripts/build-app.sh` with `--universal --zip --dmg`. The DMG is
  compressed (UDZO) and holds the app and a link to `/Applications`. Builds are ad-hoc
  signed; there is no Developer ID signing or notarization yet.
- **Privacy:** serial numbers are masked by default. No telemetry; the only network call is
  the optional daily update check against the GitHub releases API.
- **Error log is informational:** it never changes the health status, as in CrystalDiskInfo.
- **Not planned:** ATA/SATA S.M.A.R.T. It was written off because only old Intel Macs with
  internal SATA drives seemed to benefit. macOS also offers it for SATA drives in many USB
  enclosures, so the owner may want to reconsider; there is no such drive to test with yet.
- **USB drives:** DiskInfo only uses what macOS offers for a drive that stays in use. Taking
  the USB device away from macOS works without a kernel extension, but it unmounts the drive
  and needs administrator rights, so it was rejected (`docs/ARCHITECTURE.md`, "USB drives").
- **Demo data for screenshots:** the written-data graph uses `data_units_written × 512000`
  bytes (the JSON has no `bytes_written` key).

## Working rules for this repository

- Everything in the repository is written in English, with detailed explanations.
- Nothing private in the repository: no personal names, emails, local paths or real
  serial numbers.
- Commits go on `main`. Ask the owner before pushing commits or publishing a release.
- The owner prefers replies in Spanish.
- Toolchain: Rust via rustup from Homebrew
  (`export PATH="$(brew --prefix rustup)/bin:$PATH"`), Swift from Xcode.

## Common commands

```bash
cargo test --workspace                       # Rust tests
cargo run -p diskinfo-cli -- --help          # the CLI
scripts/build-app.sh                         # dist/DiskInfo.app for this Mac
scripts/build-app.sh --universal --zip --dmg # what the release workflow builds
swift scripts/make-social-preview.swift docs/images/icon.png \
  docs/screenshots/light-smart.png docs/images/social-preview.png
```

Release: bump `version` in `Cargo.toml` (the build script copies it into the app's
`Info.plist`, which holds a `__VERSION__` placeholder), commit, tag `vX.Y.Z`, push the tag;
then check the workflow run and the assets.

## Next steps

1. Release what is on `main` (it fixes crashes).
2. Confirm an NVMe drive in an ASMedia USB enclosure on real hardware.
3. Developer ID signing and notarization, so the DMG opens without the Gatekeeper warning;
   then a Homebrew cask.
4. Keep the MacOSUtil catalog entry in step with any future rename or asset change.
