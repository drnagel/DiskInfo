# Contributing to DiskInfoMac

Thanks for helping! The most useful contributions right now are:

1. **Reports from real hardware.** Run `diskinfo --json` and attach the output to an issue,
   along with your Mac model, macOS version and how the drive is connected. Serial numbers
   are masked by default; please do not use `--show-serial` in public reports.
2. **Drives that show "Unknown"** but should not (for example a Thunderbolt enclosure).
3. Code for the items in [docs/ROADMAP.md](docs/ROADMAP.md).

## Development

```bash
cargo build
cargo test
cargo fmt --all
cargo clippy --all-targets -- -D warnings

# The app (Rust core + SwiftUI) -> dist/DiskInfoMac.app
scripts/build-app.sh
```

CI runs the same checks, and builds the app, on every pull request.

App code lives in `app/Sources/DiskInfoMac/`. The views only display what the core returns;
put new logic in `diskinfo-core` so the CLI gets it too.

## Guidelines

* Keep platform-independent logic (parsing, rules) out of `macos/` so it can be unit-tested.
* Every health rule needs a test in `health.rs` and an entry in `docs/HEALTH_RULES.md`.
* When porting logic from CrystalDiskInfo, mention the source file and function in a comment.
  Do not copy code from GPL projects such as smartmontools.
* The core must stay read-only: never send commands that modify a drive.
* Write code, comments and docs in English.

## Translations

The app's texts are in `app/Resources/<language>.lproj/Localizable.strings`. The keys are the
English texts used in the Swift code, and `scripts/build-app.sh` copies every `.lproj` folder
into the app. To add a language, copy `es.lproj`, translate the values (never the keys), add
the language to `AppLanguage` in `app/Sources/DiskInfoMac/Localization.swift`, and check the
result with `plutil -lint`. Texts that come from the Rust core (health reasons, attribute
names) are translated in the app by `CoreText`; the CLI stays in English.
