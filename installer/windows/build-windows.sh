#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-2.1.6}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DIST="$ROOT/dist"
WIN_OUT="$ROOT/target/x86_64-pc-windows-gnu/release"
PORTABLE_DIR="$DIST/AxePower-v${VERSION}-windows-x86_64"

echo "Building Windows x86_64 packages for AxePower v${VERSION}..."
mkdir -p "$DIST"
rm -rf "$PORTABLE_DIR"

if [[ ! -f "$WIN_OUT/axepower.exe" || ! -f "$WIN_OUT/axepower-update-signing.exe" ]]; then
  echo "ERROR: Windows release binaries missing in $WIN_OUT."
  exit 1
fi

# Canonical display name AxePower.exe alongside axepower.exe
cp "$WIN_OUT/axepower.exe" "$WIN_OUT/AxePower.exe"

# 1. Portable ZIP
mkdir -p "$PORTABLE_DIR/skins" "$PORTABLE_DIR/Profiles"
cp "$WIN_OUT/AxePower.exe" "$PORTABLE_DIR/AxePower.exe"
cp "$WIN_OUT/axepower-update-signing.exe" "$PORTABLE_DIR/axepower-update-signing.exe"
cp "$ROOT/LICENSE" "$PORTABLE_DIR/LICENSE"
cp -r "$ROOT/skins/"* "$PORTABLE_DIR/skins/"
cp -r "$ROOT/Profiles/"* "$PORTABLE_DIR/Profiles/"

(cd "$DIST" && zip -r -q "AxePower-v${VERSION}-windows-x86_64.zip" "AxePower-v${VERSION}-windows-x86_64")
rm -rf "$PORTABLE_DIR"

# 2. Native Windows Setup Installer via NSIS
makensis -DAPP_VERSION="$VERSION" "$ROOT/installer/windows/axepower.nsi"

ls -lh "$DIST/AxePower-v${VERSION}-Windows-Setup.exe" "$DIST/AxePower-v${VERSION}-windows-x86_64.zip"
