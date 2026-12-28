#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-2.1.6}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DIST="$ROOT/dist"
PKG_NAME="axepower"
ARCH="amd64"
DEB_DIR="$DIST/${PKG_NAME}_${VERSION}_${ARCH}"
TAR_DIR="$DIST/AxePower-v${VERSION}-linux-x86_64"

echo "Building Linux release packages for AxePower v${VERSION}..."
mkdir -p "$DIST"
rm -rf "$DEB_DIR" "$TAR_DIR"

BIN_APP="$ROOT/target/release/axepower"
BIN_SIGN="$ROOT/target/release/axepower-update-signing"
if [[ ! -f "$BIN_APP" || ! -f "$BIN_SIGN" ]]; then
  echo "ERROR: Release binaries missing in $ROOT/target/release. Run cargo build --workspace --release first."
  exit 1
fi

# 1. Debian / Ubuntu .deb package
mkdir -p "$DEB_DIR/DEBIAN" \
         "$DEB_DIR/usr/bin" \
         "$DEB_DIR/usr/share/axepower/skins" \
         "$DEB_DIR/usr/share/axepower/Profiles" \
         "$DEB_DIR/usr/share/applications" \
         "$DEB_DIR/usr/share/icons/hicolor/256x256/apps" \
         "$DEB_DIR/usr/share/doc/axepower"

install -m 0755 "$BIN_APP" "$DEB_DIR/usr/bin/axepower"
install -m 0755 "$BIN_SIGN" "$DEB_DIR/usr/bin/axepower-update-signing"
cp -r "$ROOT/skins/"* "$DEB_DIR/usr/share/axepower/skins/"
cp -r "$ROOT/Profiles/"* "$DEB_DIR/usr/share/axepower/Profiles/"
install -m 0644 "$ROOT/assets/logo.png" "$DEB_DIR/usr/share/icons/hicolor/256x256/apps/axepower.png"
install -m 0644 "$ROOT/LICENSE" "$DEB_DIR/usr/share/doc/axepower/copyright"

cat > "$DEB_DIR/usr/share/applications/axepower.desktop" <<EOF
[Desktop Entry]
Name=AxePower
Comment=One-click laptop power optimizer and desktop control center (Pure Rust)
Exec=/usr/bin/axepower
Icon=axepower
Terminal=false
Type=Application
Categories=System;Utility;Settings;
Keywords=power;battery;performance;gaming;monitor;
EOF

# Symlink /usr/share/axepower/skins discovery wrapper? AxePower checks executable dir + CWD + ~/.local/share/AxePower/skins;
# place skins right beside a symlink-free path or /usr/bin wrapper? Better: also check /usr/share/axepower/skins in SkinCatalog!
cat > "$DEB_DIR/DEBIAN/control" <<EOF
Package: axepower
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Depends: libc6, libasound2t64 | libasound2, libgl1, libxkbcommon0, libxcb1
Maintainer: Abhimanyu Vishwakarma <https://github.com/mrAbhimanyuVishwakarma/AxePower-rust>
Description: One-click laptop power optimizer and desktop control center (Pure Rust)
 Pure Rust remake of AxePower featuring Eco/Smart/Beast/Game Mode power switching,
 live hardware telemetry, 24h battery diagnostics, SQLite music player, LAN Drop
 Wi-Fi portal with QR auth, Phone Hub, Software Hub, System Care, Uninstaller Pro,
 terminal console, routines, power timer, and 43 customizable JSON skins.
EOF

dpkg-deb --build --root-owner-group "$DEB_DIR" "$DIST/AxePower-v${VERSION}-linux-amd64.deb"
rm -rf "$DEB_DIR"

# 2. Portable .tar.gz with install.sh / uninstall.sh
mkdir -p "$TAR_DIR/skins" "$TAR_DIR/Profiles"
install -m 0755 "$BIN_APP" "$TAR_DIR/axepower"
install -m 0755 "$BIN_SIGN" "$TAR_DIR/axepower-update-signing"
cp -r "$ROOT/skins/"* "$TAR_DIR/skins/"
cp -r "$ROOT/Profiles/"* "$TAR_DIR/Profiles/"
install -m 0644 "$ROOT/assets/logo.png" "$TAR_DIR/axepower.png"
install -m 0644 "$ROOT/LICENSE" "$TAR_DIR/LICENSE"

cat > "$TAR_DIR/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
PREFIX="${HOME}/.local"
DIR="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$PREFIX/bin" "$PREFIX/share/AxePower/skins" "$PREFIX/share/applications" "$PREFIX/share/icons/hicolor/256x256/apps"
install -m 0755 "$DIR/axepower" "$PREFIX/bin/axepower"
install -m 0755 "$DIR/axepower-update-signing" "$PREFIX/bin/axepower-update-signing"
cp -r "$DIR/skins/"* "$PREFIX/share/AxePower/skins/"
install -m 0644 "$DIR/axepower.png" "$PREFIX/share/icons/hicolor/256x256/apps/axepower.png"
cat > "$PREFIX/share/applications/axepower.desktop" <<DESK
[Desktop Entry]
Name=AxePower
Comment=One-click laptop power optimizer and desktop control center (Pure Rust)
Exec=$PREFIX/bin/axepower
Icon=axepower
Terminal=false
Type=Application
Categories=System;Utility;Settings;
DESK
echo "Installed AxePower to $PREFIX/bin/axepower"
echo "Run 'axepower' (or ensure \$HOME/.local/bin is in PATH)."
EOF
chmod +x "$TAR_DIR/install.sh"

cat > "$TAR_DIR/uninstall.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
PREFIX="${HOME}/.local"
rm -f "$PREFIX/bin/axepower" "$PREFIX/bin/axepower-update-signing" \
      "$PREFIX/share/applications/axepower.desktop" \
      "$PREFIX/share/icons/hicolor/256x256/apps/axepower.png"
echo "Removed AxePower binaries and desktop shortcut. User settings under ~/.local/share/AxePower were kept."
EOF
chmod +x "$TAR_DIR/uninstall.sh"

tar -C "$DIST" -czf "$DIST/AxePower-v${VERSION}-linux-x86_64.tar.gz" "AxePower-v${VERSION}-linux-x86_64"
rm -rf "$TAR_DIR"

ls -lh "$DIST/AxePower-v${VERSION}-linux-amd64.deb" "$DIST/AxePower-v${VERSION}-linux-x86_64.tar.gz"
