# ASCII Fish Tank

A glowing ASCII ocean you can dive into: a sandy beach with a crab, day and night, three depth zones, fish you can name and feed, and giants in the deep. Everything is drawn from text characters and lit with a GPU glow.

Written in Rust with [macroquad](https://github.com/not-fl3/macroquad). Runs natively on Linux and in the browser (WebAssembly, phones included).

![Surface by day](docs/screenshot-day.png)

| Deep sea | Abyss |
|---|---|
| ![A giant jellyfish and a small kraken](docs/screenshot-deep-jellyfish.png) | ![An anglerfish above a giant octopus](docs/screenshot-deep-octopus.png) |

## Features

- **A world eight screens tall.** Scroll or swipe from the beach down to the sea floor (about 4000 m on the depth readout). Sunlit, twilight and midnight zones each have their own look and residents.
- **Day and night** follow your computer's clock: sun, moon, stars, clouds, shooting stars, and sun or moon glitter on the waves. Press `Z` for a time-lapse.
- **Fish with behavior.** They swim forward and make real turns, glide between bursts, and move more slowly at night. Three small fish travel as a school behind a leader, and some fish come over to look at your mouse pointer.
- **Hunger and feeding.** Fish only go for food when they are hungry. Their mouths open before a bite and chew afterwards. Pick one of four foods: flakes (sink slowly), pellets (sink fast), shrimp (wiggle), krill (drifting cloud).
- **Names.** Hover or tap a creature to see its name. Right-click or long-press to rename it, or to release a fish. Names are saved.
- **The deep.** A swordfish hunts a small kraken (which escapes in a cloud of ink), an anglerfish carries a glowing lure, and a giant octopus and a giant jellyfish are painted from hundreds of glowing characters.
- **Events.** From time to time a school of fish crosses the screen, a dolphin jumps, a whale passes by, or birds fly across the sky.
- **Idle mode.** After 60 seconds without input the interface fades out and the camera glides slowly through the whole sea, like an aquarium display.

## Controls

| Action | Mouse / keyboard | Touch |
|---|---|---|
| Show or hide the food tray | round `*·*` button (bottom left), or `T` | round `*·*` button |
| Choose food | click it in the tray, or `1`–`4` | tap it in the tray |
| Feed | click the water, drag food from the tray, or `Space` | tap, or drag from the tray |
| Dive | mouse wheel, arrow keys, `PageUp` / `PageDown`, `Home` / `End`, slider on the right edge | swipe, slider on the right edge |
| See a name | hover over or click a creature | tap it |
| Rename or release | right-click | long-press |
| Show all names | `N` | – |
| Add a fish | `+` button (bottom right), or `=` / numpad `+` | `+` button |
| Fullscreen | `F` or `F11` | – |
| Time-lapse on or off | `Z` | – |

Food always falls from the top: when the surface is on screen it drops through the air and splashes in, otherwise it enters at the top edge of the screen.

Fish and their names are saved: natively in `~/.ascii-meer-v2.txt`, in the browser in local storage.

## Download

Ready-made builds are on the [Releases page](../../releases):

| File | For |
|---|---|
| `ASCII-Fish-Tank-x86_64.AppImage` | Any Linux x86_64, including NixOS (via `appimage-run`) |
| `ascii-fish-tank_<version>_amd64.deb` | Ubuntu 20.04+ and Debian 11+ |
| [`ASCII-Fish-Tank-windows-x86_64.exe`](https://github.com/Dev-Joel-S/ascii-fish-tank/releases/download/v0.13.0/ASCII-Fish-Tank-windows-x86_64.exe) | Windows 10/11, 64-bit |

### Ubuntu / Debian

```bash
sudo apt install ./ascii-fish-tank_<version>_amd64.deb
ascii-fish-tank
```

`apt` installs the OpenGL and X11 libraries it needs. The game also appears in the application menu.

### AppImage

```bash
chmod +x ASCII-Fish-Tank-x86_64.AppImage
./ASCII-Fish-Tank-x86_64.AppImage
```

The AppImage uses a small runtime written for this project (`packaging/appimage-runtime`, Rust, statically linked). It unpacks itself to `~/.cache/appimage-ascii-meer/` and needs no FUSE. The program inside is built against glibc 2.31, so it runs on most current Linux systems.

On NixOS, AppImages run through `appimage-run`. Enable it once:

```nix
programs.appimage = { enable = true; binfmt = true; };
```

After that you can start the file directly. Without that setting:

```bash
nix-shell -p appimage-run --run "appimage-run ./ASCII-Fish-Tank-x86_64.AppImage"
```

### Windows

Download `ASCII-Fish-Tank-windows-x86_64.exe` and double-click it. The exe is a single standalone file (the font is built in) and opens no console window. Your saved fish are stored in `%APPDATA%\.ascii-meer-v2.txt`.

The exe is not code-signed, so Windows SmartScreen may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

## Build from source

### Native

```bash
cargo run --release
```

Developed and tested on Linux x86_64. It needs OpenGL and X11 (Wayland support comes from miniquad but has not been tried). macOS should work through [miniquad](https://github.com/not-fl3/miniquad) but has not been tried.

### Browser (single HTML file)

```bash
rustup target add wasm32-unknown-unknown
./build-web.sh
```

This writes `dist/ascii-meer.html`: one self-contained file (the WebAssembly module is embedded) that you can open by double-click or host anywhere. It adapts to portrait and landscape and respects the safe areas of phones. Requires `python3`.

### Nix / NixOS

```bash
nix run .
```

`flake.nix` provides a package, an app and a dev shell for `x86_64-linux`.

### Release builds

The release files are cross-built on Linux with [zig](https://ziglang.org) and [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) (`pip install ziglang`, `cargo install cargo-zigbuild`):

```bash
packaging/build-appimage.sh   # also needs mksquashfs (squashfs-tools)
packaging/build-deb.sh
packaging/build-windows.sh
```

Results are written to `release/`.

## How it works

- **Text as graphics.** Every creature is ASCII art drawn glyph by glyph, so bodies can wave along their length and heads can be brighter than tails. The two giants are not sprites: they are sampled per character from analytic shapes with density-based glyph choice (`@#%` for dense parts, `.:` for thin ones), which gives the painted look.
- **Glow.** The scene is rendered a second time into a half-resolution texture containing only glowing glyphs, blurred, and added back on top (a small bloom shader, written in GLSL for WebGL 1 compatibility).
- **Depth.** The world is one tall column with a camera. Creatures live in separate depth bands. Background fish shadows and foreground particles move at different speeds than the scene to give parallax, and drifting colored fog fills the dark water.
- **Behavior.** Fish steer by heading with a limited turn rate. Targets are chosen mostly ahead of the fish. School members follow a slot behind their leader. Hunger, curiosity and the day cycle change what they do.

## Project layout

```
src/main.rs                 simulation, rendering, input, UI
src/store.rs                saving, time zone and the rename field (native files / browser JS)
web/shell.html              page shell for the WebAssembly build
build-web.sh                builds dist/ascii-meer.html
packaging/                  desktop entry, icon, AppImage script and runtime
nix/package.nix, flake.nix  Nix packaging
assets/                     font
docs/                       screenshots
```

## Notes

- The in-app text (depth zones, creature names, the rename dialog) is German. The crate is called `ascii-meer` (German for "ASCII sea").
- The glow is rendered at reduced resolution to stay cheap. It has only been tested with software rendering and in headless browsers, not on a range of real GPUs, phones, Windows or macOS.
- The AppImage has been checked with `appimage-run` from nixpkgs (it recognises and unpacks the file) and started directly. It has not been run on an installed NixOS system.
- The `.deb` was installed and started on Ubuntu 24.04. The Windows exe is cross-built from Linux (see the release notes for how far it has been tested).

## License

The code is released under the MIT License, see [`LICENSE`](LICENSE).

The bundled font [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) is licensed under the SIL Open Font License 1.1, see [`assets/JetBrainsMono-OFL.txt`](assets/JetBrainsMono-OFL.txt).
