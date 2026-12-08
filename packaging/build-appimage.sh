#!/usr/bin/env bash
# Baut ein AppImage (Typ 2) ohne fremde Werkzeuge: eigene Startdatei (packaging/appimage-runtime) + Squashfs.
#
#   packaging/build-appimage.sh            -> release/ASCII-Fish-Tank-x86_64.AppImage
#
# Braucht: rustup, zig (pip install ziglang), cargo-zigbuild, mksquashfs (Paket squashfs-tools; unter NixOS: nix-shell -p squashfsTools).
# Das Programm wird gegen glibc 2.31 gebaut. Unter NixOS startet das AppImage über `appimage-run` (oder direkt, siehe README).
set -euo pipefail
cd "$(dirname "$0")/.."
ARCH="${1:-x86_64}"
case "$ARCH" in
  x86_64)  GNU=x86_64-unknown-linux-gnu;  MUSL=x86_64-unknown-linux-musl;  LOADER=/lib64/ld-linux-x86-64.so.2 ;;
  *) echo "Architektur: nur x86_64" >&2; exit 1 ;;
esac
command -v mksquashfs >/dev/null || { echo "mksquashfs fehlt (squashfs-tools installieren, NixOS: nix-shell -p squashfsTools)" >&2; exit 1; }

rustup target add "$GNU" "$MUSL" >/dev/null 2>&1 || true
cargo zigbuild --release --target "$GNU.2.31"
( cd packaging/appimage-runtime && cargo zigbuild --release --target "$MUSL" )
RUNTIME="packaging/appimage-runtime/target/$MUSL/release/appimage-runtime"

WORK="$(mktemp -d)"
APPDIR="$WORK/AppDir"
install -Dm755 "target/$GNU/release/ascii-meer" "$APPDIR/usr/bin/ascii-meer"
install -Dm644 packaging/ascii-meer.desktop "$APPDIR/ascii-meer.desktop"
install -Dm644 packaging/ascii-meer.png "$APPDIR/ascii-meer.png"
install -Dm644 packaging/ascii-meer.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/ascii-meer.png"
cp packaging/ascii-meer.png "$APPDIR/.DirIcon"

cat > "$APPDIR/AppRun" <<EOF
#!/bin/sh
HERE="\$(dirname "\$(readlink -f "\$0")")"
# NixOS ohne Standard-Ladeprogramm: über appimage-run (FHS-Umgebung) neu starten
if [ ! -e $LOADER ] && [ -z "\$ASCII_MEER_VIA_APPIMAGE_RUN" ]; then
  if command -v appimage-run >/dev/null 2>&1 && [ -n "\$APPIMAGE" ]; then
    ASCII_MEER_VIA_APPIMAGE_RUN=1 exec appimage-run "\$APPIMAGE" "\$@"
  fi
  echo "ASCII Meer: Auf NixOS bitte mit 'appimage-run' starten (programs.appimage.enable = true;) oder programs.nix-ld.enable = true setzen." >&2
  exit 1
fi
exec "\$HERE/usr/bin/ascii-meer" "\$@"
EOF
chmod 755 "$APPDIR/AppRun"

mksquashfs "$APPDIR" "$WORK/app.squashfs" -root-owned -noappend -comp gzip -quiet -no-progress

OUT="release/ASCII-Fish-Tank-$ARCH.AppImage"
mkdir -p release
cp "$RUNTIME" "$WORK/runtime"
# AppImage-Kennung "AI\x02" in den ELF-Kopf (Byte 8-10) schreiben
printf 'AI\002' | dd of="$WORK/runtime" bs=1 seek=8 count=3 conv=notrunc status=none

# Squashfs beginnt am Ende der ELF-Abschnittstabelle – das muss genau der Dateigröße der Startdatei entsprechen
OFFSET="$(LC_ALL=C readelf -h "$WORK/runtime" | awk '/Start of section headers/{o=$5} /Size of section headers/{s=$5} /Number of section headers/{n=$5} END{print o+s*n}')"
SIZE="$(stat -c%s "$WORK/runtime")"
if [ "$OFFSET" != "$SIZE" ]; then echo "Startdatei hat Daten hinter der Abschnittstabelle ($OFFSET != $SIZE)" >&2; exit 1; fi

cat "$WORK/runtime" "$WORK/app.squashfs" > "$OUT"
chmod 755 "$OUT"
rm -rf "$WORK"
echo "$OUT  ($(du -h "$OUT" | cut -f1))"
