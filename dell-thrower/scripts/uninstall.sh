#!/bin/sh
# Dell Thrower 2 uninstaller.
# Default: removes the binary, desktop entry and icon only.
# Your saves, settings and installed assets stay put.
# With --purge everything Dell Thrower 2 owns is removed, after confirmation.
set -eu

BIN_NAME="dell-thrower-2"

fail() {
    printf '%s\n' "uninstall.sh: error: $*" >&2
    exit 1
}

usage() {
    printf '%s\n' "Usage: $0 [--purge]"
    printf '%s\n' "  (default)  Remove binary, desktop entry and icon. Saves, settings and assets remain."
    printf '%s\n' "  --purge    Also remove installed assets, save file and settings. Asks for confirmation."
}

PURGE=0
for arg in "$@"; do
    case "$arg" in
        --purge) PURGE=1 ;;
        -h|--help) usage; exit 0 ;;
        *) fail "unknown argument: $arg (try --purge or --help)" ;;
    esac
done

[ -n "${HOME:-}" ] || fail "HOME is not set. Cannot determine install paths."
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
APP_DIR="$DATA_HOME/$BIN_NAME"
CONFIG_APP_DIR="$CONFIG_HOME/$BIN_NAME"
BIN_PATH="$BIN_DIR/$BIN_NAME"
DESKTOP_PATH="$DATA_HOME/applications/$BIN_NAME.desktop"
ICON_PATH="$DATA_HOME/icons/hicolor/256x256/apps/$BIN_NAME.png"

# only ever delete inside our own well-known paths
case "$APP_DIR" in
    */"$BIN_NAME") ;;
    *) fail "refusing unexpected data path: $APP_DIR" ;;
esac
case "$CONFIG_APP_DIR" in
    */"$BIN_NAME") ;;
    *) fail "refusing unexpected config path: $CONFIG_APP_DIR" ;;
esac

remove_file() {
    if [ -e "$1" ]; then
        rm -f "$1"
        printf 'removed %s\n' "$1"
    fi
}

remove_file "$BIN_PATH"
remove_file "$DESKTOP_PATH"
remove_file "$ICON_PATH"

if [ "$PURGE" -eq 0 ]; then
    printf '%s\n' "Binary, desktop entry and icon removed."
    printf '%s\n' "Kept on purpose:"
    printf '  Assets:   %s\n' "$APP_DIR/assets"
    printf '  Save:     %s/save.json\n' "$APP_DIR"
    printf '  Settings: %s/settings.json\n' "$CONFIG_APP_DIR"
    printf '%s\n' "Run with --purge to remove those as well."
    exit 0
fi

printf '%s\n' "This will permanently delete:"
printf '  Assets and save: %s\n' "$APP_DIR"
printf '  Settings:        %s\n' "$CONFIG_APP_DIR"
printf '  (plus the binary, desktop entry and icon removed above)\n'
printf '%s\n' "Saves and settings cannot be recovered afterwards."
printf 'Type y and press Enter to continue: '
IFS= read -r reply || reply=""
case "$reply" in
    y|Y|yes|YES) ;;
    *)
        printf '%s\n' "Aborted. Nothing else was removed."
        exit 1
        ;;
esac

rm -rf "$APP_DIR"
printf 'removed %s\n' "$APP_DIR"
rm -rf "$CONFIG_APP_DIR"
printf 'removed %s\n' "$CONFIG_APP_DIR"
printf '%s\n' "Done. Dell Thrower 2 is fully removed from this user account."
