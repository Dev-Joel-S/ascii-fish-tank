#!/usr/bin/env bash
# Baut die Browser-Version als EINE Datei: dist/ascii-meer.html (WASM eingebettet, läuft auch per Doppelklick).
set -euo pipefail
cd "$(dirname "$0")"
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
cargo build --release --target wasm32-unknown-unknown
mkdir -p dist
BUNDLE="$(find ~/.cargo/registry/src -path '*miniquad-0.4.8/js/gl.js' | head -n1)"
python3 - "$BUNDLE" <<'PY'
import base64, sys, pathlib
bundle = pathlib.Path(sys.argv[1]).read_text()
wasm = pathlib.Path("target/wasm32-unknown-unknown/release/ascii-meer.wasm").read_bytes()
shell = pathlib.Path("web/shell.html").read_text()
out = shell.replace("{{BUNDLE}}", bundle).replace("{{WASM_B64}}", base64.b64encode(wasm).decode())
pathlib.Path("dist/ascii-meer.html").write_text(out)
print(f"dist/ascii-meer.html  ({len(out)/1024:.0f} KB, wasm {len(wasm)/1024:.0f} KB)")
PY
