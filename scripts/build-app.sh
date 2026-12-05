#!/usr/bin/env bash
# Builds dist/DiskInfoMac.app:
#   1. the Rust core as a static library (crates/diskinfo-ffi),
#   2. the SwiftUI app (app/), linked against it,
#   3. the app bundle with Info.plist and a generated icon, ad-hoc signed.
#
# Usage: scripts/build-app.sh [--debug] [--universal] [--zip]
#   --debug      debug build (default: release)
#   --universal  Apple Silicon + Intel binary (needs: rustup target add x86_64-apple-darwin)
#   --zip        also write dist/DiskInfoMac.zip and dist/DiskInfoMac.zip.sha256
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONFIG="release"
UNIVERSAL=0
ZIP=0
for arg in "$@"; do
    case "$arg" in
        --debug) CONFIG="debug" ;;
        --universal) UNIVERSAL=1 ;;
        --zip) ZIP=1 ;;
        -h|--help) sed -n '2,11p' "$0"; exit 0 ;;
        *) echo "error: unknown option $arg" >&2; exit 64 ;;
    esac
done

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

# Match the app's minimum macOS (Info.plist LSMinimumSystemVersion).
export MACOSX_DEPLOYMENT_TARGET=13.0

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n1)"
ARCH_LABEL="$([[ $UNIVERSAL == 1 ]] && echo universal || uname -m)"
echo "==> DiskInfoMac $VERSION ($CONFIG, $ARCH_LABEL)"

CARGO_PROFILE=()
[[ "$CONFIG" == "release" ]] && CARGO_PROFILE=(--release)
SWIFT_ARCHS=()

echo "==> Building Rust core"
if [[ $UNIVERSAL == 1 ]]; then
    LIB_DIR="$ROOT/target/universal/$CONFIG"
    mkdir -p "$LIB_DIR"
    LIBS=()
    for triple in aarch64-apple-darwin x86_64-apple-darwin; do
        cargo build "${CARGO_PROFILE[@]}" -p diskinfo-ffi --target "$triple" --manifest-path "$ROOT/Cargo.toml"
        LIBS+=("$ROOT/target/$triple/$CONFIG/libdiskinfo_ffi.a")
    done
    lipo -create "${LIBS[@]}" -output "$LIB_DIR/libdiskinfo_ffi.a"
    SWIFT_ARCHS=(--arch arm64 --arch x86_64)
else
    cargo build "${CARGO_PROFILE[@]}" -p diskinfo-ffi --manifest-path "$ROOT/Cargo.toml"
    LIB_DIR="$ROOT/target/$CONFIG"
fi

echo "==> Building SwiftUI app"
SWIFT_ARGS=(--package-path "$ROOT/app" -c "$CONFIG" ${SWIFT_ARCHS[@]+"${SWIFT_ARCHS[@]}"})
swift build "${SWIFT_ARGS[@]}" -Xlinker "-L$LIB_DIR"
BIN_DIR="$(swift build "${SWIFT_ARGS[@]}" --show-bin-path)"

echo "==> Assembling bundle"
APP="$ROOT/dist/DiskInfoMac.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN_DIR/DiskInfoMac" "$APP/Contents/MacOS/DiskInfoMac"
sed "s/__VERSION__/$VERSION/g" "$ROOT/app/Resources/Info.plist" > "$APP/Contents/Info.plist"
# Translations (en is the source language; es.lproj holds the Spanish texts).
for lproj in "$ROOT"/app/Resources/*.lproj; do
    cp -R "$lproj" "$APP/Contents/Resources/"
done

ICONSET="$ROOT/target/AppIcon.iconset"
rm -rf "$ICONSET"
swift "$ROOT/scripts/make-icon.swift" "$ICONSET"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

echo "==> Signing (ad hoc)"
codesign --force --sign - --timestamp=none "$APP"
echo "    architectures: $(lipo -archs "$APP/Contents/MacOS/DiskInfoMac")"

if [[ $ZIP == 1 ]]; then
    echo "==> Compressing"
    ZIP_PATH="$ROOT/dist/DiskInfoMac.zip"
    rm -f "$ZIP_PATH" "$ZIP_PATH.sha256"
    # ditto keeps the bundle's symlinks, permissions and signature intact.
    ditto -c -k --keepParent "$APP" "$ZIP_PATH"
    (cd "$ROOT/dist" && shasum -a 256 DiskInfoMac.zip > DiskInfoMac.zip.sha256)
    echo "    $(cat "$ZIP_PATH.sha256")"
fi

echo "==> Done: $APP"
