#!/usr/bin/env bash
# Cross-builds the Windows exe (64-bit) from Linux -> release/ASCII-Fish-Tank-windows-x86_64.exe
# Needs: rustup, zig (pip install ziglang), cargo-zigbuild.
# The exe is a single standalone file (font embedded, no console window, needs OpenGL 2.1+ like any GPU driver provides).
set -euo pipefail
cd "$(dirname "$0")/.."
TARGET=x86_64-pc-windows-gnu
mkdir -p release
rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo zigbuild --release --target "$TARGET"
cp "target/$TARGET/release/ascii-meer.exe" release/ASCII-Fish-Tank-windows-x86_64.exe
echo "release/ASCII-Fish-Tank-windows-x86_64.exe  ($(du -h release/ASCII-Fish-Tank-windows-x86_64.exe | cut -f1))"
