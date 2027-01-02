#!/bin/sh
# Development launcher for Dell Thrower 2.
# Uses the release binary when present, otherwise builds it.
# Pass --debug to use (or build) the debug binary instead.
# Extra arguments are forwarded to the game. Exit status is the game's.
set -eu

case "$0" in
    */*) SCRIPT_PATH_DIR=${0%/*} ;;
    *) SCRIPT_PATH_DIR=. ;;
esac
[ -n "$SCRIPT_PATH_DIR" ] || SCRIPT_PATH_DIR=/
SCRIPT_DIR=$(CDPATH= cd -- "$SCRIPT_PATH_DIR" && pwd)
REPO_ROOT="$SCRIPT_DIR"
[ -f "$REPO_ROOT/Cargo.toml" ] || {
    printf '%s\n' "run.sh: error: Cargo.toml not found in $REPO_ROOT. Is this script in the repository root?" >&2
    exit 1
}

if ! command -v cargo >/dev/null 2>&1 && [ -n "${HOME:-}" ] && [ -f "$HOME/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
fi

WANT_DEBUG=0
if [ "${1:-}" = "--debug" ]; then
    WANT_DEBUG=1
    shift
fi

pick_binary() {
    if [ "$WANT_DEBUG" -eq 1 ]; then
        printf '%s\n' "$REPO_ROOT/target/debug/dell-thrower-2"
    elif [ -x "$REPO_ROOT/target/release/dell-thrower-2" ]; then
        printf '%s\n' "$REPO_ROOT/target/release/dell-thrower-2"
    elif [ -x "$REPO_ROOT/target/debug/dell-thrower-2" ]; then
        printf '%s\n' "$REPO_ROOT/target/debug/dell-thrower-2"
    else
        printf '%s\n' "$REPO_ROOT/target/release/dell-thrower-2"
    fi
}

BIN=$(pick_binary)
if [ ! -x "$BIN" ]; then
    command -v cargo >/dev/null 2>&1 || {
        printf '%s\n' "run.sh: error: no binary found and cargo is missing. Install Rust via rustup (https://rustup.rs), then run: cargo build --release" >&2
        exit 1
    }
    if [ "$WANT_DEBUG" -eq 1 ]; then
        (cd "$REPO_ROOT" && cargo build) || exit 1
    else
        (cd "$REPO_ROOT" && cargo build --release) || exit 1
    fi
fi

# the game resolves runtime assets relative to the repository root
cd "$REPO_ROOT"
exec "$BIN" "$@"
