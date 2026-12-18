#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SO_PATH="$ROOT_DIR/src/main/jniLibs/arm64-v8a/librust_core.so"
BACKUP_PATH="/tmp/calculmok_librust_core.so.bak"

if [ -f "$SO_PATH" ]; then
    cp "$SO_PATH" "$BACKUP_PATH"
fi

restore_backup() {
    if [ -f "$BACKUP_PATH" ]; then
        mkdir -p "$(dirname "$SO_PATH")"
        cp "$BACKUP_PATH" "$SO_PATH"
    fi
}

trap restore_backup ERR

cd "$ROOT_DIR/rust_core"
cargo check
cargo ndk -t arm64-v8a -o "$ROOT_DIR/src/main/jniLibs" build --release

trap - ERR
rm -f "$BACKUP_PATH"

cd "$ROOT_DIR"
./gradlew installDebug
