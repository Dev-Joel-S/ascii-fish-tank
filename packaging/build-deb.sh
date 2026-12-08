#!/usr/bin/env bash
# Builds a .deb for Ubuntu / Debian (amd64) -> release/ascii-fish-tank_<version>_amd64.deb
# Needs: rustup, zig (pip install ziglang), cargo-zigbuild.
# Built against glibc 2.31, so it installs on Ubuntu 20.04 and newer and Debian 11 and newer.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
TARGET=x86_64-unknown-linux-gnu
mkdir -p release
rustup target add "$TARGET" >/dev/null 2>&1 || true
cargo zigbuild --release --target "$TARGET.2.31"

root="$(mktemp -d)"; chmod 755 "$root"
install -Dm755 "target/$TARGET/release/ascii-meer" "$root/usr/bin/ascii-fish-tank"
sed -e 's/^Exec=.*/Exec=ascii-fish-tank/' -e 's/^Icon=.*/Icon=ascii-fish-tank/' packaging/ascii-meer.desktop > "$root/ascii-fish-tank.desktop"
install -Dm644 "$root/ascii-fish-tank.desktop" "$root/usr/share/applications/ascii-fish-tank.desktop"
rm "$root/ascii-fish-tank.desktop"
install -Dm644 packaging/ascii-meer.png "$root/usr/share/icons/hicolor/256x256/apps/ascii-fish-tank.png"
install -Dm644 README.md "$root/usr/share/doc/ascii-fish-tank/README.md"
install -Dm644 LICENSE "$root/usr/share/doc/ascii-fish-tank/copyright"
mkdir -p "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<CTRL
Package: ascii-fish-tank
Version: $VERSION
Section: games
Priority: optional
Architecture: amd64
Depends: libc6 (>= 2.31), libgl1, libx11-6, libxi6
Recommends: libegl1, libwayland-client0, libwayland-egl1, libxkbcommon0
Maintainer: ASCII Fish Tank <noreply@users.noreply.github.com>
Description: Glowing ASCII ocean you can dive into
 Beach, day and night, three depth zones, fish you can name and feed,
 a hunting swordfish, giant octopus and jellyfish. Rust + macroquad (OpenGL).
CTRL
out="release/ascii-fish-tank_${VERSION}_amd64.deb"
dpkg-deb --root-owner-group --build "$root" "$out" >/dev/null
rm -rf "$root"
echo "$out"
