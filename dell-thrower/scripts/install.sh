#!/bin/sh
# Dell Thrower 2 installer.
# Builds the game from source and installs it into your home directory.
# No root needed. Safe to run repeatedly: saves and settings are never touched.
set -eu

BIN_NAME="dell-thrower-2"
APP_NAME="Dell Thrower 2"

fail() {
    printf '%s\n' "install.sh: error: $*" >&2
    exit 1
}

warn() {
    printf '%s\n' "install.sh: warning: $*" >&2
}

info() {
    printf '%s\n' "install.sh: $*"
}

# --- locate the repository root (works from any working directory) ---
case "$0" in
    */*) SCRIPT_PATH_DIR=${0%/*} ;;
    *) SCRIPT_PATH_DIR=. ;;
esac
[ -n "$SCRIPT_PATH_DIR" ] || SCRIPT_PATH_DIR=/
SCRIPT_DIR=$(CDPATH= cd -- "$SCRIPT_PATH_DIR" && pwd)
REPO_ROOT=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)
[ -f "$REPO_ROOT/Cargo.toml" ] || fail "Cargo.toml not found in $REPO_ROOT. Is this script inside the dell-thrower repository?"
[ -f "$REPO_ROOT/src/main.rs" ] || fail "src/main.rs not found in $REPO_ROOT."
[ -d "$REPO_ROOT/assets" ] || fail "assets/ directory not found in $REPO_ROOT."
ICON_SRC="$REPO_ROOT/assets/art/png/logo_title.png"
[ -f "$ICON_SRC" ] || fail "project icon not found: $ICON_SRC"

# --- installation paths (XDG conventions, no root) ---
[ -n "${HOME:-}" ] || fail "HOME is not set. Cannot determine where to install."
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
APP_DIR="$DATA_HOME/$BIN_NAME"
APPS_DIR="$DATA_HOME/applications"
ICON_DIR="$DATA_HOME/icons/hicolor/256x256/apps"
BIN_PATH="$BIN_DIR/$BIN_NAME"
DESKTOP_PATH="$APPS_DIR/$BIN_NAME.desktop"
ICON_PATH="$ICON_DIR/$BIN_NAME.png"

# refuse anything that does not look like our own per-user paths
case "$APP_DIR" in
    */"$BIN_NAME") ;;
    *) fail "refusing unexpected data path: $APP_DIR" ;;
esac
case "$BIN_PATH" in
    */"$BIN_NAME") ;;
    *) fail "refusing unexpected binary path: $BIN_PATH" ;;
esac

# --- toolchain ---
if ! command -v cargo >/dev/null 2>&1 && [ -f "$HOME/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
fi
command -v cargo >/dev/null 2>&1 || fail "cargo not found. Install Rust with rustup (https://rustup.rs), then run this script again."
command -v rustc >/dev/null 2>&1 || fail "rustc not found next to cargo. Reinstall the Rust toolchain via rustup (https://rustup.rs)."

# optional library probe: warnings only, the real build decides
if command -v pkg-config >/dev/null 2>&1; then
    missing=""
    for module in x11 xi gl alsa; do
        pkg-config --exists "$module" 2>/dev/null || missing="$missing $module"
    done
    if [ -n "$missing" ]; then
        warn "pkg-config cannot find:$missing"
        warn "The build needs X11, OpenGL and ALSA development files. Examples:"
        warn "  Debian/Ubuntu: sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev"
        warn "  Fedora:        sudo dnf install libX11-devel libXi-devel mesa-libGL-devel alsa-lib-devel"
        warn "  Arch Linux:    sudo pacman -S pkg-config libx11 libxi mesa-libgl alsa-lib"
    fi
fi

# --- staging area, always cleaned up ---
STAGE=$(mktemp -d "${TMPDIR:-/tmp}/dell-thrower-install.XXXXXX") || fail "could not create a temporary directory"
cleanup() {
    rm -rf "$STAGE"
}
trap cleanup EXIT INT TERM

# --- build first: a failed build must never replace a working install ---
info "Building release binary (first build can take a few minutes)..."
if ! (cd "$REPO_ROOT" && cargo build --release); then
    fail "build failed. Any existing installation was left untouched."
fi
BUILT="$REPO_ROOT/target/release/$BIN_NAME"
[ -x "$BUILT" ] || fail "build finished but the expected binary is missing: $BUILT"

info "Staging assets..."
cp -R "$REPO_ROOT/assets" "$STAGE/assets"
cp "$ICON_SRC" "$STAGE/$BIN_NAME.png"

# --- install binary (same-directory rename, then verify) ---
info "Installing files..."
mkdir -p "$BIN_DIR" "$APPS_DIR" "$ICON_DIR" "$APP_DIR"
cp "$BUILT" "$BIN_DIR/.$BIN_NAME.tmp.$$"
chmod +x "$BIN_DIR/.$BIN_NAME.tmp.$$"
mv -f "$BIN_DIR/.$BIN_NAME.tmp.$$" "$BIN_PATH"

# assets swap: the game's save.json lives beside assets/ in APP_DIR and
# is deliberately not part of this swap.
if [ -d "$APP_DIR/assets" ]; then
    rm -rf "$APP_DIR/assets.old.$$"
    mv "$APP_DIR/assets" "$APP_DIR/assets.old.$$"
fi
mv "$STAGE/assets" "$APP_DIR/assets"
rm -rf "$APP_DIR/assets.old.$$"
cp "$STAGE/$BIN_NAME.png" "$ICON_PATH"

# --- desktop entry (Exec value is quoted and escaped for spaces/specials) ---
exec_escaped=$(printf '%s' "$BIN_PATH" | sed 's/\\/\\\\/g; s/"/\\"/g; s/\$/\\\$/g; s/`/\\`/g')
{
    printf '[Desktop Entry]\n'
    printf 'Type=Application\n'
    printf 'Name=%s\n' "$APP_NAME"
    printf 'Comment=A stylized 2D arcade game. Throw Dells, install Haliade.\n'
    printf 'Exec="%s"\n' "$exec_escaped"
    printf 'Path=%s\n' "$APP_DIR"
    printf 'Icon=%s\n' "$ICON_PATH"
    printf 'Terminal=false\n'
    printf 'Categories=Game;ArcadeGame;\n'
    printf 'StartupNotify=true\n'
} > "$DESKTOP_PATH.tmp.$$"
mv -f "$DESKTOP_PATH.tmp.$$" "$DESKTOP_PATH"

# --- verify the result ---
[ -x "$BIN_PATH" ] || fail "verification failed: $BIN_PATH is not executable"
[ -f "$DESKTOP_PATH" ] || fail "verification failed: desktop entry missing: $DESKTOP_PATH"
[ -f "$ICON_PATH" ] || fail "verification failed: icon missing: $ICON_PATH"
[ -d "$APP_DIR/assets" ] || fail "verification failed: assets missing: $APP_DIR/assets"

case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) warn "$BIN_DIR is not on your PATH. Add it, or launch the game by its full path." ;;
esac

printf '%s\n' ""
printf '%s\n' "Installed $APP_NAME:"
printf '  Binary:  %s\n' "$BIN_PATH"
printf '  Data:    %s (assets inside; your save and settings were preserved)\n' "$APP_DIR"
printf '  Desktop: %s\n' "$DESKTOP_PATH"
printf '%s\n' ""
printf 'Launch it with: %s\n' "$BIN_PATH"
printf 'Or pick "%s" from your application menu.\n' "$APP_NAME"
