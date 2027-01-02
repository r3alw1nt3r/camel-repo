# Dell Thrower 2 - Installation Guide

## 0.1.0-alpha (desktop-first)

First public alpha. Linux desktop is the supported target for this
release; the Android build exists but is not yet verified on a device.

Playable modes: Story (Haliade installation), Endless, Sandbox,
Throwing Range, Deller Surfers (with tutorial), Repair Dells and
Dell Defense, plus Garage, achievements and statistics.

Known alpha limits:

- Account & Sync is locked for now ("Will be released in future
  updates!"). Save export/import lives in that tab and arrives with it.
- The "Next Shift" row in Haliade is a placeholder for a future mode.
- Sandbox assumes a 1280x720 window (ground line is fixed).
- Endless is a pure score attack with no run-end screen yet.

Runtime note: the binary links against ALSA (`libasound.so.2`).
Install your distribution's ALSA library package if the game fails
to start with a shared-library error.

Releases (tag builds) attach a ready-to-run tarball and an AppImage
to the GitHub release; no Rust toolchain needed for those.

If the game crashes, a `crash.log` is written next to your save
(`~/.local/share/dell-thrower-2/crash.log`) — please attach it to
bug reports.

## Prerequisites

Install the following before building:

- Rust toolchain (1.75 or newer) via rustup
- System libraries (see distribution-specific commands below)
- For musl builds: `musl-tools` and `musl-dev`

## Clone the repository

```bash
git clone https://github.com/hakuxyz/dell-thrower.git
cd dell-thrower
```

## Install on Linux (from source)

The installer builds the game locally and installs it into your home
directory. No root rights are needed, and your saves and settings are
never touched.

```bash
./scripts/install.sh
```

This installs:

- Binary: `~/.local/bin/dell-thrower-2`
- Assets: `~/.local/share/dell-thrower-2/`
- Desktop entry: `~/.local/share/applications/dell-thrower-2.desktop`
- Icon: `~/.local/share/icons/hicolor/256x256/apps/dell-thrower-2.png`

The XDG variables `XDG_BIN_HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME`
are respected. The first build downloads Rust crates, so it needs a
network connection (or a warm Cargo cache).

Launch the game from your application menu, or run:

```bash
dell-thrower-2
```

### Updating

Run the installer again over an existing installation:

```bash
./scripts/install.sh
```

The binary and assets are replaced. Your save file
(`~/.local/share/dell-thrower-2/save.json`) and settings
(`~/.config/dell-thrower-2/settings.json`) are preserved.

### Uninstalling

```bash
./scripts/uninstall.sh
```

This removes the binary, desktop entry and icon, and keeps your saves,
settings and assets. To remove everything, including saves and settings:

```bash
./scripts/uninstall.sh --purge
```

The purge asks for confirmation before deleting anything.

### Run directly from the repository

```bash
./run.sh
```

This uses the release binary if it exists, builds it if needed, and
forwards extra arguments to the game. `./run.sh --debug` uses the
debug build instead.

## Install system dependencies (Ubuntu/Debian)

```bash
sudo apt-get update
sudo apt-get install -y pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

For Fedora:

```bash
sudo dnf install libX11-devel libXi-devel mesa-libGL-devel alsa-lib-devel
```

For Arch Linux:

```bash
sudo pacman -S pkg-config libx11 libxi mesa-libgl alsa-lib
```

## Install the Rust toolchain

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

## Build for GNU/Linux

```bash
cargo build --release
```

The executable is written to `target/release/dell-thrower-2`.

## Run the game

```bash
./target/release/dell-thrower-2
```

Runtime requirements:

- A desktop environment with a display (X11/Wayland)
- OpenGL 3.2 or later (Mesa drivers)
- ALSA for audio (audio is disabled if unavailable)

## Build for musl

Install the musl toolchain:

```bash
sudo apt-get install -y musl-tools musl-dev
```

Add the musl target:

```bash
rustup target add x86_64-unknown-linux-musl
```

Build for musl:

```bash
cargo build --release --target x86_64-unknown-linux-musl
```

The executable is written to `target/x86_64-unknown-linux-musl/release/dell-thrower-2`.

System dependencies (X11, OpenGL, ALSA) must be available for the musl target. On Debian/Ubuntu, install the corresponding `-dev` packages as shown above; for musl, the packages must provide musl-linked libraries. The musl build is not verified by the project and may not link on every distribution.

## Android (debug APK)

Prerequisites:
- JDK 17+ (`JAVA_HOME` set)
- Android SDK + platform tools + build-tools
- Android NDK r28+ (`ANDROID_NDK_ROOT` / `NDK_HOME`)
- Rust target: `rustup target add aarch64-linux-android`
- `cargo-apk`: `cargo install cargo-apk --locked`

Build:

```bash
export JAVA_HOME=/path/to/jdk
export ANDROID_HOME=$HOME/Android/Sdk
export ANDROID_NDK_ROOT=$ANDROID_HOME/ndk/<version>
export NDK_HOME=$ANDROID_NDK_ROOT
cargo apk build -p dell-thrower-2 --target aarch64-linux-android
```

APK output: `target/debug/apk/dell-thrower-2.apk` (signed debug APK when a debug keystore is configured).

The game remains Rust + Macroquad. The Android build uses the `cdylib` library target; desktop uses the normal binary.

## Save export/import and cloud sync

- Save format is shared between Linux and Android (versioned JSON with migrations).
- Manual export/import is available in Settings -> Account & Sync. Export writes `dell-thrower-2-save.json` to the platform export folder (Linux: downloads folder; Android: app external files dir).
- Import validates the file, refuses newer-save downgrades, and creates a local backup before replacing the save.
- Cloud sync is optional. Configure `sync.server_url` in `settings.json` (or `DELL_THROWER_SYNC_URL` on first run) and use Connect account / Sync now in Settings -> Account & Sync.
- Sync contract (v1): `POST /v1/device/link/start`, `POST /v1/device/link/poll`, `GET /v1/save`, `PUT /v1/save` with bearer token. The client never stores server secrets; device tokens are stored locally.
- Conflicts are not auto-merged. The UI keeps both copies and lets the player keep local or keep remote (local backup first).
