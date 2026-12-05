#!/usr/bin/env bash
# Builds dist/DiskInfoMac.app:
#   1. the Rust core as a static library (crates/diskinfo-ffi),
#   2. the SwiftUI app (app/), linked against it,
#   3. the app bundle with Info.plist and a generated icon, ad-hoc signed.
#
# Usage: scripts/build-app.sh [--debug]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG="release"
CARGO_FLAGS=(--release)
if [[ "${1:-}" == "--debug" ]]; then
    CONFIG="debug"
    CARGO_FLAGS=()
fi

# Use rustup's cargo if it is installed but not on PATH (e.g. Homebrew rustup).
if ! command -v cargo >/dev/null 2>&1; then
    if command -v brew >/dev/null 2>&1 && [[ -x "$(brew --prefix rustup 2>/dev/null)/bin/cargo" ]]; then
        export PATH="$(brew --prefix rustup)/bin:$PATH"
    elif [[ -x "$HOME/.cargo/bin/cargo" ]]; then
        export PATH="$HOME/.cargo/bin:$PATH"
    else
        echo "error: cargo not found. Install Rust from https://rustup.rs" >&2
        exit 1
    fi
fi

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n1)"
echo "==> DiskInfoMac $VERSION ($CONFIG)"

echo "==> Building Rust core"
cargo build "${CARGO_FLAGS[@]}" -p diskinfo-ffi --manifest-path "$ROOT/Cargo.toml"
LIB_DIR="$ROOT/target/$CONFIG"

echo "==> Building SwiftUI app"
swift build --package-path "$ROOT/app" -c "$CONFIG" -Xlinker "-L$LIB_DIR"
BIN_DIR="$(swift build --package-path "$ROOT/app" -c "$CONFIG" --show-bin-path)"

echo "==> Assembling bundle"
APP="$ROOT/dist/DiskInfoMac.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN_DIR/DiskInfoMac" "$APP/Contents/MacOS/DiskInfoMac"
sed "s/__VERSION__/$VERSION/g" "$ROOT/app/Resources/Info.plist" > "$APP/Contents/Info.plist"

ICONSET="$ROOT/target/AppIcon.iconset"
rm -rf "$ICONSET"
swift "$ROOT/scripts/make-icon.swift" "$ICONSET"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

echo "==> Signing (ad hoc)"
codesign --force --sign - --timestamp=none "$APP"

echo "==> Done: $APP"
