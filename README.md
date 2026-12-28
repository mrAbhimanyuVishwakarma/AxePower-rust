# AxePower (Rust Edition)

Pure Rust remake of [AxePower](https://github.com/mrAbhimanyuVishwakarma/AxePower) v2.1.6 — a one-click laptop power optimizer and desktop control center built with **100% Rust** (`eframe`/`egui` native desktop GUI, zero C#/.NET, zero Electron, zero JS/TS frontend).

## Workspace Architecture

| Crate | Purpose |
| :--- | :--- |
| `crates/axepower-core` | Core domain models, atomic settings service with null-repair, skin compiler & catalog (all 43 AxePower JSON skins), logging & secret redaction, power plans (`powercfg` on Windows / `powerprofilesctl` & `cpufreq` on Linux), battery telemetry & 24h history, `sysinfo` hardware monitor, display refresh switching, auto-switch hysteresis engine, game scanner & Game Mode, routines engine, power timer, Music engine (`symphonia` + `cpal` + `lofty` + SQLite `rusqlite` + LRC lyrics + palette quantizer), offline LAN Drop HTTP server (`axum` + QR bearer-token auth + rate limiter), Phone Hub (`scrcpy`/`adb`/spacedesk/Phone Link), Software Hub & Update Shield, System Care / Doctor / Cleanup / DNS, Uninstaller Pro (discovery, Sift4 leftover scanner, squarified treemap), Debloat guarded launchers, Terminal console, Tools, Ed25519 update verifier, and Trust inventory. |
| `crates/axepower-app` | Pure Rust native GUI built with `eframe`/`egui` (`glow` renderer), implementing all 15 sidebar pages, live 2x2 CPU/GPU/RAM/NET sparklines, 24h battery trend, 43-skin gallery, compact header music player, ambient mode overlay, native QR code rendering, first-run Welcome wizard, guarded Confirmation modal, Patch Notes modal, and read-only `--self-test` CLI flag. |
| `crates/axepower-update-signing` | Ed25519 signing CLI (`keygen`, `hash`, `sign`, `verify`) replacing `tools/AxePower.UpdateSigning`. |

## Downloads & Installers

Grab prebuilt installers from the GitHub Releases page:
- **Windows**: `AxePower-v2.1.6-Windows-Setup.exe` (NSIS installer) or `AxePower-v2.1.6-windows-x86_64.zip` (portable)
- **Linux**: `AxePower-v2.1.6-linux-amd64.deb` (Debian/Ubuntu) or `AxePower-v2.1.6-linux-x86_64.tar.gz` (portable with `install.sh`)

## Build & Run from Source

```bash
# Run unit and integration tests (including live LAN Drop HTTP round-trip & all 43 skins)
cargo test --workspace

# Run read-only diagnostic self-test
cargo run -p axepower-app -- --self-test

# Build optimized release binaries
cargo build --workspace --release

# Launch AxePower
./target/release/axepower
```

### Linux System Dependencies (Ubuntu / Debian)
```bash
sudo apt-get install libxkbcommon-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxcb-render0-dev libxcb-randr0-dev libxcb-glx0-dev libasound2-dev \
  libgl1-mesa-dev libwayland-dev libgtk-3-dev
```

## License

MIT License — same as original AxePower. Audio metadata reading uses `lofty` (MIT/Apache-2.0) instead of LGPL TagLib#.
