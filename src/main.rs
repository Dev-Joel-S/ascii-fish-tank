//! ASCII Meer – leuchtendes ASCII-Meer mit Strand, Tag/Nacht und drei Tiefenzonen.
//! Läuft nativ (Linux/Windows/macOS) und im Browser (WebAssembly, auch am Handy).
// Unter Windows kein Konsolenfenster im Release
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

use macroquad::miniquad::{BlendFactor, BlendState, Equation, PipelineParams, UniformType};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

mod store;

const FONT_BYTES: &[u8] = include_bytes!("../assets/JetBrainsMono-Medium.ttf");
const BASE: u16 = 32;

/* ------------------------------------------------------------------ */
/* Hilfsfunktionen                                                     */
/* ------------------------------------------------------------------ */

fn rf(a: f32, b: f32) -> f32 {
    if b <= a { a } else { gen_range(a, b) }
}
fn ri(a: usize, b: usize) -> usize {
    if b <= a { a } else { gen_range(a, b) }
}
fn pick<T: Copy>(a: &[T]) -> T {
    a[ri(0, a.len())]
}
fn cl(v: f32, a: f32, b: f32) -> f32 {
    v.max(a).min(b)
}
fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = cl((x - e0) / (e1 - e0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn c3(c: [f32; 3], a: f32) -> Color {
    Color::new(c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, a)
}
fn hex(h: u32) -> Color {
    Color::from_hex(h)
}
fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}
fn mirror(s: &str) -> String {
    s.chars()
        .rev()
        .map(|c| match c {
            '(' => ')', ')' => '(', '<' => '>', '>' => '<', '{' => '}', '}' => '{',
            '[' => ']', ']' => '[', '/' => '\\', '\\' => '/', _ => c,
        })
        .collect()
}

/* ------------------------------------------------------------------ */
/* Arten, Futter, Namen                                                */
/* ------------------------------------------------------------------ */

struct Sp {
    id: &'static str,
    zone: u8,
    lines: &'static [&'static str],
    sz: f32,
    sp: (f32, f32),
    cols: &'static [u32],
    glow: f32,
    lure: Option<(usize, usize)>,
    /// Zeile mit dem Maul (für Fressen/Jagen)
    mouth: usize,
    /// Position des Maul-Zeichens (rechtsschauend); beim Fressen wird es zu '<' = Maul auf
    open: Option<(usize, usize)>,
    /// Jäger (Schwertfisch): jagt Kraken statt Futter
    hunter: bool,
}

const SPECIES: &[Sp] = &[
    Sp { id: "mini", zone: 0, lines: &["><>"], sz: 0.95, sp: (38., 58.), cols: &[0x5ef0ff, 0xffd96a, 0x5dff9c], glow: 1.0, lure: None, mouth: 0, open: Some((0, 2)), hunter: false },
    Sp { id: "pfeil", zone: 0, lines: &[">=>"], sz: 0.95, sp: (42., 62.), cols: &[0x5dff9c, 0x3fe0b8], glow: 1.0, lure: None, mouth: 0, open: Some((0, 2)), hunter: false },
    Sp { id: "koi", zone: 0, lines: &["><))°>"], sz: 1.0, sp: (30., 48.), cols: &[0xff9b4d, 0xff62c9, 0xffd96a], glow: 1.0, lure: None, mouth: 0, open: Some((0, 5)), hunter: false },
    Sp { id: "tropen", zone: 0, lines: &["><(((º>"], sz: 1.05, sp: (24., 40.), cols: &[0x5ef0ff, 0xb48cff, 0xffd96a, 0xff7272], glow: 1.0, lure: None, mouth: 0, open: Some((0, 6)), hunter: false },
    Sp { id: "makrele", zone: 1, lines: &["><((((°>"], sz: 1.2, sp: (24., 38.), cols: &[0x6f8dff, 0x9ab8ff, 0x5ef0ff], glow: 1.2, lure: None, mouth: 0, open: Some((0, 7)), hunter: false },
    Sp { id: "laterne", zone: 1, lines: &["><:::·°>"], sz: 1.25, sp: (26., 40.), cols: &[0x7cf9ff, 0x5effc4], glow: 1.6, lure: None, mouth: 0, open: Some((0, 7)), hunter: false },
    Sp { id: "angler", zone: 2, lines: &["      ,--. ", "      |   o", "><((((°>   "], sz: 1.9, sp: (12., 20.), cols: &[0xff5edb, 0x9d7bff], glow: 1.9, lure: Some((1, 10)), mouth: 2, open: Some((2, 7)), hunter: false },
    Sp { id: "viper", zone: 2, lines: &[">-~~~((((°>"], sz: 1.35, sp: (18., 30.), cols: &[0x7cf9ff, 0x5effc4], glow: 1.8, lure: None, mouth: 0, open: Some((0, 10)), hunter: false },
    Sp { id: "riese", zone: 2, lines: &["}>=(((((((°>"], sz: 1.5, sp: (14., 22.), cols: &[0x9d7bff, 0xff5edb, 0x6f8dff], glow: 2.1, lure: None, mouth: 0, open: Some((0, 11)), hunter: false },
    Sp { id: "schwert", zone: 2, lines: &[r"     _/\       ", r">=<(((((°>====-"], sz: 1.55, sp: (20., 30.), cols: &[0x8fb8ff, 0x5ef0ff, 0xc9d6ff], glow: 1.8, lure: None, mouth: 1, open: None, hunter: true },
];
const SWORD_NAMES: &[&str] = &["Säbel", "Zorro", "Klinge", "Degen", "Rapier", "Florett"];
const KRAKEN_NAMES: &[&str] = &["Kralle", "Tinte", "Okto", "Kalmar", "Armin", "Nautilus", "Saugi"];
const KRAKEN: [[&str; 5]; 3] = [
    [r"   /\   ", r"  (  )  ", r"  (oo)  ", r"  /||\  ", r" / || \ "],
    [r"   /\   ", r"  (  )  ", r"  (oo)  ", r"  ||||  ", r"  ||||  "],
    [r"   /\   ", r"  (  )  ", r"  (oo)  ", r" //||\\ ", r"(/ || \)"],
];

fn hash2(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(374_761_393) ^ b.wrapping_mul(668_265_263);
    x = (x ^ (x >> 13)).wrapping_mul(1_274_126_177);
    ((x ^ (x >> 16)) & 0xffff) as f32 / 65535.0
}

struct FoodType {
    name: &'static str,
    icon: &'static str,
    chars: &'static [&'static str],
    count: (usize, usize),
    sink: (f32, f32),
    cols: &'static [u32],
    wiggle: f32,
    spread: f32,
}

const FOODS: &[FoodType] = &[
    FoodType { name: "flocken", icon: "*·*", chars: &["*", "·", "*", "'"], count: (6, 10), sink: (14., 22.), cols: &[0xffd96a, 0xff9b4d, 0xffe9a8], wiggle: 12., spread: 1.0 },
    FoodType { name: "pellets", icon: "•o•", chars: &["•", "o", "•"], count: (3, 5), sink: (60., 80.), cols: &[0xd9a86a, 0xff9b4d], wiggle: 3., spread: 0.6 },
    FoodType { name: "garnele", icon: "~°", chars: &["~°"], count: (1, 3), sink: (22., 32.), cols: &[0xff8a8a, 0xffa6a0], wiggle: 30., spread: 1.2 },
    FoodType { name: "krill", icon: ",.,", chars: &[",", ".", "`", ","], count: (10, 15), sink: (8., 14.), cols: &[0xffb0c0, 0xffd0a0], wiggle: 20., spread: 2.2 },
];

const NAMES: [&[&str]; 3] = [
    &["Flossi", "Blubb", "Kiemchen", "Schuppi", "Wanda", "Bernd", "Goldie", "Sprotte", "Pünktchen", "Lotte", "Kalle", "Zisch",
      "Otto", "Mira", "Fritz", "Perle", "Krümel", "Hugo", "Ole", "Fips", "Smilla", "Juri", "Tilda", "Bibo"],
    &["Neon", "Luma", "Dämmer", "Silas", "Opal", "Indigo", "Saphir", "Nebel", "Kobalt", "Iris"],
    &["Lumen", "Nox", "Glimmer", "Funkel", "Abyss", "Tiefi", "Morla", "Orakel", "Umbra", "Zephyr"],
];
const CRAB_NAMES: &[&str] = &["Kurt", "Zwicki", "Scheri", "Knips", "Klacker"];
const JELLY_NAMES: &[&str] = &["Wabbel", "Glibber", "Medusa", "Qualli", "Schwabbel"];
const JELLY: [[&str; 4]; 2] = [[" .-. ", "(   )", " )|( ", " (|) "], [" .-. ", "(___)", " (|) ", " )|( "]];
const SUN: [&str; 3] = [" \\ | / ", "-- O --", " / | \\ "];
const CHOMP: &[&str] = &["*chomp*", "*crunch*", "gulp", "nom", "*mampf*", "*schmatz*"];
const SAND_CHARS: &[char] = &['.', '.', ',', ':', '`', ' ', '.', '\'', '.', '_'];

const WATER_DAY: [(f32, [f32; 3]); 5] = [(0., [20., 92., 138.]), (0.08, [12., 64., 104.]), (0.33, [5., 30., 58.]), (0.62, [1., 7., 16.]), (1., [0., 1., 3.])];
const WATER_NIGHT: [(f32, [f32; 3]); 5] = [(0., [6., 22., 42.]), (0.08, [4., 16., 31.]), (0.33, [2., 10., 20.]), (0.62, [1., 4., 10.]), (1., [0., 1., 3.])];

fn ramp(stops: &[(f32, [f32; 3]); 5], f: f32) -> [f32; 3] {
    for i in 1..stops.len() {
        if f <= stops[i].0 {
            let (fa, ca) = stops[i - 1];
            let (fb, cb) = stops[i];
            return mix3(ca, cb, (f - fa) / (fb - fa));
        }
    }
    stops[4].1
}

/* ------------------------------------------------------------------ */
/* Bewohner                                                            */
/* ------------------------------------------------------------------ */

struct Fish {
    id: u32, sp: usize, colhex: u32, k: f32, name: String,
    x: f32, y: f32, vx: f32, vy: f32, dir: f32, sx: f32, spd: f32,
    tx: f32, ty: f32, wt: f32, t: f32, full: f32, flash: f32, scare: f32, fx: f32, fy: f32, hold: bool,
    hunger: f32, hrate: f32, chew: f32, gulp: f32, gulp_cd: f32, mouth_open: bool, swim: f32,
    hunt: Option<u32>, hunt_t: f32, hunt_cd: f32, blub_cd: f32,
    /// bevorzugte Tiefe innerhalb der Zone (0 = oben, 1 = unten) -> Fische verteilen sich auf Schichten
    home: f32, dart: f32, dart_cd: f32,
    /// Wende (Sekunden Rest / Gesamtdauer), ob das Bild schon gespiegelt wurde, Steigung zur Blickrichtung, echte Geschwindigkeit
    turn: f32, turn_len: f32, flipped: bool, pitch: f32, speed: f32,
    /// Schwarm (0 = allein) und Platz hinter dem Anführer; Neugier auf den Mauszeiger
    school: u32, slot: (f32, f32), curious: f32, curious_cd: f32,
}
/// weiche, langsam treibende Farbschleier im Wasser
struct Fog { x: f32, y: f32, r: f32, v: f32, col: Color, ph: f32 }
struct Kraken { id: u32, name: String, x: f32, y: f32, vx: f32, vy: f32, t: f32, col: Color, jet: f32, jet_cd: f32, ink_cd: f32, hold: bool }
struct Ink { x: f32, y: f32, vx: f32, vy: f32, life: f32, r: f32 }

/// Große Tiefsee-Riesen, aus vielen kleinen Zeichen "gemalt" (Dichte-ASCII wie in den Videos)
#[derive(Clone, Copy, PartialEq)]
enum GiantKind { Octo, Jelly }
#[allow(dead_code)]
struct Giant { id: u32, kind: GiantKind, name: String, x: f32, y: f32, vx: f32, vy: f32, dir: f32, sx: f32, t: f32, swim: f32, tx: f32, ty: f32, wt: f32, hold: bool, scale: f32 }


fn lerp_col(a: u32, b: u32, t: f32) -> Color {
    let (a, b) = (hex(a), hex(b));
    let t = cl(t, 0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1.0)
}

/// Riesenkrake: runder Mantel oben, zwei Augen, acht wogende Fangarme mit Saugnäpfen.
/// Liefert (Dichte, Farbe, schwere Zeichen erlaubt).
fn octo_sample(x: f32, y: f32, swim: f32, t: f32) -> Option<(f32, Color, bool)> {
    let breathe = 1.0 + 0.04 * (t * 0.9).sin();
    // Augen
    for ex in [-0.2f32, 0.2] {
        let d = ((x - ex) / 0.11).powi(2) + ((y + 0.22) / 0.1).powi(2);
        if d < 1.0 {
            return Some(if d < 0.3 { (1.0, hex(0x201010), true) } else { (1.0, hex(0xffe9a0), true) });
        }
    }
    // Mantel (Kopf)
    let (mx, my) = (x / (0.42 * breathe), (y + 0.5) / (0.58 * breathe));
    let e = mx * mx + my * my;
    if e < 1.0 {
        let spot = hash2(((x + 2.0) * 14.0) as u32, ((y + 2.0) * 14.0) as u32) > 0.82;
        let sh = 1.0 - e * 0.5 + if y < -0.75 { 0.1 } else { 0.0 } - if spot { 0.35 } else { 0.0 };
        return Some((sh, lerp_col(0xff3d8a, 0xff7a3d, cl((y + 1.0) / 1.0, 0.0, 1.0)), true));
    }
    // Ansatz der Arme
    if (-0.05..0.12).contains(&y) && x.abs() < 0.4 - (y + 0.05) * 0.4 {
        return Some((0.8, hex(0xff5a5a), true));
    }
    // acht Fangarme
    if (0.0..1.62).contains(&y) {
        for k in 0..8 {
            let side = (k as f32 - 3.5) / 3.5;
            let len = 1.25 + 0.3 * ((k * 37 % 5) as f32 / 4.0);
            let tt = y / len;
            if tt > 1.0 { continue; }
            let xb = side * 0.3;
            let outer = side.abs();
            let px = xb + side * 0.55 * tt + side * outer * 0.45 * tt * tt
                + 0.16 * (tt * 4.0 - swim * 1.3 + k as f32 * 0.8).sin() * tt;
            let w = 0.11 * (1.0 - tt * 0.7);
            let dx = x - px;
            if dx.abs() < w {
                let sucker = (y * 26.0).sin() > 0.55 && dx * side < 0.0;
                if sucker { return Some((0.9, hex(0xffd8b0), false)); }
                return Some((0.75 - 0.3 * tt, lerp_col(0xff5a6a, 0xff9a5a, tt), tt < 0.3));
            }
        }
    }
    None
}

/// Riesenqualle: Schirm oben (rosa -> blau), Mundarme orange, zwei lange grüne Fangarme.
fn jelly_sample(x: f32, y: f32, t: f32, ph: f32) -> Option<(f32, Color, bool)> {
    let p = (t * 1.3).sin();
    let (dx, dy) = (1.0 + 0.07 * p, 1.0 - 0.07 * p);
    let (xx, yy) = (x / dx, (y + 0.15) / dy);
    if yy < 0.18 && yy > -0.8 && xx * xx + (yy / 0.75).powi(2) < 1.0 {
        let rr = (xx * xx + (yy / 0.75).powi(2)).sqrt();
        let ang = yy.atan2(xx);
        let ribs = if (ang * 8.0).sin() > 0.65 { 0.15 } else { 0.0 };
        let rim = if yy > 0.04 { 0.2 } else { 0.0 };
        return Some((0.45 + 0.4 * (1.0 - rr) + ribs + rim, lerp_col(0xff4fa0, 0x3d6bff, (x + 1.0) / 2.0), true));
    }
    for (side, x0) in [(-1.0f32, -0.88f32), (1.0, 0.88)] {
        if (0.1..1.75).contains(&y) {
            let tt = (y - 0.1) / 1.6;
            let px = x0 + side * 0.1 * tt + 0.13 * (tt * 3.5 - t * 1.2 + side + ph).sin() * tt;
            if (x - px).abs() < 0.065 { return Some((0.55 + 0.3 * (1.0 - tt), lerp_col(0x3dff6a, 0x2bd4a0, tt), false)); }
        }
    }
    if (0.15..0.95).contains(&y) {
        for k in 0..3 {
            let tt = (y - 0.15) / 0.8;
            let px = -0.25 + k as f32 * 0.25 + 0.09 * (y * 5.0 - t * 2.0 + k as f32).sin();
            if (x - px).abs() < 0.075 * (1.0 - tt * 0.5) { return Some((0.62 - 0.2 * tt, lerp_col(0xff8a3d, 0xffc060, tt), false)); }
        }
    }
    if (0.15..1.35).contains(&y) {
        for x0 in [-0.6f32, -0.35, 0.35, 0.6] {
            let px = x0 + 0.06 * (y * 4.0 - t * 1.5 + x0 * 5.0).sin();
            if (x - px).abs() < 0.03 { return Some((0.42, hex(0xff7ad0), false)); }
        }
    }
    None
}
struct Jelly { id: u32, zone: u8, col: Color, name: String, x: f32, y: f32, vy: f32, p: f32, per: f32, ph: f32, pulse: bool, hold: bool }
struct Crab { id: u32, beach: bool, name: String, x: f32, y: f32, vx: f32, wt: f32, t: f32, col: Color, hold: bool }
struct Food { x: f32, y: f32, vy: f32, w: f32, ch: &'static str, col: Color, settled: bool, life: f32, air: bool, sink: f32, wig: f32, splash: bool }
struct Bubble { x: f32, y: f32, vy: f32, vx: f32, w: f32, ch: &'static str, a: f32, age: f32, grow: bool }
struct Pop { s: String, x: f32, y: f32, col: Color, life: f32 }

/// Seltene Ereignisse: Fischschwarm, Delfinsprung, Wal, Vögel (Tag), Sternschnuppe (Nacht)
#[derive(Clone, Copy, PartialEq)]
enum EvKind { School, Dolphin, Whale, Birds, Star }
struct Event { kind: EvKind, x: f32, y: f32, vx: f32, vy: f32, t: f32, n: usize, seed: u32, dur: f32 }
struct Cloud { x: f32, y: f32, v: f32, k: usize }
/// ferne Fischschatten im Hintergrund (Parallaxe -> Raumtiefe)
struct BgFish { x: f32, y: f32, v: f32, k: usize, n: usize, seed: u32 }
/// Leuchtplankton, das Tiere im Dunkeln aufwirbeln
struct Spark { x: f32, y: f32, vx: f32, vy: f32, life: f32, col: Color }
/// große, unscharfe Schwebeteilchen ganz vorne (bewegen sich schneller als die Szene)
struct Mote { x: f32, y: f32, v: f32, ph: f32 }
const PARALLAX_BG: f32 = 0.55;
const PARALLAX_FG: f32 = 1.45;
const CLOUDS: [[&str; 3]; 2] = [
    [r"    .--.     ", r" .-(    ).   ", r"(___.__)__)  "],
    [r"   _  _      ", r" ( `   )_    ", r"(    )   `)  "],
];
const WHALE: [&str; 4] = [r"   .-----.__      ", r"  /         `-.   ", r" (  o          >=<", r"  `-.______.-'    "];
struct Dust { x: f32, y: f32, vx: f32, vy: f32, a: f32, ch: &'static str, tw: f32, ph: f32 }
struct Star { x: f32, y: f32, tw: f32, ph: f32, ch: &'static str }
struct Weed { x: f32, base: f32, n: usize, ph: f32, col: Color }
struct Worm { x: f32, n: usize, ph: f32, col: Color }

#[derive(Clone, Copy, PartialEq)]
enum PtrTarget { World, Tray(usize), Bar, Button(usize), Namer, Toggle }

struct Ptr { sx: f32, sy: f32, last_y: f32, last_t: f64, vy: f32, drag: bool, consumed: bool, t0: f64, target: PtrTarget }

struct Namer { id: u32, text: String, web: bool }

#[derive(Clone, Copy)]
enum Action { AddFish, Names, Mode, Fullscreen }

/* ------------------------------------------------------------------ */
/* App                                                                 */
/* ------------------------------------------------------------------ */

struct App {
    font: Font, adv: f32,
    w: f32, h: f32, fs: f32, d: f32, sky_h: f32, beach_w: f32, y_top: f32, y_shelf: f32, x0: f32, xd: f32,
    cam_y: f32, cam_v: f32, t: f32,
    mode_real: bool, p0: f32, phase: f32, sun_elev: f32, daylight: f32, dusk: f32, tz_off: f64,
    show_all: bool, hovered: Option<u32>, selected: Option<u32>, sel_t: f32,
    fish: Vec<Fish>, jellies: Vec<Jelly>, crabs: Vec<Crab>, bubbles: Vec<Bubble>, food: Vec<Food>, pops: Vec<Pop>,
    events: Vec<Event>, ev_cd: f32, clouds: Vec<Cloud>, bg_fish: Vec<BgFish>, sparks: Vec<Spark>, motes: Vec<Mote>,
    dust: Vec<Dust>, stars: Vec<Star>, weeds: Vec<Weed>, worms: Vec<Worm>, vents: Vec<f32>, sand: String,
    /// je Art: [rechts zu, rechts offen, links zu, links offen]
    art: Vec<[Vec<String>; 4]>, next_id: u32,
    krakens: Vec<Kraken>, inks: Vec<Ink>, kraken_respawn: Vec<f32>, tray_on: bool, giants: Vec<Giant>,
    food_sel: usize, ptr: Option<Ptr>, touch_mode: bool, idle: f32, idle_before: f32, hint_t: f32,
    namer: Option<Namer>, namer_cool: f32, fullscreen: bool, safe: [f32; 4], wide: bool,
    rt: [RenderTarget; 2], rt_w: u32, rt_h: u32,
    blur_mat: Material, add_mat: Material, bloom_mat: Material, blob_tex: Texture2D, vig_tex: Texture2D,
    fogs: Vec<Fog>, pointer: Option<(f32, f32)>, tour_v: f32, tour_dir: f32, last_mouse: (f32, f32),
    glow_pass: bool,
}

const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const BLUR_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
uniform vec2 dir;
void main() {
    vec3 c = texture2D(Texture, uv).rgb * 0.227027;
    c += texture2D(Texture, uv + dir * 1.3846).rgb * 0.3162162;
    c += texture2D(Texture, uv - dir * 1.3846).rgb * 0.3162162;
    c += texture2D(Texture, uv + dir * 3.2308).rgb * 0.0702703;
    c += texture2D(Texture, uv - dir * 3.2308).rgb * 0.0702703;
    gl_FragColor = vec4(c, 1.0);
}"#;

const ADD_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() {
    vec4 t = texture2D(Texture, uv);
    gl_FragColor = vec4(t.rgb * color.rgb * color.a, 0.0);
}"#;

const BLOOM_FRAG: &str = r#"#version 100
precision mediump float;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb * 1.7, 0.0);
}"#;

fn additive() -> PipelineParams {
    PipelineParams {
        color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One)),
        alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
        ..Default::default()
    }
}

fn make_rt(w: u32, h: u32) -> RenderTarget {
    // sample_count 0 = ohne MSAA-Auflösung, läuft so auch mit WebGL1 (ältere Handys)
    let rt = render_target_ex(w.max(1), h.max(1), RenderTargetParams { sample_count: 0, depth: false });
    rt.texture.set_filter(FilterMode::Linear);
    rt
}

fn rt_cam(rt: &RenderTarget, w: f32, h: f32) -> Camera2D {
    let mut c = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w, h));
    c.render_target = Some(rt.clone());
    c
}

impl App {
    fn new() -> App {
        let font = load_ttf_font_from_bytes(FONT_BYTES).expect("Schrift");
        let adv = measure_text("MMMMMMMMMM", Some(&font), BASE, 1.0).width / 10.0 / BASE as f32;

        let mut img = Image::gen_image_color(64, 64, Color::new(0., 0., 0., 0.));
        for y in 0..64 {
            for x in 0..64 {
                let dx = (x as f32 + 0.5) / 32.0 - 1.0;
                let dy = (y as f32 + 0.5) / 32.0 - 1.0;
                let r = (dx * dx + dy * dy).sqrt();
                let f = (1.0 - r).max(0.0);
                let f = f * f;
                img.set_pixel(x, y, Color::new(f, f, f, f));
            }
        }
        let blob_tex = Texture2D::from_image(&img);
        blob_tex.set_filter(FilterMode::Linear);

        // Randabdunklung (Vignette): in der Mitte durchsichtig, zu den Ecken hin dunkel
        let mut vimg = Image::gen_image_color(128, 128, Color::new(0., 0., 0., 0.));
        for y in 0..128 {
            for x in 0..128 {
                let (nx, ny) = ((x as f32 + 0.5) / 64.0 - 1.0, (y as f32 + 0.5) / 64.0 - 1.0);
                let rr = (nx * nx + ny * ny).sqrt();
                vimg.set_pixel(x, y, Color::new(0., 0., 0., smooth(0.62, 1.42, rr) * 0.62));
            }
        }
        let vig_tex = Texture2D::from_image(&vimg);
        vig_tex.set_filter(FilterMode::Linear);

        let blur_mat = load_material(
            ShaderSource::Glsl { vertex: VERT, fragment: BLUR_FRAG },
            MaterialParams { uniforms: vec![UniformDesc::new("dir", UniformType::Float2)], ..Default::default() },
        )
        .expect("blur shader");
        let add_mat = load_material(
            ShaderSource::Glsl { vertex: VERT, fragment: ADD_FRAG },
            MaterialParams { pipeline_params: additive(), ..Default::default() },
        )
        .expect("add shader");
        let bloom_mat = load_material(
            ShaderSource::Glsl { vertex: VERT, fragment: BLOOM_FRAG },
            MaterialParams { pipeline_params: additive(), ..Default::default() },
        )
        .expect("bloom shader");

        let art: Vec<[Vec<String>; 4]> = SPECIES.iter().map(|s| {
            let closed: Vec<String> = s.lines.iter().map(|l| l.to_string()).collect();
            let open: Vec<String> = closed.iter().enumerate().map(|(row, l)| match s.open {
                Some((r, c)) if r == row => l.chars().enumerate().map(|(i, ch)| if i == c { '<' } else { ch }).collect(),
                _ => l.clone(),
            }).collect();
            let lc = closed.iter().map(|l| mirror(l)).collect();
            let lo = open.iter().map(|l| mirror(l)).collect();
            [closed, open, lc, lo]
        }).collect();

        let mut app = App {
            font, adv,
            w: 0., h: 0., fs: 16., d: 2000., sky_h: 300., beach_w: 200., y_top: -100., y_shelf: 80., x0: 100., xd: 60.,
            cam_y: 0., cam_v: 0., t: 0.,
            mode_real: true, p0: 0.4, phase: 0.4, sun_elev: 0., daylight: 1., dusk: 0., tz_off: store::tz_offset_seconds(),
            show_all: false, hovered: None, selected: None, sel_t: 0.,
            fish: vec![], jellies: vec![], crabs: vec![], bubbles: vec![], food: vec![], pops: vec![],
            events: vec![], ev_cd: 6.0, clouds: vec![], bg_fish: vec![], sparks: vec![], motes: vec![],
            dust: vec![], stars: vec![], weeds: vec![], worms: vec![], vents: vec![], sand: String::new(),
            art, next_id: 1,
            krakens: vec![], inks: vec![], kraken_respawn: vec![], tray_on: false, giants: vec![],
            food_sel: 0, ptr: None, touch_mode: false, idle: 0., idle_before: 0., hint_t: 14.,
            namer: None, namer_cool: 0., fullscreen: false, safe: [0.0; 4], wide: false,
            rt: [make_rt(2, 2), make_rt(2, 2)], rt_w: 2, rt_h: 2,
            blur_mat, add_mat, bloom_mat, blob_tex, vig_tex,
            fogs: vec![], pointer: None, tour_v: 0., tour_dir: 1., last_mouse: (0., 0.),
            glow_pass: false,
        };
        app.layout();
        app.cam_y = app.min_cam();
        app.init_population();
        app
    }

    /* ---------- Geometrie ---------- */
    fn zr(&self, z: u8) -> (f32, f32) {
        match z {
            0 => (self.fs * 3.0, self.d * 0.2),
            1 => (self.d * 0.22, self.d * 0.55),
            _ => (self.d * 0.66, self.d - self.fs * 3.0),
        }
    }
    /// Strandprofil: flache Düne bis xd, dann Hang bis unter Wasser (beach_w, y_shelf)
    /// Eigenes Tiefenband je Art. Die großen Tiere bekommen jeweils eine eigene Schicht mit Abstand.
    fn fish_band(&self, sp: usize) -> (f32, f32) {
        let d = self.d;
        match SPECIES[sp].id {
            "schwert" => (d * 0.46, d * 0.52),
            "angler" => (d * 0.73, d * 0.78),
            "viper" | "riese" => (d * 0.70, d * 0.76),
            _ => self.zr(SPECIES[sp].zone),
        }
    }
    fn kraken_band(&self) -> (f32, f32) { (self.d * 0.56, self.d * 0.60) }
    /// Sichtbare Strandkontur: wie slope_y, aber an der Dünenkante weich gerundet (Softplus)
    fn beach_prof(&self, x: f32) -> f32 {
        let k = self.fs * 0.9;
        let d = (self.slope_y(x) - self.y_top).max(0.0);
        self.y_top + k * (1.0 + (d / k).exp()).ln() - k * std::f32::consts::LN_2
    }
    fn slope_y(&self, x: f32) -> f32 {
        if x <= self.xd { return self.y_top; }
        self.y_top + (self.y_shelf - self.y_top) * (x - self.xd) / (self.beach_w - self.xd)
    }
    fn beach_edge(&self, y: f32) -> f32 {
        if y < self.y_top { return 0.0; }
        if y <= self.y_shelf { return self.xd + (self.beach_w - self.xd) * (y - self.y_top) / (self.y_shelf - self.y_top); }
        let t = (y - self.y_shelf) / (self.fs * 7.0);
        if t < 1.0 { self.beach_w * (1.0 - t * t).sqrt() } else { 0.0 }
    }
    fn x_min_at(&self, y: f32) -> f32 {
        (self.w * 0.03).max(self.beach_edge(y) + self.fs * 1.5)
    }
    fn min_cam(&self) -> f32 { -self.sky_h }
    fn max_cam(&self) -> f32 { self.d + self.fs - self.h }
    fn clamp_cam(&mut self) -> bool {
        let c = cl(self.cam_y, self.min_cam(), self.max_cam());
        let hit = c != self.cam_y;
        self.cam_y = c;
        hit
    }
    fn visible(&self, y: f32, pad: f32) -> bool {
        y > self.cam_y - pad && y < self.cam_y + self.h + pad
    }
    fn dark_at(&self, y: f32) -> f32 {
        1.0 - self.daylight * cl(1.0 - y / (self.d * 0.33), 0.0, 1.0)
    }

    fn layout(&mut self) {
        let (old_d, had) = (self.d, self.w > 0.0);
        self.w = screen_width();
        self.h = screen_height();
        // Zwei Layouts: Hochformat (Handy) und Querformat (Laptop, Tablet quer, Fernseher am Pi)
        self.wide = self.w > self.h * 1.15;
        let fs = if self.wide { cl(self.h / 30.0, 13.0, 22.0) } else { cl(self.w.min(self.h) / 24.0, 13.0, 24.0) };
        self.fs = fs;
        self.sky_h = (self.h * 0.36).round();
        self.d = (self.h * 8.0).max(4800.0);
        self.beach_w = cl(self.w * 0.44, 190.0, 470.0);
        self.y_top = -self.sky_h * 0.25;
        self.y_shelf = fs * 3.2;
        self.xd = self.beach_w * 0.42;
        self.x0 = self.xd + (self.beach_w - self.xd) * (0.0 - self.y_top) / (self.y_shelf - self.y_top);

        if had && old_d > 0.0 {
            let r = self.d / old_d;
            for f in &mut self.fish { if f.y > 0.0 { f.y *= r; } }
            for j in &mut self.jellies { if j.y > 0.0 { j.y *= r; } }
            for p in &mut self.food { if p.y > 0.0 { p.y *= r; } }
            for b in &mut self.bubbles { if b.y > 0.0 { b.y *= r; } }
            if self.cam_y > 0.0 { self.cam_y *= r; }
        }

        self.sand = (0..700).map(|_| pick(SAND_CHARS)).collect();

        self.weeds.clear();
        let wn = (((self.beach_w - self.x0) / (fs * 1.8)).round() as usize).clamp(2, 6);
        for i in 0..wn {
            let x = self.x0 + fs * 1.5 + (self.beach_w - self.x0 - fs * 1.5) * (i as f32 + 0.5) / wn as f32;
            let base = self.slope_y(x) - fs * 0.2;
            let n = cl(((base - fs * 1.2) / (fs * 0.82)).round() + 1.0, 2.0, 7.0) as usize;
            let col = if rf(0., 1.) < 0.3 { hex(0x3fe0b8) } else { hex(0x5dff9c) };
            self.weeds.push(Weed { x, base, n, ph: rf(0., 6.28), col });
        }
        self.weeds.clear(); // kein Seegras mehr am Strand
        self.worms.clear();
        let wc = ((self.w / 170.0).round() as usize).max(3);
        for _ in 0..wc {
            self.worms.push(Worm { x: rf(self.w * 0.05, self.w * 0.95), n: ri(1, 4), ph: rf(0., 6.28), col: hex(pick(&[0xff5e8a, 0xff62c9, 0xffb35e])) });
        }
        self.vents = vec![rf(self.w * 0.25, self.w * 0.45), rf(self.w * 0.6, self.w * 0.85)];

        self.dust.clear();
        let dn = ((self.w * self.d / 15000.0) as usize).min(480);
        for _ in 0..dn {
            self.dust.push(Dust {
                x: rf(0., self.w), y: rf(0., self.d), vx: rf(-3., 3.), vy: rf(-1., 5.), a: rf(0.08, 0.3),
                ch: pick(&[".", "·", ":", "`", "'"]), tw: rf(0.4, 2.0), ph: rf(0., 6.28),
            });
        }
        // Hintergrund-Schatten: verteilt über die ganze Tiefe (in Parallaxe-Koordinaten)
        self.bg_fish.clear();
        for i in 0..14 {
            let y = rf(self.h * 0.1, self.d * PARALLAX_BG + self.h * 0.9);
            let n = if i % 3 == 0 { ri(4, 9) } else { 1 };
            self.bg_fish.push(BgFish { x: rf(0., self.w), y, v: rf(8., 20.) * if rf(0., 1.) < 0.5 { 1. } else { -1. }, k: ri(0, 3), n, seed: ri(1, 99999) as u32 });
        }
        self.motes.clear();
        for _ in 0..16 {
            self.motes.push(Mote { x: rf(0., self.w), y: rf(0., self.d * PARALLAX_FG), v: rf(-4., 4.), ph: rf(0., 6.28) });
        }
        self.fogs.clear();
        for _ in 0..((self.d / 650.0) as usize).clamp(8, 26) {
            let y = rf(self.d * 0.04, self.d * 0.96);
            let f = y / self.d;
            let col = if f < 0.3 { hex(0x2fb0d0) } else if f < 0.6 { hex(pick(&[0x4a62ff, 0x2f9bd6])) } else { hex(pick(&[0x8a4bff, 0x1fd6b0, 0xff4fa0])) };
            self.fogs.push(Fog { x: rf(0., self.w), y, r: rf(self.fs * 10., self.fs * 24.), v: rf(-5., 5.), col, ph: rf(0., 6.28) });
        }
        self.clouds.clear();
        for i in 0..3 {
            self.clouds.push(Cloud { x: rf(0., self.w), y: -self.sky_h * rf(0.55, 0.9), v: rf(4., 9.), k: i % 2 });
        }
        self.stars.clear();
        for _ in 0..70 {
            self.stars.push(Star { x: rf(0., self.w), y: rf(-self.sky_h + fs * 0.5, -fs * 1.2), tw: rf(0.5, 2.5), ph: rf(0., 6.28), ch: pick(&[".", "·", "*", "+"]) });
        }

        let dpi = screen_dpi_scale();
        let scale = (0.5 * dpi).min(960.0 / self.w.max(1.0)).max(0.25);
        let (rw, rh) = (((self.w * scale) as u32).max(2), ((self.h * scale) as u32).max(2));
        if rw != self.rt_w || rh != self.rt_h {
            self.rt = [make_rt(rw, rh), make_rt(rw, rh)];
            self.rt_w = rw;
            self.rt_h = rh;
        }
        let fb: Vec<(f32, f32)> = (0..SPECIES.len()).map(|i| self.fish_band(i)).collect();
        for f in &mut self.fish {
            let (a, b) = fb[f.sp];
            f.y = cl(f.y, a, b);
        }
        self.clamp_cam();
    }

    /* ---------- Bevölkerung & Speichern ---------- */
    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
    fn new_name(&self, list: &[&str]) -> String {
        let used: Vec<&str> = self.fish.iter().map(|f| f.name.as_str())
            .chain(self.crabs.iter().map(|c| c.name.as_str()))
            .chain(self.jellies.iter().map(|j| j.name.as_str()))
            .collect();
        let free: Vec<&&str> = list.iter().filter(|n| !used.contains(n)).collect();
        if !free.is_empty() {
            return free[ri(0, free.len())].to_string();
        }
        let base = pick(list);
        let mut i = 2;
        while used.contains(&format!("{base} {i}").as_str()) { i += 1; }
        format!("{base} {i}")
    }
    fn make_fish(&mut self, sp: usize, colhex: Option<u32>, k: Option<f32>, name: Option<String>, pos: Option<(f32, f32)>) {
        let s = &SPECIES[sp];
        let (za, zb) = self.fish_band(sp);
        let (x, y) = pos.unwrap_or_else(|| {
            let y = rf(za, zb);
            (rf(self.x_min_at(y) + self.fs * 3.0, self.w * 0.95), y)
        });
        let name = name.unwrap_or_else(|| self.new_name(if s.hunter { SWORD_NAMES } else { NAMES[s.zone as usize] }));
        let id = self.new_id();
        let spd0 = rf(s.sp.0, s.sp.1);
        self.fish.push(Fish {
            id, sp, colhex: colhex.unwrap_or_else(|| pick(s.cols)), k: k.unwrap_or_else(|| s.sz * rf(0.9, 1.15)), name,
            x, y, vx: 0., vy: 0., dir: if rf(0., 1.) < 0.5 { 1. } else { -1. }, sx: 1., spd: spd0,
            tx: x, ty: y, wt: 0., t: rf(0., 9.), full: rf(0., 2.), flash: 0., scare: 0., fx: 0., fy: 0., hold: false,
            hunger: rf(0.0, 0.75), hrate: 1.0 / rf(90.0, 200.0), chew: 0., gulp: 0., gulp_cd: rf(2., 9.), mouth_open: false, swim: rf(0., 6.),
            hunt: None, hunt_t: 0., hunt_cd: rf(8., 25.), blub_cd: rf(1., 6.),
            home: rf(0., 1.), dart: 0., dart_cd: rf(6., 18.),
            turn: 0., turn_len: 1., flipped: false, pitch: 0., speed: spd0 * 0.7,
            school: 0, slot: (0., 0.), curious: 0., curious_cd: rf(3., 12.),
        });
    }
    fn giant_u_scale(&self, scale: f32) -> f32 {
        let base = if self.wide { (self.h * 0.27).clamp(120.0, 300.0) } else { (self.w * 0.36).clamp(120.0, 260.0) };
        scale * base
    }
    fn giant_u(&self, g: &Giant) -> f32 { self.giant_u_scale(g.scale) }
    /// Wo sich ein Riese aufhalten darf: (x von, x bis, y von, y bis)
    fn giant_range(&self, kind: GiantKind, u: f32) -> (f32, f32, f32, f32) {
        let _ = u;
        let (octo_a, octo_b) = (self.d * 0.80, self.d * 0.84);
        let (jelly_a, jelly_b) = (self.d * 0.64, self.d * 0.68);
        let full = (u * 0.9, (self.w - u * 0.9).max(u * 0.9 + 1.0));
        if self.wide {
            // Querformat: nebeneinander – Krake links unten, Qualle rechts etwas darüber
            let mid = self.w * 0.5;
            match kind {
                GiantKind::Octo => (full.0, (mid - u * 0.6).max(full.0 + 1.0), octo_a, octo_b),
                GiantKind::Jelly => ((mid + u * 0.6).min(full.1 - 1.0), full.1, jelly_a, jelly_b),
            }
        } else {
            // Hochformat: übereinander mit viel Abstand
            match kind {
                GiantKind::Octo => (full.0, full.1, octo_a, octo_b),
                GiantKind::Jelly => (full.0, full.1, jelly_a, jelly_b),
            }
        }
    }
    fn make_giant(&mut self, kind: GiantKind, name: Option<String>) {
        let (za, zb) = self.zr(2);
        let name = name.unwrap_or_else(|| self.new_name(match kind {
            GiantKind::Octo => &["Krakula", "Okto", "Tentakel", "Saugnapf", "Abyssa"][..],
            GiantKind::Jelly => &["Medusa", "Lumina", "Schleier", "Nebula", "Seraphina"][..],
        }));
        let id = self.new_id();
        let u = self.giant_u_scale(match kind { GiantKind::Octo => 0.95, GiantKind::Jelly => 0.9 });
        let _ = (za, zb);
        let (gxa, gxb, gya, gyb) = self.giant_range(kind, u);
        let y = (gya + gyb) * 0.5;
        let x = rf(gxa, gxb);
        self.giants.push(Giant { id, kind, name, x, y, vx: 0., vy: 0., dir: if rf(0., 1.) < 0.5 { 1. } else { -1. }, sx: 1., t: rf(0., 9.),
            swim: rf(0., 6.), tx: x, ty: y, wt: 0., hold: false, scale: match kind { GiantKind::Octo => 0.95, GiantKind::Jelly => 0.9 } });
    }
    fn make_kraken(&mut self, name: Option<String>, from_bottom: bool) {
        let (za, zb) = self.kraken_band();
        let name = name.unwrap_or_else(|| self.new_name(KRAKEN_NAMES));
        let id = self.new_id();
        let y = if from_bottom { zb } else { rf(za, zb) };
        self.krakens.push(Kraken { id, name, x: rf(self.w * 0.15, self.w * 0.85), y, vx: 0., vy: 0., t: rf(0., 9.),
            col: hex(pick(&[0xff4d6d, 0xff7a3d, 0xff5edb])), jet: 0., jet_cd: rf(1., 4.), ink_cd: 0., hold: false });
    }

    fn init_population(&mut self) {
        let mut crab_names: Vec<String> = vec![];
        let mut jelly_names: Vec<String> = vec![];
        let mut kraken_names: Vec<String> = vec![];
        let mut giant_names: Vec<String> = vec![];
        if let Some(data) = store::load() {
            for line in data.lines() {
                let parts: Vec<&str> = line.split('|').collect();
                match parts.as_slice() {
                    ["F", sp, col, k, name] => {
                        if let Some(i) = SPECIES.iter().position(|s| s.id == *sp) {
                            let col = u32::from_str_radix(col, 16).ok();
                            let k = k.parse::<f32>().ok();
                            self.make_fish(i, col, k, Some(name.to_string()), None);
                        }
                    }
                    ["C", name] => crab_names.push(name.to_string()),
                    ["J", name] => jelly_names.push(name.to_string()),
                    ["K", name] => kraken_names.push(name.to_string()),
                    ["G", name] => giant_names.push(name.to_string()),
                    ["tray", v] => self.tray_on = *v == "1",
                    ["mode", m] => self.mode_real = *m == "echt",
                    ["names", v] => self.show_all = *v == "1",
                    _ => {}
                }
            }
        }
        // Obergrenzen (gilt auch für ältere Spielstände; Namen bleiben erhalten)
        let mut counts = [0usize; 4];
        self.fish.retain(|f| {
            let s = &SPECIES[f.sp];
            let (slot, cap) = if s.hunter { (3, 1) } else if s.zone == 2 { (2, if s.id == "angler" { 1 } else { 0 }) } else { (s.zone as usize, if s.zone == 0 { 5 } else { 1 }) };
            if s.zone == 2 && !s.hunter && s.id != "angler" { return false; }
            counts[slot] += 1;
            counts[slot] <= cap
        });
        let idx = |id: &str| SPECIES.iter().position(|s| s.id == id).unwrap();
        if self.fish.is_empty() {
            for id in ["mini", "pfeil", "mini", "koi", "tropen"] { self.make_fish(idx(id), None, None, None, None); }
            for _ in 0..1 { self.make_fish(pick(&[idx("makrele"), idx("laterne")]), None, None, None, None); }
        }
        let shallow = [idx("mini"), idx("pfeil"), idx("koi"), idx("tropen")];
        while self.fish.iter().filter(|f| SPECIES[f.sp].zone == 0).count() < 5 { self.make_fish(pick(&shallow), None, None, None, None); }
        for id in ["angler", "schwert"] {
            if !self.fish.iter().any(|f| SPECIES[f.sp].id == id) { self.make_fish(idx(id), None, None, None, None); }
        }
        // Fische gleichmäßig auf Schichten verteilen (oben bis unten), Reihenfolge leicht gemischt
        for z in 0..2u8 {
            let ids: Vec<usize> = (0..self.fish.len()).filter(|&i| SPECIES[self.fish[i].sp].zone == z && !SPECIES[self.fish[i].sp].hunter).collect();
            let n = ids.len().max(1) as f32;
            let (za, zb) = self.zr(z);
            for (k, &i) in ids.iter().enumerate() {
                let home = (k as f32 + 0.5) / n;
                let f = &mut self.fish[i];
                f.home = home;
                f.y = za + (zb - za) * home;
                f.ty = f.y;
            }
        }
        // Schwarm bilden: bis zu 3 kleine Fische schwimmen zusammen, der erste führt
        {
            let small: Vec<usize> = (0..self.fish.len()).filter(|&i| matches!(SPECIES[self.fish[i].sp].id, "mini" | "pfeil")).take(3).collect();
            if small.len() >= 2 {
                let (lx, ly, ldir, lhome) = { let l = &self.fish[small[0]]; (l.x, l.y, l.dir, l.home) };
                let fs = self.fs;
                for (k, &i) in small.iter().enumerate() {
                    let f = &mut self.fish[i];
                    f.school = 1;
                    f.home = lhome;
                    f.slot = if k == 0 { (0., 0.) } else { (k as f32 * fs * 2.6, if k == 1 { -fs * 1.3 } else { fs * 1.3 }) };
                    if k > 0 { f.dir = ldir; f.x = lx - ldir * f.slot.0; f.y = ly + f.slot.1; f.tx = f.x; f.ty = f.y; }
                }
            }
        }
        let kn = kraken_names.first().cloned();
        self.make_kraken(kn, false);
        let g0 = giant_names.first().cloned();
        let g1 = giant_names.get(1).cloned();
        self.make_giant(GiantKind::Octo, g0);
        self.make_giant(GiantKind::Jelly, g1);
        for (i, (z, col)) in [(1u8, 0xb48cff)].iter().enumerate() {
            let (za, zb) = self.zr(*z);
            let name = jelly_names.get(i).cloned().unwrap_or_else(|| self.new_name(JELLY_NAMES));
            let id = self.new_id();
            self.jellies.push(Jelly { id, zone: *z, col: hex(*col), name, x: rf(self.w * 0.3, self.w * 0.85), y: rf(za + self.fs * 2., zb - self.fs * 2.),
                vy: 0., p: rf(0., 3.), per: rf(2.6, 3.6), ph: rf(0., 6.28), pulse: false, hold: false });
        }
        for (i, beach) in [true, false].iter().enumerate() {
            let name = crab_names.get(i).cloned().unwrap_or_else(|| self.new_name(CRAB_NAMES));
            let id = self.new_id();
            let x = if *beach { rf(self.fs * 2., self.beach_w * 0.8) } else { rf(self.w * 0.2, self.w * 0.8) };
            self.crabs.push(Crab { id, beach: *beach, name, x, y: 0., vx: 0., wt: rf(0., 2.), t: 0.,
                col: if *beach { hex(0xff9b4d) } else { hex(0xff5e8a) }, hold: false });
        }
        self.save();
    }

    fn save(&self) {
        let clean = |s: &str| s.replace(['|', '\n', '\r'], " ");
        let mut out = String::from("v1\n");
        out += &format!("mode|{}\nnames|{}\ntray|{}\n", if self.mode_real { "echt" } else { "schnell" }, if self.show_all { 1 } else { 0 }, if self.tray_on { 1 } else { 0 });
        for k in &self.krakens { out += &format!("K|{}\n", clean(&k.name)); }
        for g in &self.giants { out += &format!("G|{}\n", clean(&g.name)); }
        for f in &self.fish {
            out += &format!("F|{}|{:06x}|{:.3}|{}\n", SPECIES[f.sp].id, f.colhex, f.k, clean(&f.name));
        }
        for c in &self.crabs { out += &format!("C|{}\n", clean(&c.name)); }
        for j in &self.jellies { out += &format!("J|{}\n", clean(&j.name)); }
        store::save(&out);
    }

    /* ---------- Kleinkram ---------- */
    fn bubble(&mut self, x: f32, y: f32, small: bool) {
        if self.bubbles.len() > 240 { return; }
        let ch = if small { pick(&[".", "°", "o"]) } else { pick(&["o", "o", "O", "°", "."]) };
        self.bubbles.push(Bubble { x, y, vy: rf(24., 46.) * (self.fs / 18.), vx: 0., w: rf(0., 6.28), ch, a: rf(0.5, 0.9), age: 0., grow: false });
    }
    /// Fisch blubbert: kleine Bläschen aus dem Maul, die beim Aufsteigen größer werden
    fn blub(&mut self, x: f32, y: f32, vx: f32) {
        let n = ri(2, 4);
        for i in 0..n {
            if self.bubbles.len() > 260 { return; }
            self.bubbles.push(Bubble { x: x + rf(-2., 2.), y: y - i as f32 * self.fs * 0.35, vy: rf(16., 26.) * (self.fs / 18.), vx: vx * 0.3,
                w: rf(0., 6.28), ch: ".", a: rf(0.6, 0.95), age: -(i as f32) * 0.12, grow: true });
        }
    }
    /// Texte im Meer sind abgeschaltet (ruhiger, natürlicher) – bleibt als Stelle für später.
    fn pop(&mut self, _s: String, _x: f32, _y: f32, _col: Option<Color>) {}

    /// Futter von oben: über der Wasseroberfläche abwerfen, sonst am oberen Bildrand.
    fn feed(&mut self, kind: usize, sx: f32) {
        let ft = &FOODS[kind];
        let fs = self.fs;
        let surface_on_screen = -self.cam_y > -fs && -self.cam_y < self.h;
        let (y0, air) = if surface_on_screen {
            let y = (self.cam_y + 110.0).min(-fs * 0.6).max(self.cam_y + fs);
            (y.min(-fs * 0.2), true)
        } else {
            ((fs * 0.4).max(self.cam_y + fs * 0.6), false)
        };
        let x = if air { sx } else { sx.max(self.beach_edge(y0) + fs) };
        let n = ri(ft.count.0, ft.count.1 + 1);
        for i in 0..n {
            self.food.push(Food {
                x: x + rf(-fs, fs) * ft.spread, y: y0 + rf(-fs * 0.3, fs * 0.3), vy: if air { rf(0., 40.) } else { rf(ft.sink.0, ft.sink.1) * fs / 18. },
                w: rf(0., 6.28), ch: pick(ft.chars), col: hex(pick(ft.cols)), settled: false, life: 0., air,
                sink: rf(ft.sink.0, ft.sink.1) * fs / 18., wig: ft.wiggle, splash: i == 0,
            });
        }
        while self.food.len() > 160 { self.food.remove(0); }
        self.hint_t = self.hint_t.min(0.0);
    }

    fn scare(&mut self, x: f32, y: f32) {
        let fs = self.fs;
        let fbands: Vec<(f32, f32)> = (0..SPECIES.len()).map(|i| self.fish_band(i)).collect();
        for f in &mut self.fish {
            if f.hold || ((f.x - x).powi(2) + (f.y - y).powi(2)).sqrt() > fs * 4.0 { continue; }
            let ang = (f.y - y).atan2(f.x - x);
            let (za, zb) = fbands[f.sp];
            f.scare = rf(0.5, 0.9);
            f.fx = f.x + ang.cos() * fs * 10.0;
            f.fy = cl(f.y + ang.sin() * fs * 6.0, za, zb);
        }
    }

    fn fish_box(&self, f: &Fish) -> (f32, f32, f32, f32) {
        let s = &SPECIES[f.sp];
        let size = self.fs * f.k;
        (f.x, f.y, s.lines[0].chars().count() as f32 * size * self.adv, s.lines.len() as f32 * size * 1.05)
    }
    fn ent_box(&self, id: u32) -> Option<(f32, f32, f32, f32)> {
        if let Some(f) = self.fish.iter().find(|f| f.id == id) { return Some(self.fish_box(f)); }
        if let Some(c) = self.crabs.iter().find(|c| c.id == id) { return Some((c.x, c.y, 7.0 * self.fs * 0.9 * self.adv, self.fs)); }
        if let Some(j) = self.jellies.iter().find(|j| j.id == id) {
            let s = self.fs * 0.9;
            return Some((j.x, j.y, 5.0 * s * self.adv, 4.0 * s * 1.05));
        }
        if let Some(k) = self.krakens.iter().find(|k| k.id == id) {
            let s = self.fs * 1.5;
            return Some((k.x, k.y, 8.0 * s * self.adv, 5.0 * s * 1.0));
        }
        if let Some(g) = self.giants.iter().find(|g| g.id == id) {
            let u = self.giant_u(g);
            return Some(match g.kind {
                GiantKind::Octo => (g.x, g.y + 0.3 * u * 0.9, 1.9 * u, 2.6 * u * 0.9),
                GiantKind::Jelly => (g.x, g.y + 0.4 * u * 0.9, 1.9 * u, 2.6 * u * 0.9),
            });
        }
        None
    }
    fn ent_name(&self, id: u32) -> Option<String> {
        self.fish.iter().find(|f| f.id == id).map(|f| f.name.clone())
            .or_else(|| self.crabs.iter().find(|c| c.id == id).map(|c| c.name.clone()))
            .or_else(|| self.jellies.iter().find(|j| j.id == id).map(|j| j.name.clone()))
            .or_else(|| self.krakens.iter().find(|k| k.id == id).map(|k| k.name.clone()))
            .or_else(|| self.giants.iter().find(|g| g.id == id).map(|g| g.name.clone()))
    }
    fn set_name(&mut self, id: u32, name: String) {
        if let Some(f) = self.fish.iter_mut().find(|f| f.id == id) { f.name = name; return; }
        if let Some(c) = self.crabs.iter_mut().find(|c| c.id == id) { c.name = name; return; }
        if let Some(j) = self.jellies.iter_mut().find(|j| j.id == id) { j.name = name; return; }
        if let Some(k) = self.krakens.iter_mut().find(|k| k.id == id) { k.name = name; return; }
        if let Some(g) = self.giants.iter_mut().find(|g| g.id == id) { g.name = name; }
    }
    fn set_hold(&mut self, id: u32, v: bool) {
        for f in &mut self.fish { if f.id == id { f.hold = v; } }
        for c in &mut self.crabs { if c.id == id { c.hold = v; } }
        for j in &mut self.jellies { if j.id == id { j.hold = v; } }
        for k in &mut self.krakens { if k.id == id { k.hold = v; } }
        for g in &mut self.giants { if g.id == id { g.hold = v; } }
    }
    fn all_ids(&self) -> Vec<u32> {
        self.fish.iter().map(|f| f.id).chain(self.crabs.iter().map(|c| c.id)).chain(self.jellies.iter().map(|j| j.id))
            .chain(self.krakens.iter().map(|k| k.id)).chain(self.giants.iter().map(|g| g.id)).collect()
    }
    fn in_giant(&self, x: f32, y: f32, pad: f32) -> bool {
        self.giants.iter().any(|g| {
            let (gx, gy, w, h) = self.ent_box(g.id).unwrap_or((0., 0., 0., 0.));
            (x - gx).abs() < w / 2.0 + pad && (y - gy).abs() < h / 2.0 + pad
        })
    }
    fn ink_burst(&mut self, x: f32, y: f32, n: usize) {
        for _ in 0..n {
            let a = rf(0., std::f32::consts::TAU);
            let s = rf(10., 60.) * self.fs / 18.;
            self.inks.push(Ink { x: x + rf(-6., 6.), y: y + rf(-6., 6.), vx: a.cos() * s, vy: a.sin() * s, life: 0., r: rf(0.9, 1.6) });
        }
        while self.inks.len() > 120 { self.inks.remove(0); }
    }
    fn hit(&self, sx: f32, sy: f32) -> Option<u32> {
        let (wx, wy) = (sx, sy + self.cam_y);
        let pad = (self.fs * 0.5).max(10.0);
        let mut best = None;
        let mut bd = f32::MAX;
        for id in self.all_ids() {
            if let Some((x, y, w, h)) = self.ent_box(id) {
                if (wx - x).abs() < w / 2.0 + pad && (wy - y).abs() < h / 2.0 + pad {
                    let d = ((wx - x).powi(2) + (wy - y).powi(2)).sqrt();
                    if d < bd { bd = d; best = Some(id); }
                }
            }
        }
        best
    }

    /* ---------- Zeit ---------- */
    fn update_time(&mut self) {
        if self.mode_real {
            let secs = miniquad::date::now() + self.tz_off;
            self.phase = (secs.rem_euclid(86400.0) / 86400.0) as f32;
        } else {
            self.phase = (self.p0 + self.t / 240.0).rem_euclid(1.0);
        }
        self.sun_elev = -(self.phase * std::f32::consts::TAU).cos();
        self.daylight = smooth(-0.12, 0.3, self.sun_elev);
        self.dusk = (-((self.sun_elev - 0.02) / 0.16).powi(2)).exp();
    }

    /* ---------- Simulation ---------- */
    fn update(&mut self, dt: f32) {
        self.update_time();
        let fs = self.fs;
        let sc = fs / 18.0;
        let t = self.t;
        let dragging = self.ptr.as_ref().map(|p| p.drag && p.target == PtrTarget::World).unwrap_or(false);
        if !dragging && self.cam_v.abs() > 1.0 {
            self.cam_y += self.cam_v * dt;
            self.cam_v *= (-dt * 3.2).exp();
            if self.clamp_cam() { self.cam_v = 0.0; }
        }
        // Leerlauf: nach 60 s ohne Eingabe gleitet die Kamera langsam durchs ganze Meer (wie ein Aquarium-Display)
        if self.idle > 60.0 && self.ptr.is_none() && self.namer.is_none() {
            self.tour_v = (self.tour_v + dt * 0.25).min(1.0);
            let (lo, hi) = (self.min_cam(), self.max_cam());
            let to_end = if self.tour_dir > 0.0 { hi - self.cam_y } else { self.cam_y - lo };
            let v = 42.0 * (self.fs / 18.0) * self.tour_v * cl(to_end / 450.0, 0.15, 1.0);
            self.cam_v = 0.0;
            self.cam_y += self.tour_dir * v * dt;
            if to_end < 2.0 { self.tour_dir = -self.tour_dir; }
            self.clamp_cam();
        } else {
            self.tour_v = 0.0;
        }
        self.sel_t = (self.sel_t - dt).max(0.0);
        self.namer_cool = (self.namer_cool - dt).max(0.0);
        self.hint_t -= dt;
        self.idle += dt;

        // Futter
        let mut splashes: Vec<f32> = vec![];
        let mut i = 0;
        while i < self.food.len() {
            let (be, bottom) = { let p = &self.food[i]; (self.beach_edge(p.y), self.d - fs * 0.9) };
            let p = &mut self.food[i];
            let mut remove = false;
            if p.air {
                p.vy += 900.0 * dt;
                p.y += p.vy * dt;
                if p.y > self.y_top && p.x < be { p.air = false; p.settled = true; }
                else if p.y >= 0.0 {
                    p.air = false;
                    p.vy = p.sink;
                    if p.splash { splashes.push(p.x); }
                }
            } else if !p.settled {
                p.y += p.vy * dt;
                p.x += (t * 2.0 + p.w).sin() * p.wig * sc * dt;
                if p.y >= bottom { p.y = bottom; p.settled = true; }
                else if p.y > 0.0 && p.x < be { p.settled = true; }
            } else {
                p.life += dt;
                if p.life > 18.0 { remove = true; }
            }
            if remove { self.food.remove(i); } else { i += 1; }
        }
        for x in splashes {
            for _ in 0..4 { self.bubble(x + rf(-fs, fs), fs * 0.8, true); }
        }

        // Fische (mit Hunger: nur hungrige Fische in der Nähe kommen zum Futter)
        let zones: Vec<(f32, f32)> = (0..3).map(|z| self.zr(z)).collect();
        let fbands: Vec<(f32, f32)> = (0..SPECIES.len()).map(|i| self.fish_band(i)).collect();
        let kpos: Vec<(u32, f32, f32)> = self.krakens.iter().map(|k| (k.id, k.x, k.y)).collect();
        let mut eaten: Vec<usize> = vec![];
        let mut new_pops: Vec<(String, f32, f32, Option<Color>)> = vec![];
        let mut new_bubbles: Vec<(f32, f32)> = vec![];
        let mut caught: Vec<(u32, bool, f32, f32)> = vec![];
        let mut hunters_now: Vec<(usize, f32, f32)> = vec![];
        let mut blubs: Vec<(f32, f32, f32)> = vec![];
        let pointer = self.pointer;
        // Anführer je Schwarm: (Schwarm, Index, x, y, Blickrichtung)
        let mut leaders: Vec<(u32, usize, f32, f32, f32)> = vec![];
        for (i, f) in self.fish.iter().enumerate() {
            if f.school != 0 && !leaders.iter().any(|l| l.0 == f.school) { leaders.push((f.school, i, f.x, f.y, f.dir)); }
        }
        let daylight = self.daylight;
        for fi in 0..self.fish.len() {
            let s = &SPECIES[self.fish[fi].sp];
            let size = fs * self.fish[fi].k;
            let w_ = s.lines[0].chars().count() as f32 * size * self.adv;
            let n = s.lines.len() as f32;
            let lh = size * 1.05;
            let mouth_off = (s.mouth as f32 - (n - 1.0) / 2.0) * lh;
            let (za, zb) = fbands[self.fish[fi].sp];
            {
                let f = &mut self.fish[fi];
                f.t += dt;
                f.flash = (f.flash - dt * 2.0).max(0.0);
                f.full = (f.full - dt).max(0.0);
                if f.turn <= 0.0 { f.sx += (1.0 - f.sx) * (dt * 6.0).min(1.0); }
                f.hunger = (f.hunger + dt * f.hrate).min(1.0);
                f.chew = (f.chew - dt).max(0.0);
                f.gulp = (f.gulp - dt).max(0.0);
                f.gulp_cd -= dt;
                if f.gulp_cd <= 0.0 { f.gulp = 0.22; f.gulp_cd = rf(4.0, 11.0); }
                let speed = (f.vx * f.vx + f.vy * f.vy).sqrt() / (f.spd * sc).max(1.0);
                f.swim += dt * (4.0 + 5.0 * speed.min(2.5));
                if f.hold {
                    let damp = 0.03f32.powf(dt);
                    f.vx *= damp; f.vy *= damp;
                    f.x += f.vx * dt; f.y += f.vy * dt;
                    f.mouth_open = false;
                    continue;
                }
            }
            let (fx, fy, fdir, fscare, fhunger) = { let f = &self.fish[fi]; (f.x, f.y, f.dir, f.scare, f.hunger) };
            let hx = fx + fdir * w_ * 0.47;
            let hy = fy + mouth_off;
            let mut tgt: Option<usize> = None;
            let (mut tx, mut ty, mut mul) = (0.0, 0.0, 1.0);
            let mut hunting = false;

            if s.hunter {
                let f = &mut self.fish[fi];
                f.hunt_cd -= dt;
                if let Some(kid) = f.hunt {
                    f.hunt_t += dt;
                    match kpos.iter().find(|k| k.0 == kid) {
                        Some(&(_, kx, ky)) if f.hunt_t < 30.0 => {
                            tx = kx; ty = ky; mul = 3.0; hunting = true;
                            if ((kx - hx).powi(2) + (ky - hy).powi(2)).sqrt() < fs * 1.5 {
                                caught.push((kid, rf(0., 1.) < 0.35, kx, ky));
                                f.hunt = None; f.hunt_cd = rf(35.0, 70.0); f.flash = 1.0;
                            }
                        }
                        _ => { f.hunt = None; f.hunt_cd = rf(20.0, 40.0); }
                    }
                } else if f.hunt_cd <= 0.0 {
                    let near = kpos.iter().filter(|k| (k.1 - fx).abs() < self.w * 0.9 && (k.2 - fy).abs() < self.h * 2.2)
                        .min_by(|a, b| ((a.1 - fx).powi(2) + (a.2 - fy).powi(2)).partial_cmp(&((b.1 - fx).powi(2) + (b.2 - fy).powi(2))).unwrap());
                    if let Some(&(kid, _, _)) = near {
                        f.hunt = Some(kid); f.hunt_t = 0.0;
                    } else { f.hunt_cd = rf(6.0, 12.0); }
                }
                if hunting { hunters_now.push((fi, fx, fy)); }
            }

            if !hunting && fscare > 0.0 {
                let f = &mut self.fish[fi];
                f.scare -= dt;
                tx = f.fx; ty = f.fy; mul = 2.4;
            } else if !hunting && !s.hunter && fhunger > 0.62 && !self.food.is_empty() {
                let mut best = f32::MAX;
                for (pi, p) in self.food.iter().enumerate() {
                    if p.air || eaten.contains(&pi) || p.y < za - fs * 3.0 || p.y > zb + fs * 3.0 { continue; }
                    if (p.x - fx).abs() > fs * 14.0 || (p.y - fy).abs() > fs * 10.0 { continue; }
                    let dd = (p.x - hx).powi(2) + (p.y - hy).powi(2);
                    if dd < best { best = dd; tgt = Some(pi); }
                }
                if let Some(pi) = tgt { tx = self.food[pi].x; ty = self.food[pi].y; mul = 1.5; }
            }
            if tgt.is_none() && !hunting && fscare <= 0.0 {
                let need_new = { let f = &self.fish[fi]; f.wt - dt <= 0.0 || ((f.tx - f.x).powi(2) + (f.ty - f.y).powi(2)).sqrt() < 30.0 };
                if need_new {
                    let (mut nx, mut ny) = (0.0, 0.0);
                    let n_layer = if s.zone == 0 { 5.0 } else { 2.0 };
                    let band = (zb - za) / n_layer * 0.75;
                    let center = za + (zb - za) * self.fish[fi].home;
                    let (cur_x, cur_y, cur_dir) = { let f = &self.fish[fi]; (f.x, f.y, f.dir) };
                    for _ in 0..8 {
                        ny = if s.zone < 2 { cl(cur_y + rf(-fs * 7.0, fs * 7.0), (center - band).max(za), (center + band).min(zb)) } else { rf(za, zb) };
                        let (lo_x, hi_x) = (self.x_min_at(ny) + w_ * 0.5, self.w * 0.95);
                        // meist geradeaus weiterschwimmen statt dauernd umzukehren
                        let ahead = rf(0., 1.) < 0.75;
                        let (a, b) = if (cur_dir > 0.0) == ahead { (cur_x + fs * 6.0, hi_x) } else { (lo_x, cur_x - fs * 6.0) };
                        nx = if a < b { rf(a, b) } else { rf(lo_x, hi_x) };
                        if s.zone < 2 || !self.in_giant(nx, ny, w_ * 0.6) { break; }
                    }
                    let f = &mut self.fish[fi];
                    f.ty = ny; f.tx = nx; f.wt = rf(5.0, 11.0);
                } else {
                    self.fish[fi].wt -= dt;
                }
                tx = self.fish[fi].tx; ty = self.fish[fi].ty;
                // Schwarm: Mitglieder halten ihren Platz hinter dem Anführer
                let (sch, slot) = { let f = &self.fish[fi]; (f.school, f.slot) };
                if sch != 0 {
                    if let Some(&(_, li, lx, ly, ld)) = leaders.iter().find(|l| l.0 == sch) {
                        if li != fi {
                            tx = lx - ld * slot.0; ty = ly + slot.1;
                            let gap = ((tx - fx).powi(2) + (ty - fy).powi(2)).sqrt();
                            mul *= 1.0 + cl((gap - fs * 3.0) / (fs * 9.0), 0.0, 1.0);
                        }
                    }
                }
                // Neugier: ab und zu schaut ein Fisch nach dem Mauszeiger
                if s.zone < 2 && !s.hunter {
                    let f = &mut self.fish[fi];
                    f.curious_cd -= dt;
                    if f.curious > 0.0 {
                        f.curious -= dt;
                        if f.curious <= 0.0 { f.curious_cd = rf(12., 26.); }
                    } else if f.curious_cd <= 0.0 {
                        match pointer {
                            Some((px, py)) if ((px - f.x).powi(2) + (py - f.y).powi(2)).sqrt() < fs * 18.0 && py > za - fs * 3.0 && py < zb + fs * 3.0 => { f.curious = rf(3.5, 7.0); }
                            _ => { f.curious_cd = rf(1.5, 3.0); }
                        }
                    }
                    if f.curious > 0.0 {
                        if let Some((px, py)) = pointer { tx = px; ty = cl(py, za, zb); mul *= 0.8; }
                    }
                }
            }
            {
                let f = &mut self.fish[fi];
                f.dart = (f.dart - dt).max(0.0);
                f.dart_cd -= dt;
                if f.dart_cd <= 0.0 && !s.hunter && tgt.is_none() && fscare <= 0.0 {
                    f.dart = 0.7; f.dart_cd = rf(9.0, 22.0); f.wt = 0.0;
                }
                if f.dart > 0.0 { mul *= 1.0 + 1.6 * (f.dart / 0.7); }
            }
            let aim = tgt.is_some() || hunting;
            let (ox, oy) = if aim { (hx, hy) } else { (fx, fy) };
            let (dx, dy) = (tx - ox, ty - oy);
            let dist = (dx * dx + dy * dy).sqrt().max(0.001);
            let chasing = aim || fscare > 0.0;
            let spd = self.fish[fi].spd * sc * mul * if chasing { 1.0 } else { cl(dist / 90.0, 0.2, 1.0) };
            let (lo, hi) = if hunting {
                (self.d * 0.44, self.d * 0.63) // bei der Jagd darf der Schwertfisch bis zum Kraken
            } else {
                ((fs * 1.5).max(if tgt.is_some() { za - fs * 3.0 } else { za }), if tgt.is_some() { (zb + fs * 3.0).min(self.d - fs) } else { zb })
            };
            {
                let f = &mut self.fish[fi];
                // Liegt das Ziel deutlich hinter dem Fisch, macht er eine richtige Wende (nicht rückwärts schwimmen)
                let behind = dx * f.dir < -(w_ * 0.45).max(fs * 1.5) && dist > fs * 2.0;
                if f.turn <= 0.0 && behind {
                    f.turn_len = if chasing { 0.3 } else { 0.75 };
                    f.turn = f.turn_len;
                    f.flipped = false;
                }
                let mut target_speed = spd;
                if f.turn > 0.0 {
                    f.turn -= dt;
                    let p = cl(1.0 - f.turn / f.turn_len, 0.0, 1.0);
                    // beim Wenden dreht sich der Fisch weg: Breite schrumpft auf fast 0, wird gespiegelt, wächst wieder
                    f.sx = (std::f32::consts::PI * p).cos().abs().max(0.12);
                    if !f.flipped && p >= 0.5 { f.dir = -f.dir; f.flipped = true; }
                    target_speed = spd * 0.4;
                    if f.turn <= 0.0 { f.sx = 1.0; f.pitch *= 0.3; }
                } else {
                    // Steigung relativ zur Blickrichtung: vorwärts schwimmen, nur sanft hoch/runter
                    let rel = dy.atan2((dx * f.dir).max(fs * 0.5));
                    let max_p = if hunting { 1.3 } else if chasing { 0.9 } else { 0.42 };
                    let want = cl(rel, -max_p, max_p);
                    let rate = if chasing { 3.0 } else { 1.1 };
                    f.pitch += cl(want - f.pitch, -rate * dt, rate * dt);
                }
                // Stoßweises Schwimmen: antreiben, dann gleiten – und nachts ruhiger
                let burst = 0.72 + 0.5 * (0.5 + 0.5 * (f.swim * 0.5).sin()).powi(2);
                let act = if s.zone < 2 && !chasing { 0.6 + 0.4 * daylight } else { 1.0 };
                target_speed *= burst * act;
                f.speed += (target_speed - f.speed) * (dt * 2.6).min(1.0);
                f.vx = f.dir * f.speed * f.pitch.cos();
                f.vy = f.speed * f.pitch.sin();
                f.x += f.vx * dt;
                f.y = cl(f.y + f.vy * dt, lo, hi);
            }
            let left_bound = (self.beach_edge(self.fish[fi].y) + w_ * 0.5).max(-w_ * 0.3);
            let f = &mut self.fish[fi];
            f.x = cl(f.x, left_bound, self.w + w_ * 0.3);

            let mut near_food = false;
            if let Some(pi) = tgt {
                let hx = f.x + f.dir * w_ * 0.47;
                let hy = f.y + mouth_off;
                let p = &self.food[pi];
                let d = ((p.x - hx).powi(2) + (p.y - hy).powi(2)).sqrt();
                near_food = d < size * 3.2;
                if d < size * if s.zone == 2 { 1.2 } else { 0.85 } {
                    eaten.push(pi);
                    f.hunger = (f.hunger - rf(0.35, 0.6)).max(0.0);
                    f.full = rf(0.4, 1.0);
                    f.flash = 1.0;
                    f.chew = 0.5;
                    if rf(0., 1.) < 0.15 { new_pops.push((pick(CHOMP).to_string(), p.x, p.y - size, None)); }
                    if rf(0., 1.) < 0.5 { new_bubbles.push((hx, hy - size * 0.3)); }
                }
            }
            // Maul: offen kurz vor dem Biss, beim Kauen auf/zu, ab und zu ein "Schnapper" beim Atmen
            f.mouth_open = near_food || (f.chew > 0.0 && ((f.chew * 12.0) as i32) % 2 == 0) || f.gulp > 0.0 || hunting && f.hunt_t > 0.0 && f.hunt_t % 0.5 < 0.25;
            if s.zone < 2 {
                f.blub_cd -= dt;
                if f.blub_cd <= 0.0 { f.blub_cd = rf(2.5, 7.0); f.gulp = 0.3; blubs.push((f.x + f.dir * w_ * 0.52, f.y + mouth_off - size * 0.2, f.vx)); }
            } else if rf(0., 1.) < dt * 0.04 { new_bubbles.push((f.x + f.dir * w_ * 0.5, f.y - size * 0.3)); }
        }
        eaten.sort_unstable();
        eaten.dedup();
        for pi in eaten.into_iter().rev() { self.food.remove(pi); }
        for (s, x, y, c) in new_pops { self.pop(s, x, y, c); }
        for (x, y) in new_bubbles { self.bubble(x, y, true); }
        for (x, y, vx) in blubs { self.blub(x, y, vx); }

        // Jagende Schwertfische scheuchen kleine Fische auf
        for (hi_, hx_, hy_) in hunters_now {
            for (fi, f) in self.fish.iter_mut().enumerate() {
                if fi == hi_ || SPECIES[f.sp].hunter || f.hold || f.scare > 0.0 { continue; }
                if ((f.x - hx_).powi(2) + (f.y - hy_).powi(2)).sqrt() < fs * 5.0 {
                    let ang = (f.y - hy_).atan2(f.x - hx_);
                    let (za, zb) = fbands[f.sp];
                    f.scare = rf(0.6, 1.0);
                    f.fx = f.x + ang.cos() * fs * 10.0;
                    f.fy = cl(f.y + ang.sin() * fs * 6.0, za, zb);
                }
            }
        }

        // Gefangen oder entkommen?
        for (kid, kill, x, y) in caught {
            if kill {
                if let Some(i) = self.krakens.iter().position(|k| k.id == kid) {
                    let k = self.krakens.remove(i);
                    self.pop(format!("*schnapp* {}", k.name), x, y - fs, Some(hex(0xffb0b0)));
                    self.ink_burst(x, y, 10);
                    self.kraken_respawn.push(rf(40.0, 70.0));
                    if self.hovered == Some(kid) { self.hovered = None; }
                    if self.selected == Some(kid) { self.selected = None; }
                    self.save();
                }
            } else if let Some(k) = self.krakens.iter_mut().find(|k| k.id == kid) {
                let a = rf(0., std::f32::consts::TAU);
                k.vx = a.cos() * 220.0 * sc; k.vy = a.sin() * 220.0 * sc; k.jet = 0.5; k.ink_cd = 3.0;
                self.ink_burst(x, y, 16);
            }
        }

        // Kraken: treiben, stoßen sich ab, fliehen mit Tinte
        let hunters: Vec<(Option<u32>, f32, f32)> = self.fish.iter().filter(|f| SPECIES[f.sp].hunter).map(|f| (f.hunt, f.x, f.y)).collect();
        let gboxes: Vec<(f32, f32, f32, f32)> = self.giants.iter().filter_map(|g| self.ent_box(g.id)).collect();
        let (za2, zb2) = self.kraken_band();
        let mut inks: Vec<(f32, f32)> = vec![];
        let w = self.w;
        for k in &mut self.krakens {
            k.t += dt; k.ink_cd -= dt; k.jet_cd -= dt; k.jet -= dt;
            if k.hold { k.vx *= 0.05f32.powf(dt); k.vy *= 0.05f32.powf(dt); continue; }
            let danger = hunters.iter().find(|h| h.0 == Some(k.id) && ((h.1 - k.x).powi(2) + (h.2 - k.y).powi(2)).sqrt() < fs * 13.0);
            if let Some(&(_, hx_, hy_)) = danger {
                if k.ink_cd <= 0.0 {
                    let a = (k.y - hy_).atan2(k.x - hx_) + rf(-0.6, 0.6);
                    let s = rf(170.0, 230.0) * sc;
                    k.vx = a.cos() * s; k.vy = a.sin() * s; k.jet = 0.5; k.ink_cd = rf(2.5, 4.0);
                    inks.push((k.x, k.y));
                }
            } else if let Some(&(gx, gy, _, _)) = gboxes.iter().find(|b| (k.x - b.0).abs() < b.2 / 2.0 + fs * 2.0 && (k.y - b.1).abs() < b.3 / 2.0 + fs * 2.0) {
                if k.jet_cd <= 0.0 {
                    let a = (k.y - gy).atan2(k.x - gx);
                    k.vx = a.cos() * 70.0 * sc; k.vy = a.sin() * 70.0 * sc; k.jet = 0.45; k.jet_cd = rf(1.5, 3.0);
                }
            } else if k.jet_cd <= 0.0 {
                k.vx = rf(-1.0, 1.0) * 50.0 * sc;
                k.vy = rf(-1.0, 0.3) * 50.0 * sc;
                k.jet = 0.45; k.jet_cd = rf(3.0, 7.0);
            }
            let drag = (-dt * 1.4).exp();
            k.vx *= drag; k.vy = k.vy * drag + 8.0 * sc * dt;
            k.x += k.vx * dt; k.y += k.vy * dt;
            if k.x < fs * 3.0 || k.x > w - fs * 3.0 { k.vx = -k.vx; k.x = cl(k.x, fs * 3.0, w - fs * 3.0); }
            if k.y < za2 || k.y > zb2 { k.vy = -k.vy * 0.5; k.y = cl(k.y, za2, zb2); }
        }
        for (x, y) in inks { self.ink_burst(x, y, 14); }

        // Riesen: langsam und gemächlich
        for gi in 0..self.giants.len() {
            let u = self.giant_u(&self.giants[gi]);
            let kind = self.giants[gi].kind;
            let (xa, xb, gya, gyb) = self.giant_range(kind, u);
            let g = &mut self.giants[gi];
            g.t += dt;
            if g.hold { g.vx *= 0.05f32.powf(dt); g.vy *= 0.05f32.powf(dt); continue; }
            match g.kind {
                GiantKind::Octo => {
                    g.wt -= dt;
                    if g.wt <= 0.0 { g.tx = rf(xa, xb); g.wt = rf(14.0, 28.0); }
                    let dx = g.tx - g.x;
                    let sp = if dx.abs() > 20.0 { 10.0 * sc * dx.signum() } else { 0.0 };
                    g.vx += (sp - g.vx) * (dt * 0.6).min(1.0);
                    g.x += g.vx * dt;
                    g.y = gya + (gyb - gya) * (0.5 + 0.5 * (g.t * 0.06 + g.id as f32).sin()) + (g.t * 0.9).sin() * u * 0.03;
                    g.swim += dt * (0.7 + g.vx.abs() / (10.0 * sc));
                }
                GiantKind::Jelly => {
                    let (ya, yb) = (gya, gyb.max(gya + 1.0));
                    let rising = (g.t * 1.3).cos() > 0.3;
                    let target = if rising { -14.0 * sc } else { 5.0 * sc };
                    g.vy += (target - g.vy) * (dt * 1.5).min(1.0);
                    g.y = cl(g.y + g.vy * dt, ya, yb);
                    g.x += (g.t * 0.12 + g.swim).sin() * 8.0 * sc * dt;
                }
            }
            g.x = cl(g.x, xa, xb);
            if g.kind == GiantKind::Octo { let _ = gyb; }
        }
        for i in (0..self.kraken_respawn.len()).rev() {
            self.kraken_respawn[i] -= dt;
            if self.kraken_respawn[i] <= 0.0 {
                self.kraken_respawn.remove(i);
                self.make_kraken(None, true);
                let k = self.krakens.last().unwrap();
                let (s, x, y) = (format!("neu: {}", k.name), k.x, k.y - fs * 2.0);
                self.pop(s, x, y, Some(hex(0xffb0c8)));
                self.save();
            }
        }
        for ink in &mut self.inks {
            ink.life += dt;
            let drag = (-dt * 2.0).exp();
            ink.vx *= drag; ink.vy *= drag;
            ink.x += ink.vx * dt; ink.y += ink.vy * dt;
        }
        self.inks.retain(|i| i.life < 3.5);

        // Quallen
        for ji in 0..self.jellies.len() {
            let (za, zb) = zones[self.jellies[ji].zone as usize];
            let jy = self.jellies[ji].y;
            let xmin = (fs * 3.0).max(self.beach_edge(jy) + fs * 3.0);
            let w = self.w;
            let j = &mut self.jellies[ji];
            j.p += dt;
            if j.hold { j.vy *= 0.05f32.powf(dt); continue; }
            let pulsing = ((j.p % j.per) < 0.55 && j.y > za + fs * 2.0) || j.y > zb - fs * 2.0;
            j.pulse = pulsing;
            let target = if pulsing { -38.0 } else { 9.0 } * sc;
            j.vy += (target - j.vy) * (dt * if pulsing { 6.0 } else { 0.8 }).min(1.0);
            j.y = cl(j.y + j.vy * dt, za, zb);
            j.x = cl(j.x + (j.p * 0.4 + j.ph).sin() * 10.0 * sc * dt, xmin, w - fs * 3.0);
        }

        // Krabben
        let mut crab_eat: Vec<(usize, f32, f32)> = vec![];
        for ci in 0..self.crabs.len() {
            let beach = self.crabs[ci].beach;
            let (xa, xb) = if beach { (fs * 1.5, self.beach_w * 0.92) } else { (fs * 2.0, self.w - fs * 2.0) };
            let cy = if beach { self.beach_prof(self.crabs[ci].x) - fs * 0.5 } else { self.d - fs * 1.1 };
            self.crabs[ci].y = cy;
            self.crabs[ci].t += dt;
            if self.crabs[ci].hold { self.crabs[ci].vx = 0.0; continue; }
            let cx = self.crabs[ci].x;
            let mut tgt = None;
            let mut best = f32::MAX;
            for (pi, p) in self.food.iter().enumerate() {
                if !p.settled || (p.y - cy).abs() > fs * 2.5 || p.x < xa || p.x > xb || crab_eat.iter().any(|e| e.0 == pi) { continue; }
                let d = (p.x - cx).abs();
                if d < best { best = d; tgt = Some(pi); }
            }
            let c = &mut self.crabs[ci];
            if let Some(pi) = tgt {
                let px = self.food[pi].x;
                c.vx = (px - c.x).signum() * 38.0 * sc;
                if best < fs * 0.8 { crab_eat.push((pi, c.x, cy - fs)); c.vx = 0.0; c.wt = rf(0.6, 1.4); }
            } else {
                c.wt -= dt;
                if c.wt <= 0.0 { c.vx = pick(&[-1.0, 0.0, 0.0, 1.0]) * rf(15., 30.) * sc; c.wt = rf(2., 6.); }
            }
            c.x = cl(c.x + c.vx * dt, xa, xb);
        }
        crab_eat.sort_by(|a, b| b.0.cmp(&a.0));
        for (pi, x, y) in crab_eat {
            if pi < self.food.len() { self.food.remove(pi); }
            if rf(0., 1.) < 0.15 { self.pop("*snip*".into(), x, y, Some(hex(0xffd2b0))); }
        }

        // Blasen
        if !self.weeds.is_empty() && rf(0., 1.) < dt * 0.3 {
            let wd = &self.weeds[ri(0, self.weeds.len())];
            let (x, y) = (wd.x, wd.base);
            self.bubble(x, y, false);
        }
        for vi in 0..self.vents.len() {
            if rf(0., 1.) < dt * 0.1 { for _ in 0..3 { let x = self.vents[vi] + rf(-fs * 0.6, fs * 0.6); let y = self.d - fs * rf(1.0, 2.0); self.bubble(x, y, false); } }
        }
        let mut bi = 0;
        while bi < self.bubbles.len() {
            let be = self.beach_edge(self.bubbles[bi].y);
            let b = &mut self.bubbles[bi];
            b.age += dt;
            b.y -= b.vy * dt;
            b.vx *= (-dt * 1.5).exp();
            b.x += b.vx * dt + (t * 3.0 + b.w).sin() * (8.0 + 6.0 * b.age.clamp(0.0, 3.0)) * sc * dt;
            if b.grow { b.ch = if b.age < 0.45 { "." } else if b.age < 1.6 { "o" } else { "O" }; b.vy += 4.0 * sc * dt; }
            if b.y < fs * 0.2 || b.x < be { self.bubbles.swap_remove(bi); } else { bi += 1; }
        }
        // Hintergrund-Schatten & Vordergrund-Teilchen
        let w3 = self.w;
        for fg in &mut self.fogs { fg.x += fg.v * dt; if fg.x < -fg.r { fg.x = w3 + fg.r; } else if fg.x > w3 + fg.r { fg.x = -fg.r; } }
        for b in &mut self.bg_fish {
            b.x += b.v * sc * dt;
            if b.x > w3 + 200.0 { b.x = -200.0; } else if b.x < -200.0 { b.x = w3 + 200.0; }
        }
        for m in &mut self.motes { m.x += m.v * dt; m.ph += dt * 0.3; if m.x < -30.0 { m.x = w3 + 30.0; } else if m.x > w3 + 30.0 { m.x = -30.0; } }
        // Leuchtplankton: Tiere im Dunkeln ziehen eine kurze Leuchtspur
        let mut new_sparks: Vec<(f32, f32, Color)> = vec![];
        for f in &self.fish {
            let dk = self.dark_at(f.y);
            let sp = (f.vx * f.vx + f.vy * f.vy).sqrt();
            if dk > 0.55 && sp > 8.0 && rf(0., 1.) < dt * (4.0 + sp * 0.08) {
                let (_, _, w, _) = self.fish_box(f);
                new_sparks.push((f.x - f.dir * w * 0.5 + rf(-4., 4.), f.y + rf(-6., 6.), pick(&[hex(0x7cf9ff), hex(0x5effc4), hex(0x9ab8ff)])));
            }
        }
        for k in &self.krakens {
            if (k.vx * k.vx + k.vy * k.vy).sqrt() > 30.0 && rf(0., 1.) < dt * 10.0 { new_sparks.push((k.x + rf(-10., 10.), k.y + fs * 2.0, hex(0x7cf9ff))); }
        }
        for g in &self.giants {
            if rf(0., 1.) < dt * 3.0 {
                let u = self.giant_u(g);
                new_sparks.push((g.x + rf(-u, u), g.y + rf(0.0, u * 1.4), hex(0x7cf9ff)));
            }
        }
        // in der Tiefe blitzt hier und da von selbst Plankton auf
        if self.dark_at(self.cam_y + self.h * 0.5) > 0.6 && self.cam_y > 0.0 {
            for _ in 0..((dt * 7.0 + rf(0., 1.)) as usize) {
                new_sparks.push((rf(0., self.w), self.cam_y + rf(0., self.h), pick(&[hex(0x7cf9ff), hex(0x5effc4), hex(0xb48cff)])));
            }
        }
        for (x, y, col) in new_sparks {
            if self.sparks.len() < 320 { self.sparks.push(Spark { x, y, vx: rf(-6., 6.), vy: rf(-8., 2.), life: 0.0, col }); }
        }
        for sp in &mut self.sparks { sp.life += dt; sp.x += sp.vx * dt; sp.y += sp.vy * dt; sp.vx *= (-dt).exp(); }
        self.sparks.retain(|s| s.life < 1.6);

        // Der Wal leuchtet: Plankton-Funken entlang des Körpers
        for e in &self.events {
            if e.kind == EvKind::Whale && rf(0., 1.) < dt * 12.0 {
                let size = fs * 1.6;
                self.sparks.push(Spark { x: e.x + rf(-8.0, 8.0) * size * 0.9, y: e.y + rf(-1.8, 1.6) * size, vx: rf(-5., 5.), vy: rf(-6., 3.), life: 0.0, col: pick(&[hex(0x7cf9ff), hex(0x9ab8ff), hex(0xb48cff)]) });
            }
        }

        // Wolken ziehen
        let (w_, skyh) = (self.w, self.sky_h);
        for c in &mut self.clouds {
            c.x += c.v * sc * dt;
            if c.x > w_ + 160.0 { c.x = -160.0; c.y = -skyh * rf(0.55, 0.9); }
        }
        // Ereignisse auslösen
        self.ev_cd -= dt;
        if self.ev_cd <= 0.0 {
            self.ev_cd = rf(15.0, 35.0);
            let sky = if self.daylight > 0.45 { EvKind::Birds } else { EvKind::Star };
            let kind = pick(&[sky, sky, EvKind::School, EvKind::School, EvKind::Dolphin, EvKind::Dolphin, EvKind::Whale]);
            let dir = if rf(0., 1.) < 0.5 { 1.0 } else { -1.0 };
            let x0 = if dir > 0.0 { -200.0 } else { self.w + 200.0 };
            let ev = match kind {
                EvKind::School => Event { kind, x: x0, y: rf(self.d * 0.03, self.d * 0.14), vx: dir * 75.0 * sc, vy: 0., t: 0., n: ri(9, 15), seed: ri(1, 99999) as u32, dur: 60.0 },
                EvKind::Birds => Event { kind, x: x0, y: -self.sky_h * rf(0.6, 0.85), vx: dir * 60.0 * sc, vy: 0., t: 0., n: ri(1, 4), seed: ri(1, 99999) as u32, dur: 60.0 },
                EvKind::Star => {
                    let x = rf(self.w * 0.1, self.w * 0.9);
                    Event { kind, x, y: -self.sky_h * rf(0.7, 0.95), vx: dir * rf(300., 420.) * sc, vy: rf(90., 150.) * sc, t: 0., n: 0, seed: 0, dur: 1.3 }
                }
                EvKind::Dolphin => {
                    let x = rf((self.x0 + fs * 4.0).min(self.w * 0.5), self.w * 0.75);
                    Event { kind, x, y: fs * 2.0, vx: dir * 110.0 * sc, vy: 0., t: 0., n: 0, seed: 0, dur: 2.4 }
                }
                EvKind::Whale => Event { kind, x: if dir > 0.0 { -320.0 } else { self.w + 320.0 }, y: rf(self.d * 0.25, self.d * 0.45), vx: dir * 22.0 * sc, vy: 0., t: 0., n: 0, seed: 0, dur: 300.0 },
            };
            self.events.push(ev);
        }
        // Ereignisse bewegen
        let mut splashes2: Vec<f32> = vec![];
        let jump = fs * 5.0;
        for e in &mut self.events {
            let prev_y = e.y;
            e.t += dt;
            match e.kind {
                EvKind::Dolphin => {
                    let u = (e.t / e.dur).min(1.0);
                    e.x += e.vx * dt;
                    e.y = fs * 2.0 - (fs * 2.0 + jump) * (1.0 - (2.0 * u - 1.0).powi(2));
                    if (prev_y > 0.0) != (e.y > 0.0) { splashes2.push(e.x); }
                }
                EvKind::Star => { e.x += e.vx * dt; e.y += e.vy * dt; }
                _ => { e.x += e.vx * dt; }
            }
        }
        for x in splashes2 { for _ in 0..6 { self.bubble(x + rf(-fs, fs), fs * rf(0.4, 1.5), true); } }
        let w2 = self.w;
        self.events.retain(|e| e.t < e.dur && e.x > -400.0 && e.x < w2 + 400.0);
        for p in &mut self.pops { p.life += dt; p.y -= 18.0 * sc * dt; }
        self.pops.retain(|p| p.life < 1.4);
        let (w, d) = (self.w, self.d);
        for p in &mut self.dust {
            p.x += p.vx * dt; p.y += p.vy * dt;
            if p.x < 0.0 { p.x += w; } else if p.x > w { p.x -= w; }
            if p.y < 0.0 { p.y = d; } else if p.y > d { p.y = 0.0; }
        }
    }

    /* ---------- Zeichnen: Grundbausteine ---------- */
    /// Zentrierter Text in Weltkoordinaten. `glow` = Stärke im Leucht-Durchgang (0 = leuchtet nicht).
    #[allow(clippy::too_many_arguments)]
    fn txt(&self, s: &str, cx: f32, cy: f32, size: f32, col: Color, glow: f32, rot: f32, aspect: f32) {
        let sy = cy - self.cam_y;
        if sy < -size * 4.0 || sy > self.h + size * 4.0 { return; }
        let c = if self.glow_pass {
            if glow <= 0.0 { return; }
            let g = (glow * col.a).min(1.5);
            Color::new((col.r * g).min(1.0), (col.g * g).min(1.0), (col.b * g).min(1.0), 1.0)
        } else { col };
        let n = s.chars().count() as f32;
        let w = n * size * self.adv * aspect;
        let (sn, cs) = rot.sin_cos();
        let (ox, oy) = (-w / 2.0, size * 0.36);
        let x = cx + ox * cs - oy * sn;
        let y = sy + ox * sn + oy * cs;
        draw_text_ex(s, x, y, TextParams { font: Some(&self.font), font_size: BASE, font_scale: size / BASE as f32, font_scale_aspect: aspect, rotation: rot, color: c });
    }
    fn txt_left(&self, s: &str, x: f32, cy: f32, size: f32, col: Color) {
        if self.glow_pass { return; }
        let sy = cy - self.cam_y;
        if sy < -size * 2.0 || sy > self.h + size * 2.0 { return; }
        draw_text_ex(s, x, sy + size * 0.36, TextParams { font: Some(&self.font), font_size: BASE, font_scale: size / BASE as f32, color: col, ..Default::default() });
    }
    fn blob(&self, x: f32, y: f32, r: f32, col: Color, a: f32) {
        if self.glow_pass { return; }
        let sy = y - self.cam_y;
        if sy < -r || sy > self.h + r { return; }
        draw_texture_ex(&self.blob_tex, x - r, sy - r, Color::new(col.r, col.g, col.b, a.min(1.0)),
            DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
    }

    /// Sonne oder Mond (wer gerade über dem Horizont steht): (x, Stärke, Farbe)
    fn celestial(&self) -> Option<(f32, f32, [f32; 3])> {
        let pos = |ph: f32| self.w * (0.12 + 0.76 * cl((ph - 0.25) / 0.5, 0.0, 1.0));
        let sun = smooth(-0.02, 0.3, self.sun_elev);
        let moon = smooth(0.0, 0.35, -self.sun_elev);
        if sun >= moon && sun > 0.02 {
            Some((pos(self.phase), sun, mix3([255., 226., 140.], [255., 160., 100.], self.dusk)))
        } else if moon > 0.02 {
            Some((pos((self.phase + 0.5) % 1.0), moon, [200., 220., 255.]))
        } else { None }
    }

    fn color_at(&self, y: f32) -> [f32; 3] {
        if y < 0.0 {
            let t = cl(-y / self.sky_h, 0.0, 1.0);
            let top = mix3([4., 8., 23.], [40., 110., 190.], self.daylight);
            let bot = mix3([14., 26., 52.], [150., 205., 240.], self.daylight);
            return mix3(mix3(bot, top, t), [255., 140., 90.], self.dusk * (1.0 - t) * 0.75);
        }
        let f = cl(y / self.d, 0.0, 1.0);
        mix3(ramp(&WATER_NIGHT, f), ramp(&WATER_DAY, f), self.daylight)
    }

    fn background(&self) {
        let mut st: Vec<(f32, [f32; 3])> = (0..=24).map(|k| { let sy = k as f32 / 24.0 * self.h; (sy, self.color_at(self.cam_y + sy)) }).collect();
        let s0 = -self.cam_y;
        if s0 > 1.0 && s0 < self.h - 1.0 {
            st.push((s0 - 0.5, self.color_at(-0.01)));
            st.push((s0, self.color_at(0.0)));
        }
        st.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut vertices = Vec::with_capacity(st.len() * 2);
        let mut indices: Vec<u16> = Vec::new();
        for (i, (y, c)) in st.iter().enumerate() {
            let col = c3(*c, 1.0);
            vertices.push(Vertex::new(0.0, *y, 0.0, 0.0, 0.0, col));
            vertices.push(Vertex::new(self.w, *y, 0.0, 0.0, 0.0, col));
            if i > 0 {
                let b = (i * 2) as u16;
                indices.extend_from_slice(&[b - 2, b - 1, b, b - 1, b + 1, b]);
            }
        }
        draw_mesh(&Mesh { vertices, indices, texture: None });

        // heller Streifen direkt unter der Oberfläche (gestreutes Licht), tagsüber kräftig, nachts vom Mond
        {
            let s0 = -self.cam_y;
            let band = self.fs * 14.0;
            if s0 > -band && s0 < self.h {
                let moon = smooth(0.0, 0.35, -self.sun_elev) * 0.06;
                let a0 = 0.06 + 0.2 * self.daylight + moon;
                let top = Color::new(0.5, 0.88, 1.0, a0);
                let bot = Color::new(0.5, 0.88, 1.0, 0.0);
                let vertices = vec![
                    Vertex::new(0.0, s0, 0., 0., 0., top), Vertex::new(self.w, s0, 0., 0., 0., top),
                    Vertex::new(self.w, s0 + band, 0., 0., 0., bot), Vertex::new(0.0, s0 + band, 0., 0., 0., bot),
                ];
                draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
            }
        }

        // Lichtstrahlen
        if self.daylight > 0.05 && self.cam_y < self.d * 0.3 {
            let mut vertices = vec![];
            let mut indices: Vec<u16> = vec![];
            for i in 0..3 {
                let fi = i as f32;
                let xa = self.w * (0.3 + fi * 0.26) + (self.t * 0.07 + fi * 2.1).sin() * self.w * 0.05;
                let wd = self.fs * (3.0 + fi);
                let sk = self.d * 0.06;
                let bot = self.d * 0.22;
                let top_c = Color::new(0.67, 0.94, 1.0, 0.07 * self.daylight);
                let bot_c = Color::new(0.67, 0.94, 1.0, 0.0);
                let b = vertices.len() as u16;
                vertices.push(Vertex::new(xa, -self.cam_y, 0., 0., 0., top_c));
                vertices.push(Vertex::new(xa + wd, -self.cam_y, 0., 0., 0., top_c));
                vertices.push(Vertex::new(xa + wd * 2.4 + sk, bot - self.cam_y, 0., 0., 0., bot_c));
                vertices.push(Vertex::new(xa + sk, bot - self.cam_y, 0., 0., 0., bot_c));
                indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            draw_mesh(&Mesh { vertices, indices, texture: None });
        }
    }

    /* ---------- Zeichnen: Szene (zweimal: Leucht-Durchgang + Bildschirm) ---------- */
    fn scene(&self) {
        let fs = self.fs;
        let t = self.t;
        let night = 1.0 - self.daylight;

        // Himmel
        if self.cam_y < 0.0 && self.daylight > 0.05 && !self.glow_pass {
            let ccol = c3(mix3([255., 255., 255.], [255., 190., 160.], self.dusk), 0.55 * self.daylight);
            for c in &self.clouds {
                for (i, l) in CLOUDS[c.k].iter().enumerate() {
                    self.txt(l, c.x, c.y + i as f32 * fs * 0.9, fs, ccol, 0.0, 0.0, 1.0);
                }
            }
        }
        if self.cam_y < 0.0 {
            if night > 0.02 && !self.glow_pass {
                for s in &self.stars {
                    let a = night * (0.35 + 0.55 * (0.5 + 0.5 * (t * s.tw + s.ph).sin()));
                    self.txt(s.ch, s.x, s.y, fs * 0.6, Color::new(0.87, 0.91, 1.0, a), 0.0, 0.0, 1.0);
                }
            }
            let sun_x = self.w * (0.12 + 0.76 * cl((self.phase - 0.25) / 0.5, 0.0, 1.0));
            let sun_y = -self.sun_elev * self.sky_h * 0.78 - fs * 0.3;
            if sun_y < -fs * 0.9 {
                let col = c3(mix3([255., 226., 122.], [255., 154., 90.], self.dusk), 1.0);
                self.blob(sun_x, sun_y, fs * 5.0, hex(0xffd27a), 0.35);
                for (i, l) in SUN.iter().enumerate() { self.txt(l, sun_x, sun_y + (i as f32 - 1.0) * fs, fs * 0.95, col, 1.0, 0.0, 1.0); }
            }
            let mp = (self.phase + 0.5) % 1.0;
            let moon_x = self.w * (0.12 + 0.76 * cl((mp - 0.25) / 0.5, 0.0, 1.0));
            let moon_y = self.sun_elev * self.sky_h * 0.78 - fs * 0.3;
            if moon_y < -fs * 1.2 {
                self.blob(moon_x, moon_y, fs * 4.0, hex(0xcfe0ff), 0.16);
                self.txt("(", moon_x, moon_y, fs * 2.4, hex(0xeef3ff), 0.9, 0.0, 1.0);
            }
        }

        // ferne Fischschatten (Parallaxe: bewegen sich beim Tauchen langsamer -> wirken weit weg)
        if !self.glow_pass {
            const SH: [(&str, &str); 3] = [("><>", "<><"), ("><((°>", "<°))><"), ("><(((°>", "<°)))><")];
            for b in &self.bg_fish {
                let sy = b.y - self.cam_y * PARALLAX_BG;
                if sy < -60.0 || sy > self.h + 60.0 { continue; }
                let wy = sy + self.cam_y;
                if wy < fs * 2.0 { continue; }
                let depth_tint = cl(wy / self.d, 0.0, 1.0);
                let col = c3(mix3([130., 180., 220.], [80., 110., 190.], depth_tint), 0.2 + 0.08 * (1.0 - depth_tint));
                let st = if b.v > 0.0 { SH[b.k].0 } else { SH[b.k].1 };
                for i in 0..b.n {
                    let ox = (hash2(b.seed, i as u32) - 0.5) * fs * 6.0 * (b.n > 1) as i32 as f32;
                    let oy = (hash2(b.seed, i as u32 + 50) - 0.5) * fs * 3.0 * (b.n > 1) as i32 as f32 + (t * 0.8 + i as f32).sin() * fs * 0.2;
                    self.txt(st, b.x + ox, wy + oy, fs * 0.65, col, 0.0, 0.0, 1.0);
                }
            }
        }

        // Schwebeteilchen / Meeresschnee
        if !self.glow_pass {
            for p in &self.dust {
                if !self.visible(p.y, 10.0) { continue; }
                let deep = p.y > self.d * 0.6;
                let tw = 0.5 + 0.5 * (t * p.tw + p.ph).sin();
                let (col, a) = if deep { (hex(0x6fa0ff), p.a * (0.4 + 1.4 * tw * tw * tw)) } else { (hex(0xa9c6dc), p.a * (0.6 + 0.4 * tw)) };
                self.txt(p.ch, p.x, p.y, fs * 0.7, alpha(col, a), 0.0, 0.0, 1.0);
            }
        }

        // Leuchthöfe (additiv) – in der Tiefe kräftiger, wie farbige Nebel im Dunkeln
        if !self.glow_pass {
            gl_use_material(&self.add_mat);
            for fg in &self.fogs {
                if !self.visible(fg.y, fg.r) { continue; }
                let dk = self.dark_at(fg.y);
                let a = (0.03 + 0.055 * dk) * (0.65 + 0.35 * (t * 0.22 + fg.ph).sin());
                self.blob(fg.x, fg.y, fg.r, fg.col, a);
            }
            for f in &self.fish {
                if !self.visible(f.y, 220.0) { continue; }
                let (_, _, w, _) = self.fish_box(f);
                let dk = self.dark_at(f.y);
                let g = (0.05 + 0.2 * dk) * SPECIES[f.sp].glow;
                self.blob(f.x, f.y, w * 0.8 + fs * (1.6 + 1.6 * dk), hex(f.colhex), (g + 0.2 * f.flash).min(0.5));
            }
            for j in &self.jellies { self.blob(j.x, j.y, fs * 4.6, j.col, 0.08 + 0.2 * self.dark_at(j.y)); }
            for k in &self.krakens { self.blob(k.x, k.y, fs * 7.0, k.col, 0.34); }
            for e in &self.events {
                if e.kind == EvKind::Whale {
                    let size = fs * 1.6;
                    self.blob(e.x, e.y, size * 14.0, hex(0x4d8cff), 0.30);
                    self.blob(e.x - e.vx.signum() * size * 3.0, e.y, size * 8.0, hex(0x7cf9ff), 0.18);
                } else if e.kind == EvKind::Dolphin {
                    self.blob(e.x, e.y, fs * 5.0, hex(0x9fc8e8), 0.22);
                }
            }
            for g in &self.giants {
                let u = self.giant_u(g);
                let uy = u * 0.9;
                let f = if g.dir > 0.0 { -1.0 } else { 1.0 } * if g.kind == GiantKind::Octo { g.sx } else { 1.0 };
                match g.kind {
                    GiantKind::Octo => {
                        let _ = f;
                        self.blob(g.x, g.y - 0.5 * uy, u * 0.75, hex(0xff3d8a), 0.36);
                        self.blob(g.x - 0.55 * u, g.y + 0.9 * uy, u * 0.6, hex(0xff7a3d), 0.22);
                        self.blob(g.x + 0.55 * u, g.y + 0.9 * uy, u * 0.6, hex(0xff5a6a), 0.22);
                        self.blob(g.x, g.y - 0.1 * uy, u * 0.35, hex(0xffe9a0), 0.18);
                    }
                    GiantKind::Jelly => {
                        self.blob(g.x - 0.4 * u, g.y - 0.35 * uy, u * 0.85, hex(0xff4fa0), 0.26);
                        self.blob(g.x + 0.4 * u, g.y - 0.35 * uy, u * 0.85, hex(0x3d6bff), 0.28);
                        self.blob(g.x - 0.95 * u, g.y + 0.9 * uy, u * 0.45, hex(0x3dff6a), 0.18);
                        self.blob(g.x + 0.95 * u, g.y + 0.9 * uy, u * 0.45, hex(0x3dff6a), 0.18);
                        self.blob(g.x, g.y + 0.5 * uy, u * 0.4, hex(0xff8a3d), 0.2);
                    }
                }
            }
            for c in &self.crabs { self.blob(c.x, c.y, fs * 3.0, c.col, if c.beach { 0.06 + 0.08 * night } else { 0.24 }); }
            if self.visible(self.d, 100.0) {
                for w in &self.worms { self.blob(w.x, self.d - fs * (1.2 + w.n as f32 * 0.8), fs * 2.2, w.col, 0.28); }
            }
            gl_use_default_material();
        }

        // Seegras am Strandhang
        if self.cam_y < self.y_shelf + fs * 8.0 {
            for wd in &self.weeds {
                for i in 0..wd.n {
                    let fi = i as f32;
                    let y = wd.base - fi * fs * 0.82;
                    let off = (t * 1.1 + wd.ph + fi * 0.45).sin() * fi * 1.1 * (fs / 18.0) + if i % 2 == 1 { -fs * 0.15 } else { fs * 0.15 };
                    self.txt(if i % 2 == 1 { "(" } else { ")" }, wd.x + off, y, fs, alpha(wd.col, 0.9), 0.6, 0.0, 1.0);
                }
            }
        }

        // Meeresboden
        if self.visible(self.d, fs * 6.0) {
            let n = ((self.w / (fs * self.adv)) as usize + 1).min(self.sand.len());
            self.txt_left(&self.sand[..n], 0.0, self.d - fs * 0.35, fs, Color::new(0.47, 0.44, 0.54, 0.55));
            for v in &self.vents { self.txt("/^^\\", *v, self.d - fs * 0.8, fs, Color::new(0.54, 0.59, 0.66, 0.8), 0.0, 0.0, 1.0); }
            for w in &self.worms {
                let sway = (t + w.ph).sin();
                for i in 0..w.n {
                    self.txt("|", w.x + sway * i as f32 * 1.2, self.d - fs * (0.9 + i as f32 * 0.8), fs * 0.9, Color::new(1.0, 0.82, 0.88, 0.55), 0.3, 0.0, 1.0);
                }
                self.txt("*", w.x + sway * w.n as f32 * 1.2, self.d - fs * (1.1 + w.n as f32 * 0.8), fs, w.col, 1.4, 0.0, 1.0);
            }
        }

        // Strand: weich gerundete Sandfläche mit Farbverlauf, feine Körner, helle Kante, unter Wasser ausgeblendet
        let sand_fade_y = self.y_shelf + fs * 2.2;
        if self.cam_y < sand_fade_y && !self.glow_pass {
            let dry = mix3([76., 84., 108.], [240., 210., 152.], self.daylight);
            let wet = mix3([40., 46., 66.], [160., 132., 98.], self.daylight);
            let under = mix3([24., 40., 56.], [86., 118., 126.], self.daylight);
            let step = 5.0f32;
            let ncol = (self.beach_w / step) as usize + 1;
            let mut vertices: Vec<Vertex> = Vec::with_capacity(ncol * 3);
            let mut indices: Vec<u16> = Vec::with_capacity(ncol * 12);
            for i in 0..ncol {
                let x = (i as f32 * step).min(self.beach_w);
                let ytop = self.beach_prof(x);
                let ybot = sand_fade_y.max(ytop + 1.0);
                let ywl = cl(0.0, ytop, ybot);
                let sy = |y: f32| y - self.cam_y;
                let xfade = 1.0 - smooth(0.7, 1.0, x / self.beach_w);
                let (c_top, a_top) = if ytop < 0.0 { (dry, 0.98) } else { (under, 0.85 * (1.0 - cl(ytop / sand_fade_y, 0.0, 1.0)) * xfade) };
                let (c_wl, a_wl) = if ytop < 0.0 { (wet, 0.96) } else { (under, a_top) };
                vertices.push(Vertex::new(x, sy(ytop), 0., 0., 0., c3(c_top, a_top)));
                vertices.push(Vertex::new(x, sy(ywl), 0., 0., 0., c3(c_wl, a_wl)));
                vertices.push(Vertex::new(x, sy(ybot), 0., 0., 0., c3(under, 0.0)));
                if i > 0 {
                    let b = (i * 3) as u16;
                    // zwei Bänder zwischen den Spalten: oben->Wasserlinie, Wasserlinie->unten
                    indices.extend_from_slice(&[b - 3, b, b - 2, b, b + 1, b - 2, b - 2, b + 1, b - 1, b + 1, b + 2, b - 1]);
                }
            }
            // Fläche links der ersten Spalte bis zum Bildrand ist x=0 -> deckt schon alles ab
            draw_mesh(&Mesh { vertices, indices, texture: None });

            // feine Sandkörner oberhalb des Wassers
            let cw = fs * self.adv;
            let grain = mix3(dry, [0., 0., 0.], 0.35);
            let ncols = (self.beach_w / cw) as u32 + 1;
            let mut y = self.y_top + fs * 1.0;
            let mut row = 0u32;
            while y < fs * 1.2 {
                for c in 0..ncols {
                    let x = (c as f32 + 0.5) * cw;
                    if x > self.beach_w || y < self.beach_prof(x) + fs * 0.45 { continue; }
                    let h = hash2(c, row + 7);
                    if h < 0.2 {
                        let ch = ["·", ".", ",", "`", "·"][((h * 97.0) as usize) % 5];
                        self.txt(ch, x, y + (hash2(c, row) - 0.5) * fs * 0.5, fs * 0.8, c3(grain, if y < 0.0 { 0.4 } else { 0.18 }), 0.0, 0.0, 1.0);
                    }
                }
                y += fs * 0.95;
                row += 1;
            }
            // helle Kante entlang der Düne und des Hangs
            let rim = mix3(dry, [255., 255., 255.], 0.35);
            let mut x = 0.0f32;
            while x < self.beach_w {
                let nx = (x + 5.0).min(self.beach_w);
                let (y0, y1) = (self.beach_prof(x), self.beach_prof(nx));
                let a = cl(1.0 - y0 / sand_fade_y, 0.0, 1.0) * if y0 < 0.0 { 0.8 } else { 0.3 };
                draw_line(x, y0 - self.cam_y, nx, y1 - self.cam_y, 1.5, c3(rim, a));
                x = nx;
            }
        }

        // Futter
        for p in &self.food {
            if !self.visible(p.y, 20.0) { continue; }
            let a = if p.life > 15.0 { (18.0 - p.life) / 3.0 } else { 1.0 };
            let ch = if p.ch == "~°" && (t * 2.0 + p.w).cos() < 0.0 { "°~" } else { p.ch };
            self.txt(ch, p.x, p.y, fs * 0.85, alpha(p.col, a), 0.7, 0.0, 1.0);
        }

        // Quallen (Schirm zieht sich beim Pumpen zusammen, Tentakel schwingen nach)
        for j in &self.jellies {
            if !self.visible(j.y, 100.0) { continue; }
            let size = fs * 0.9;
            let lh = size * 1.05;
            let fr = &JELLY[if j.pulse { 1 } else { 0 }];
            let g = 0.6 + 0.9 * self.dark_at(j.y);
            let bell = if j.pulse { 0.82 } else { 1.0 + 0.05 * (t * 1.5 + j.ph).sin() };
            for (li, l) in fr.iter().enumerate() {
                let sway = if li > 1 { (t * 1.8 + j.ph - li as f32 * 0.7).sin() * size * 0.22 } else { 0.0 };
                let asp = if li < 2 { bell } else { 1.0 };
                self.txt(l, j.x + sway, j.y + (li as f32 - 1.5) * lh * if j.pulse && li > 1 { 1.12 } else { 1.0 }, size, alpha(j.col, 0.95), g, 0.0, asp);
            }
        }

        // Krabben
        for c in &self.crabs {
            if !self.visible(c.y, 50.0) { continue; }
            let walking = c.vx.abs() > 1.0 && ((c.t * 4.0) as i32) % 2 == 1;
            self.txt(if walking { "V(•.•)V" } else { "v(•.•)v" }, c.x, c.y, fs * 0.9, c.col, if c.beach { 0.4 + 0.5 * night } else { 1.3 }, 0.0, 1.0);
        }

        // Riesen (hinter allem anderen in der Tiefe)
        for g in &self.giants { self.draw_giant(g); }

        // Leuchtplankton
        for sp in &self.sparks {
            if !self.visible(sp.y, 10.0) { continue; }
            let a = (1.0 - sp.life / 1.6) * (0.6 + 0.4 * (sp.life * 12.0).sin().abs());
            self.txt("·", sp.x, sp.y, fs * 0.8, alpha(sp.col, a), 1.3, 0.0, 1.0);
        }

        // Tinte (verdunkelt auch das Leuchten)
        for ink in &self.inks {
            if !self.visible(ink.y, 80.0) { continue; }
            let a = 0.6 * (1.0 - ink.life / 3.5);
            let r = fs * ink.r * (1.0 + ink.life * 0.6);
            let sy = ink.y - self.cam_y;
            draw_texture_ex(&self.blob_tex, ink.x - r, sy - r, Color::new(0.03, 0.0, 0.06, a),
                DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
            if !self.glow_pass && ink.life < 1.5 {
                self.txt("%", ink.x, ink.y, fs * 0.8, Color::new(0.45, 0.2, 0.6, 0.5 * (1.0 - ink.life / 1.5)), 0.0, 0.0, 1.0);
            }
        }

        // Kraken
        for k in &self.krakens {
            if !self.visible(k.y, 120.0) { continue; }
            let size = fs * 1.5;
            let lh = size;
            let fr = if k.jet > 0.0 { &KRAKEN[1] } else if (k.t * 2.2).sin() > 0.0 { &KRAKEN[0] } else { &KRAKEN[2] };
            let rot = cl(k.vx / 140.0, -0.5, 0.5);
            let (sn, cs) = rot.sin_cos();
            let g = 1.6;
            for (li, l) in fr.iter().enumerate() {
                let sway = if li >= 3 { (k.t * 3.0 + li as f32).sin() * size * 0.18 } else { 0.0 };
                let oy = (li as f32 - 2.0) * lh;
                let (lx, ly) = (k.x + sway * cs - oy * sn, k.y + sway * sn + oy * cs);
                let col = if li == 2 { Color::new(1.0, 0.95, 0.8, 1.0) } else { k.col };
                self.txt(l, lx, ly, size, col, g, rot, 1.0);
            }
        }

        // Fische (jedes Zeichen einzeln -> der Körper schlängelt sich, der Schwanz schlägt am stärksten)
        let mut buf = [0u8; 4];
        for f in &self.fish {
            if !self.visible(f.y, 120.0) { continue; }
            let s = &SPECIES[f.sp];
            let size = fs * f.k;
            let v = (if f.dir < 0.0 { 2 } else { 0 }) + if f.mouth_open && s.open.is_some() { 1 } else { 0 };
            let lines = &self.art[f.sp][v];
            let n = lines.len() as f32;
            let lh = size * 1.05;
            let rot = cl((f.vy).atan2(f.vx.abs() + 25.0), -0.4, 0.4) * f.dir;
            let (sn, cs) = rot.sin_cos();
            let cy = f.y + (f.t * 1.5).sin() * size * 0.06;
            let mut col = hex(f.colhex);
            if s.zone < 2 {
                // Tiefen-Dunst: weiter unten etwas bläulicher/gedämpfter
                let haze = cl(f.y / (self.d * 0.55), 0.0, 1.0) * 0.32;
                let wc = c3(mix3(self.color_at(f.y), [90., 150., 220.], 0.5), 1.0);
                col = Color::new(col.r + (wc.r - col.r) * haze, col.g + (wc.g - col.g) * haze, col.b + (wc.b - col.b) * haze, 1.0);
                // Sonnenflimmern knapp unter der Oberfläche
                if f.y < self.d * 0.08 && self.daylight > 0.1 {
                    let sh = ((f.x * 0.045 + t * 2.3).sin() * (f.x * 0.017 - t * 1.1).sin()).max(0.0) * 0.45 * self.daylight * (1.0 - f.y / (self.d * 0.08));
                    col = Color::new(col.r + (1.0 - col.r) * sh, col.g + (1.0 - col.g) * sh, col.b + (1.0 - col.b) * sh, 1.0);
                }
            }
            let g = (0.35 + 0.65 * self.dark_at(f.y)) * s.glow * (1.0 + f.flash);
            let speed = ((f.vx * f.vx + f.vy * f.vy).sqrt() / (f.spd * fs / 18.0).max(1.0)).min(2.5);
            let amp = size * (0.05 + 0.06 * speed.min(1.6));
            let cw = size * self.adv * f.sx;
            for (ri, l) in lines.iter().enumerate() {
                let len = l.chars().count();
                let row_y = (ri as f32 - (n - 1.0) / 2.0) * lh;
                let denom = (len.max(2) - 1) as f32;
                for (ci, ch) in l.chars().enumerate() {
                    if ch == ' ' { continue; }
                    let u = if f.dir > 0.0 { (len - 1 - ci) as f32 / denom } else { ci as f32 / denom };
                    let wave = (f.swim - u * 3.2).sin() * amp * u.powf(1.3);
                    let lx = (ci as f32 + 0.5) * cw - len as f32 * cw / 2.0;
                    let ly = row_y + wave;
                    let (px, py) = (f.x + lx * cs - ly * sn, cy + lx * sn + ly * cs);
                    let st: &str = ch.encode_utf8(&mut buf);
                    let hs = 1.0 - u;
                    let head = hs.powi(3) * 0.5;
                    let cc = Color::new(col.r + (1.0 - col.r) * head, col.g + (1.0 - col.g) * head, col.b + (1.0 - col.b) * head, 1.0 - 0.42 * u);
                    self.txt(st, px, py, size, cc, g * (0.6 + 0.4 * hs), rot, f.sx);
                    if f.flash > 0.0 { self.txt(st, px, py, size, Color::new(1., 1., 1., f.flash * 0.5), 0.0, rot, f.sx); }
                }
            }
            if let Some((row, colx)) = s.lure {
                let len = s.lines[0].chars().count();
                let ccol = if f.dir > 0.0 { colx } else { len - 1 - colx };
                let ox = (ccol as f32 + 0.5) * cw - len as f32 * cw / 2.0;
                let oy = (row as f32 - (n - 1.0) / 2.0) * lh + (t * 1.7 + f.t).sin() * size * 0.12;
                let (lx, ly) = (f.x + ox * cs - oy * sn, cy + ox * sn + oy * cs);
                let pulse = 0.6 + 0.4 * (t * 3.0 + f.t).sin();
                if !self.glow_pass {
                    gl_use_material(&self.add_mat);
                    self.blob(lx, ly, size * 2.4, hex(0xfff6a8), 0.5 * pulse);
                    gl_use_default_material();
                }
                self.txt("o", lx, ly, size, Color::new(1.0, 0.98, 0.88, pulse), 2.0, 0.0, 1.0);
            }
        }

        // Blasen
        for b in &self.bubbles {
            if self.visible(b.y, 20.0) { self.txt(b.ch, b.x, b.y, fs * 0.8, Color::new(0.5, 0.95, 1.0, b.a), 0.4, 0.0, 1.0); }
        }

        // Wasseroberfläche: drei Wellenreihen mit wandernden Lichtkämmen + Glitzerstraße unter Sonne/Mond
        if self.visible(fs * 4.0, fs * 8.0) {
            let col = c3(mix3([94., 240., 255.], [225., 250., 255.], self.daylight), 1.0);
            let rows: [(f32, &str, f32, f32, f32, f32, f32); 3] = [
                (0.0, "~", 0.18, 1.6, 0.55, 0.9, 1.6),
                (0.7, "-", 0.10, -1.1, 0.24, 0.7, 2.3),
                (1.35, ".", 0.08, 0.8, 0.16, 0.7, 2.6),
            ];
            for (yoff, ch, ampl, speed, a0, sz, stepk) in rows {
                if !self.visible(yoff * fs, fs * 3.0) { continue; }
                let step = fs * 0.9 * self.adv * stepk;
                let mut x = (self.x0 - fs).max(0.0) + (yoff * 7.0) % step;
                let mut i = 0;
                while x < self.w {
                    let fi = i as f32 + yoff * 3.0;
                    let crest = ((fi * 1.7 + t * 2.4 * speed.signum()).sin() * (fi * 0.9 - t * 1.1).sin()).max(0.0).powi(2);
                    let a = (a0 + 0.2 * self.daylight * a0) + 0.12 * (fi * 0.7 + t * 1.3).sin() * a0 * 2.0 + 0.5 * crest * (0.6 + 0.4 * self.daylight) + if x < self.x0 + fs * 2.0 { 0.2 } else { 0.0 };
                    let y = (fi * 0.55 + t * speed).sin() * fs * ampl + yoff * fs;
                    self.txt(ch, x, y, fs * sz, alpha(col, cl(a, 0.0, 1.0)), 0.3 + 0.9 * crest, 0.0, 1.0);
                    x += step;
                    i += 1;
                }
            }
            // Glitzerstraße
            if let Some((cx, st, colr)) = self.celestial() {
                let gc = c3(colr, 1.0);
                for row in 0..10 {
                    let fy = row as f32;
                    let y = fs * (0.9 + fy * 0.95);
                    let spread = fs * (1.6 + fy * 1.05);
                    for i in 0..7u32 {
                        let seed = row as u32 * 17 + i * 5;
                        let x = cx + (hash2(seed, 1) - 0.5) * spread * 2.0 + (t * 0.5 + hash2(seed, 2) * 6.28).sin() * fs * 0.7;
                        if x < self.beach_edge(y) + fs { continue; }
                        let tw = ((t * (1.4 + hash2(seed, 3) * 2.6) + hash2(seed, 4) * 6.28).sin() * 0.5 + 0.5).powi(3);
                        let a = st * tw * (1.0 - fy / 11.0) * 0.95;
                        let g = ["·", ".", "·", "-"][(hash2(seed, 5) * 4.0) as usize % 4];
                        self.txt(g, x, y, fs * 0.75, alpha(gc, a), 1.4, 0.0, 1.0);
                    }
                }
            }
        }

        // große unscharfe Teilchen ganz vorne (Parallaxe: schneller als die Szene)
        if !self.glow_pass {
            for m in &self.motes {
                let sy = m.y - self.cam_y * PARALLAX_FG;
                if sy < -40.0 || sy > self.h + 40.0 { continue; }
                let wy = sy + self.cam_y;
                if wy < 0.0 { continue; }
                let r = fs * (0.5 + 0.3 * m.ph.sin().abs());
                draw_texture_ex(&self.blob_tex, m.x - r, sy - r, Color::new(0.7, 0.85, 1.0, 0.07),
                    DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
            }
        }

        // Ereignisse
        for e in &self.events {
            match e.kind {
                EvKind::School => {
                    let (s1, col) = (if e.vx > 0.0 { "><>" } else { "<><" }, hex(0xbfe9ff));
                    for i in 0..e.n {
                        let hx = hash2(e.seed, i as u32 * 2) - 0.5;
                        let hy = hash2(e.seed, i as u32 * 2 + 1) - 0.5;
                        let x = e.x + hx * fs * 9.0 - e.vx.signum() * (i as f32 * 0.4) * fs;
                        let y = e.y + hy * fs * 5.0 + (t * 2.2 + i as f32).sin() * fs * 0.3;
                        self.txt(s1, x, y, fs * 0.8, alpha(col, 0.9), 0.8, 0.0, 1.0);
                    }
                }
                EvKind::Dolphin => {
                    let u = (e.t / e.dur).min(1.0);
                    let vy = -(fs * 2.0 + fs * 5.0) * (-(2.0 * u - 1.0) * 4.0) / e.dur;
                    let rot = vy.atan2(e.vx.abs()) * e.vx.signum();
                    let st = if e.vx > 0.0 { "><(((°>" } else { "<°)))><" };
                    self.txt(st, e.x, e.y, fs * 1.4, hex(0x9fc8e8), 0.7, rot, 1.0);
                }
                EvKind::Whale => {
                    let size = fs * 1.6;
                    for (i, l) in WHALE.iter().enumerate() {
                        let line = if e.vx > 0.0 { mirror(l) } else { l.to_string() };
                        let y = e.y + (i as f32 - 1.5) * size + (t * 0.6).sin() * size * 0.2;
                        self.txt(&line, e.x, y, size, Color::new(0.55, 0.78, 1.0, 0.95), 1.7, 0.0, 1.0);
                    }
                }
                EvKind::Birds => {
                    for i in 0..e.n {
                        let flap = ((t * 6.0 + i as f32 * 1.3) as i32) % 2 == 0;
                        let x = e.x - e.vx.signum() * i as f32 * fs * 2.2;
                        let y = e.y + (i as f32 * 0.7).sin() * fs * 1.2 + (t * 1.5 + i as f32).sin() * fs * 0.3;
                        self.txt(if flap { "\\v/" } else { "-v-" }, x, y, fs * 0.8, Color::new(0.12, 0.14, 0.2, 0.85), 0.0, 0.0, 1.0);
                    }
                }
                EvKind::Star => {
                    let a = 1.0 - e.t / e.dur;
                    for k in 0..8 {
                        let f = k as f32 * 0.035;
                        let ch = if k == 0 { "*" } else { "." };
                        self.txt(ch, e.x - e.vx * f, e.y - e.vy * f, fs * 0.8, Color::new(1.0, 0.97, 0.85, a * (1.0 - k as f32 / 8.0)), 1.2, 0.0, 1.0);
                    }
                }
            }
        }

        // Plopp-Texte & Namen
        for p in &self.pops {
            if self.visible(p.y, 30.0) { self.txt(&p.s, p.x, p.y, fs * 0.72, alpha(p.col, 1.0 - p.life / 1.4), 0.5, 0.0, 1.0); }
        }
        if !self.glow_pass {
            let label = |id: u32, a: f32| {
                if let (Some((x, y, _, h)), Some(name)) = (self.ent_box(id), self.ent_name(id)) {
                    self.txt(&name, x, y - h / 2.0 - fs * 0.6, fs * 0.68, Color::new(1., 1., 1., a), 0.0, 0.0, 1.0);
                }
            };
            if self.show_all { for id in self.all_ids() { label(id, 0.7); } }
            if let Some(id) = self.hovered { label(id, 1.0); }
            if let (Some(id), true) = (self.selected, self.sel_t > 0.0) { label(id, self.sel_t.min(1.0)); }
            if let Some(n) = &self.namer { label(n.id, 1.0); }
        }
    }

    /// Riese aus Dichte-Zeichen. Im Leucht-Durchgang nur kleine farbige Kästchen für die hellsten Zellen (billig).
    fn draw_giant(&self, g: &Giant) {
        let u = self.giant_u(g);
        let uy = u * 0.9;
        let (ymin, ymax) = match g.kind { GiantKind::Octo => (-1.1f32, 1.65f32), GiantKind::Jelly => (-0.95, 1.78) };
        if g.y + ymax * uy < self.cam_y - 20.0 || g.y + ymin * uy > self.cam_y + self.h + 20.0 { return; }
        let cs = cl(u / 12.0, 8.0, 22.0);
        let cw = cs * self.adv;
        let sx = 1.0;
        let cols = (2.0 * u / cw) as i32;
        let rows = ((ymax - ymin) * uy / cs) as i32;
        let fade = cl(1.0 - (1.0 - self.dark_at(g.y)) * 0.5, 0.5, 1.0);
        for r in 0..rows {
            let yl = ymin + (r as f32 + 0.5) * cs / uy;
            let py = g.y + yl * uy;
            let sy = py - self.cam_y;
            if sy < -cs || sy > self.h + cs { continue; }
            for c in 0..cols {
                let xl = -1.0 + (c as f32 + 0.5) * cw / u;
                let px = g.x + xl * u * sx;
                let sample = match g.kind {
                    GiantKind::Octo => octo_sample(xl, yl, g.swim, g.t),
                    GiantKind::Jelly => jelly_sample(xl, yl, g.t, g.swim),
                };
                let cell = (c as u32).wrapping_mul(977).wrapping_add(r as u32).wrapping_add(g.id.wrapping_mul(7919));
                match sample {
                    Some((sh, col, heavy)) => {
                        let tick = (self.t * 2.2 + hash2(cell, 3) * 9.0) as u32;
                        let h = hash2(cell, tick);
                        let s2 = sh + (h - 0.5) * 0.18;
                        if self.glow_pass {
                            if s2 > 0.58 {
                                let k = (0.35 + 0.6 * s2) * fade;
                                draw_rectangle(px - cw * 0.35, sy - cs * 0.35, cw * 0.7 * sx.max(0.2), cs * 0.7, Color::new(col.r * k, col.g * k, col.b * k, 1.0));
                            }
                            continue;
                        }
                        let set: &[&str] = if s2 > 0.82 && heavy { &["@", "#", "%", "&", "W"] }
                            else if s2 > 0.62 { &["%", "o", "x", "*", "#"] }
                            else if s2 > 0.42 { &["+", "*", "=", "o", ":"] }
                            else { &[".", ":", "-", "'"] };
                        let ch = set[(h * 997.0) as usize % set.len()];
                        self.txt(ch, px, py, cs, alpha(col, cl(0.45 + 0.55 * s2, 0.0, 1.0) * fade), 0.0, 0.0, sx.max(0.2));
                    }
                    None => {
                        if !self.glow_pass && (xl * xl) / 1.3 + (yl * yl) / 1.8 < 1.0 && hash2(cell, 11) < 0.2 {
                            self.txt(".", px, py, cs, Color::new(0.55, 0.65, 0.85, 0.1), 0.0, 0.0, 1.0);
                        }
                    }
                }
            }
        }
    }

    fn blur(&self, src: usize, dst: usize, dir: Vec2) {
        let (w, h) = (self.w, self.h);
        set_camera(&rt_cam(&self.rt[dst], w, h));
        self.blur_mat.set_uniform("dir", dir);
        gl_use_material(&self.blur_mat);
        draw_texture_ex(&self.rt[src].texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        gl_use_default_material();
    }

    fn render(&mut self) {
        // 1) Leucht-Durchgang in kleine Textur
        self.glow_pass = true;
        set_camera(&rt_cam(&self.rt[0], self.w, self.h));
        clear_background(BLACK);
        self.scene();
        let (tx, ty) = (1.0 / self.rt_w as f32, 1.0 / self.rt_h as f32);
        self.blur(0, 1, vec2(tx, 0.0));
        self.blur(1, 0, vec2(0.0, ty));
        self.blur(0, 1, vec2(tx * 2.5, 0.0));
        self.blur(1, 0, vec2(0.0, ty * 2.5));
        self.glow_pass = false;

        // 2) Bildschirm
        set_default_camera();
        clear_background(BLACK);
        self.background();
        self.scene();
        gl_use_material(&self.bloom_mat);
        draw_texture_ex(&self.rt[0].texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(self.w, self.h)), flip_y: true, ..Default::default() });
        gl_use_default_material();
        draw_texture_ex(&self.vig_tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(self.w, self.h)), ..Default::default() });
        self.ui();
    }

    /* ---------- Oberfläche (HUD, Futterleiste, Knöpfe) ---------- */
    fn ui_txt(&self, s: &str, x: f32, y: f32, size: f32, col: Color) -> f32 {
        draw_text_ex(s, x, y + size * 0.36, TextParams { font: Some(&self.font), font_size: BASE, font_scale: size / BASE as f32, color: col, ..Default::default() });
        s.chars().count() as f32 * size * self.adv
    }
    fn ui_txt_c(&self, s: &str, cx: f32, cy: f32, size: f32, col: Color) {
        let w = s.chars().count() as f32 * size * self.adv;
        self.ui_txt(s, cx - w / 2.0, cy, size, col);
    }
    /// Umriss eines abgerundeten Rechtecks (Ecken als Viertelkreise)
    fn rr_points(r: Rect, rad: f32) -> Vec<Vec2> {
        let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
        let seg = 8;
        let corners = [(r.x + r.w - rad, r.y + rad, -90.0f32), (r.x + r.w - rad, r.y + r.h - rad, 0.0), (r.x + rad, r.y + r.h - rad, 90.0), (r.x + rad, r.y + rad, 180.0)];
        let mut pts = Vec::with_capacity(4 * (seg + 1));
        for (cx, cy, a0) in corners {
            for i in 0..=seg {
                let a = (a0 + 90.0 * i as f32 / seg as f32).to_radians();
                pts.push(vec2(cx + a.cos() * rad, cy + a.sin() * rad));
            }
        }
        pts
    }
    fn rr_fill(&self, r: Rect, rad: f32, col: Color) {
        let pts = Self::rr_points(r, rad);
        let mut vertices = vec![Vertex::new(r.x + r.w / 2.0, r.y + r.h / 2.0, 0., 0., 0., col)];
        for p in &pts { vertices.push(Vertex::new(p.x, p.y, 0., 0., 0., col)); }
        let n = pts.len() as u16;
        let mut indices = Vec::with_capacity(pts.len() * 3);
        for i in 0..n { indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % n]); }
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
    fn rr_stroke(&self, r: Rect, rad: f32, col: Color, th: f32) {
        let pts = Self::rr_points(r, rad);
        for i in 0..pts.len() {
            let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
            draw_line(p.x, p.y, q.x, q.y, th, col);
        }
    }
    fn chip(&self, r: Rect, rad: f32, on: bool, a: f32) {
        self.rr_fill(r, rad, Color::new(0.02, 0.07, 0.12, 0.62 * a));
        self.rr_stroke(r, rad, if on { Color::new(0.37, 0.94, 1.0, 0.9 * a) } else { Color::new(0.6, 0.85, 1.0, 0.18 * a) }, if on { 1.6 } else { 1.0 });
    }
    /// Abstände zum Rand inkl. iPhone-Notch / Home-Leiste / runde Ecken
    fn margins(&self) -> (f32, f32, f32, f32) {
        let [t, r, b, l] = self.safe;
        (14.0 + t, 18.0 + r, 22.0 + b, 18.0 + l)
    }
    const BTN: f32 = 52.0;
    fn toggle_rect(&self) -> Rect {
        let (_, _, mb, ml) = self.margins();
        Rect::new(ml, self.h - mb - Self::BTN, Self::BTN, Self::BTN)
    }
    fn tray_pill(&self) -> Rect {
        let t = self.toggle_rect();
        Rect::new(t.x + t.w + 10.0, t.y + 2.0, 8.0 + FOODS.len() as f32 * 50.0, t.h - 4.0)
    }
    fn tray_rects(&self) -> Vec<Rect> {
        if !self.tray_on { return vec![]; }
        let p = self.tray_pill();
        (0..FOODS.len()).map(|i| Rect::new(p.x + 4.0 + i as f32 * 50.0, p.y + 3.0, 50.0, p.h - 6.0)).collect()
    }
    fn bar_rect(&self) -> Rect {
        let (_, mr, _, _) = self.margins();
        Rect::new(self.w - mr - 10.0, self.h * 0.22, 18.0, self.h * 0.46)
    }
    fn buttons(&self) -> Vec<(Rect, Action, String, bool)> {
        let (_, mr, mb, _) = self.margins();
        vec![(Rect::new(self.w - mr - Self::BTN, self.h - mb - Self::BTN, Self::BTN, Self::BTN), Action::AddFish, "+".into(), false)]
    }
    fn ui_visible(&self) -> bool { self.idle < 4.5 }
    fn ui_alpha(&self) -> f32 { cl((4.5 - self.idle) / 0.6, 0.0, 1.0) }

    fn meters(&self, y: f32) -> i32 {
        let f = cl(y / self.d, 0.0, 1.0);
        let m = if f < 0.33 { f / 0.33 * 200.0 } else if f < 0.66 { 200.0 + (f - 0.33) / 0.33 * 800.0 } else { 1000.0 + (f - 0.66) / 0.34 * 3000.0 };
        ((m / 5.0).round() * 5.0) as i32
    }

    fn ui(&self) {
        let cyan = hex(0x5ef0ff);
        let fg = hex(0xd6f1ff);
        let a = self.ui_alpha();
        let (mt, _, _, ml) = self.margins();

        if a > 0.0 {
            // Tiefe & Uhrzeit (blendet sich aus)
            let yc = self.cam_y + self.h / 2.0;
            let f = yc / self.d;
            let depth = if yc < 0.0 { "Strand".to_string() } else { format!("{} m", self.meters(yc)) };
            let zone = if yc < 0.0 { "" } else if f < 0.33 { "Sonnenlicht" } else if f < 0.66 { "Dämmerung" } else { "Mitternacht" };
            let hh = (self.phase * 24.0) as i32;
            let mm = ((self.phase * 24.0 - hh as f32) * 60.0) as i32;
            let txt = if zone.is_empty() { format!("{depth}  ·  {hh:02}:{mm:02}") } else { format!("{depth}  ·  {zone}  ·  {hh:02}:{mm:02}") };
            let size = 12.0;
            let w = txt.chars().count() as f32 * size * self.adv + 26.0;
            let r = Rect::new(ml, mt, w, 28.0);
            self.chip(r, 14.0, false, a);
            self.ui_txt(&txt, r.x + 13.0, r.y + 14.0, size, alpha(fg, 0.9 * a));

            // Futter-Schalter (runder Knopf)
            let tr = self.toggle_rect();
            self.chip(tr, tr.w / 2.0, self.tray_on, a);
            self.ui_txt_c("*·*", tr.x + tr.w / 2.0, tr.y + tr.h / 2.0, 17.0, if self.tray_on { alpha(hex(0xffd96a), a) } else { alpha(fg, 0.55 * a) });

            // Futterleiste (Pille)
            if self.tray_on {
                let pill = self.tray_pill();
                self.chip(pill, pill.h / 2.0, false, a);
                for (i, r) in self.tray_rects().iter().enumerate() {
                    let sel = i == self.food_sel;
                    if sel { self.rr_fill(*r, r.h / 2.0, Color::new(0.37, 0.94, 1.0, 0.16 * a)); }
                    let ft = &FOODS[i];
                    self.ui_txt_c(ft.icon, r.x + r.w / 2.0, r.y + r.h * 0.38, 15.0, alpha(hex(ft.cols[0]), a));
                    self.ui_txt_c(ft.name, r.x + r.w / 2.0, r.y + r.h * 0.76, 8.5, alpha(if sel { cyan } else { fg }, (if sel { 1.0 } else { 0.6 }) * a));
                }
            }

            // "+"-Knopf
            for (r, _, label, _) in self.buttons() {
                self.chip(r, r.w / 2.0, false, a);
                self.ui_txt_c(&label, r.x + r.w / 2.0, r.y + r.h / 2.0, 24.0, alpha(fg, 0.85 * a));
            }
        }

        // Futter, das gerade aus der Leiste gezogen wird
        if let Some(p) = &self.ptr {
            if let (PtrTarget::Tray(i), true) = (p.target, p.drag) {
                let (mx, my) = mouse_position();
                self.ui_txt_c(FOODS[i].icon, mx, my - 22.0, 20.0, hex(FOODS[i].cols[0]));
            }
        }

        // Tiefenleiste (dezent)
        let br = self.bar_rect();
        let k = 0.35 + 0.65 * a;
        draw_rectangle(br.x + br.w / 2.0 - 1.0, br.y, 2.0, br.h, Color::new(0.6, 0.85, 1.0, 0.12 * k));
        let t = cl((self.cam_y - self.min_cam()) / (self.max_cam() - self.min_cam()), 0.0, 1.0);
        let ky = br.y + t * (br.h - 26.0);
        self.rr_fill(Rect::new(br.x + br.w / 2.0 - 3.0, ky, 6.0, 26.0), 3.0, alpha(cyan, 0.8 * k));

        // Namensfeld (nur nativ – im Browser übernimmt ein HTML-Feld, damit die Handy-Tastatur kommt)
        if let Some(n) = &self.namer {
            if !n.web {
                let (r, ok, rel) = self.namer_rects(n.id);
                self.rr_fill(r, 12.0, Color::new(0.02, 0.07, 0.12, 0.9));
                self.rr_stroke(r, 12.0, cyan, 1.5);
                self.ui_txt("NAME", r.x + 12.0, r.y + 14.0, 10.0, cyan);
                self.rr_fill(Rect::new(r.x + 10.0, r.y + 24.0, r.w - 20.0, 30.0), 8.0, Color::new(1., 1., 1., 0.06));
                let caret = if (self.t * 2.0) as i32 % 2 == 0 { "_" } else { " " };
                self.ui_txt(&format!("{}{}", n.text, caret), r.x + 16.0, r.y + 39.0, 15.0, fg);
                self.chip(ok, 14.0, true, 1.0);
                self.ui_txt_c("ok", ok.x + ok.w / 2.0, ok.y + ok.h / 2.0, 13.0, fg);
                if let Some(rel) = rel {
                    self.chip(rel, 14.0, false, 1.0);
                    self.ui_txt_c("freilassen", rel.x + rel.w / 2.0, rel.y + rel.h / 2.0, 13.0, hex(0xffb0c8));
                }
            }
        }
    }

    fn namer_rects(&self, id: u32) -> (Rect, Rect, Option<Rect>) {
        let (x, y, _, h) = self.ent_box(id).unwrap_or((self.w / 2.0, self.cam_y + self.h / 2.0, 0.0, 0.0));
        let (w, hh) = (220.0, 100.0);
        let sx = cl(x - w / 2.0, 12.0, self.w - w - 12.0);
        let mut sy = y - self.cam_y - h / 2.0 - hh - self.fs * 1.6;
        if sy < 56.0 { sy = y - self.cam_y + h / 2.0 + self.fs; }
        let sy = cl(sy, 12.0, self.h - hh - 12.0);
        let r = Rect::new(sx, sy, w, hh);
        let ok = Rect::new(sx + 10.0, sy + 62.0, 60.0, 28.0);
        let is_fish = self.fish.iter().any(|f| f.id == id);
        let rel = if is_fish { Some(Rect::new(sx + 78.0, sy + 62.0, 132.0, 28.0)) } else { None };
        (r, ok, rel)
    }

    /* ---------- Eingabe ---------- */
    fn open_namer(&mut self, id: u32) {
        if self.namer.as_ref().map(|n| n.id) == Some(id) { return; }
        self.close_namer(true);
        let name = self.ent_name(id).unwrap_or_default();
        self.set_hold(id, true);
        self.hovered = None;
        let web = store::namer_supported();
        if web {
            if let Some((x, y, _, h)) = self.ent_box(id) {
                let is_fish = self.fish.iter().any(|f| f.id == id);
                store::namer_open(&name, x, y - self.cam_y - h / 2.0, if is_fish { 0 } else { 1 });
            }
        }
        self.namer = Some(Namer { id, text: name, web });
    }
    fn close_namer(&mut self, keep: bool) {
        if let Some(n) = self.namer.take() {
            let v: String = n.text.trim().chars().take(18).collect();
            if keep && !v.is_empty() { self.set_name(n.id, v); self.save(); }
            self.set_hold(n.id, false);
            self.selected = Some(n.id);
            self.sel_t = 2.5;
            if n.web { store::namer_close(); }
        }
    }
    fn release_fish(&mut self, id: u32) {
        self.namer = None;
        if let Some(i) = self.fish.iter().position(|f| f.id == id) {
            let f = self.fish.remove(i);
            self.pop(format!("tschüss {}", f.name), f.x, f.y - self.fs, Some(hex(0xffd0e0)));
            for _ in 0..5 { let x = f.x + rf(-self.fs, self.fs); self.bubble(x, f.y, true); }
        }
        if self.selected == Some(id) { self.selected = None; }
        if self.hovered == Some(id) { self.hovered = None; }
        self.save();
    }

    fn do_action(&mut self, a: Action) {
        match a {
            Action::AddFish => {
                let yc = cl(self.cam_y + self.h / 2.0, self.fs * 3.0, self.d - self.fs * 3.0);
                let f = yc / self.d;
                let z = if f < 0.33 { 0 } else if f < 0.66 { 1 } else { 2 };
                let (za, zb) = self.zr(z);
                let sps: Vec<usize> = (0..SPECIES.len()).filter(|&i| SPECIES[i].zone == z).collect();
                let y = cl(yc, za, zb);
                let x = rf(self.x_min_at(y).max(self.w * 0.3), self.w * 0.85);
                self.make_fish(pick(&sps), None, None, None, Some((x, y)));
                let (id, name) = { let f = self.fish.last().unwrap(); (f.id, f.name.clone()) };
                self.pop(format!("*plopp* {name}"), x, y - self.fs * 1.4, Some(hex(0x7ff3ff)));
                self.selected = Some(id);
                self.sel_t = 3.0;
                while self.fish.len() > 20 { self.fish.remove(0); }
                self.save();
            }
            Action::Names => { self.show_all = !self.show_all; self.save(); }
            Action::Mode => {
                if self.mode_real { self.p0 = self.phase - self.t / 240.0; }
                self.mode_real = !self.mode_real;
                self.save();
            }
            Action::Fullscreen => {
                self.fullscreen = !self.fullscreen;
                set_fullscreen(self.fullscreen);
            }
        }
    }

    fn input(&mut self) {
        let (mx, my) = mouse_position();
        let now = get_time();
        if !touches().is_empty() { self.touch_mode = true; }

        // Mausrad
        let (_, wy) = mouse_wheel();
        if wy != 0.0 {
            let step = if wy.abs() < 5.0 { wy * 60.0 } else { wy };
            self.cam_y -= step;
            self.cam_v = 0.0;
            self.clamp_cam();
            self.idle = 0.0;
        }

        // Tastatur
        let typing = self.namer.as_ref().map(|n| !n.web).unwrap_or(false);
        if typing {
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && c != '|' {
                    if let Some(n) = &mut self.namer { if n.text.chars().count() < 18 { n.text.push(c); } }
                }
            }
            if is_key_pressed(KeyCode::Backspace) { if let Some(n) = &mut self.namer { n.text.pop(); } }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) { self.close_namer(true); }
            if is_key_pressed(KeyCode::Escape) { self.close_namer(false); }
        } else {
            while get_char_pressed().is_some() {}
            if is_key_pressed(KeyCode::Space) && self.tray_on { let x = rf(self.w * 0.3, self.w * 0.9); self.feed(self.food_sel, x); }
            if is_key_pressed(KeyCode::T) { self.tray_on = !self.tray_on; self.save(); }
            if is_key_pressed(KeyCode::Z) { self.do_action(Action::Mode); }
            if is_key_pressed(KeyCode::Down) { self.cam_y += self.fs * 3.0; self.clamp_cam(); }
            if is_key_pressed(KeyCode::Up) { self.cam_y -= self.fs * 3.0; self.clamp_cam(); }
            if is_key_pressed(KeyCode::PageDown) { self.cam_y += self.h * 0.8; self.clamp_cam(); }
            if is_key_pressed(KeyCode::PageUp) { self.cam_y -= self.h * 0.8; self.clamp_cam(); }
            if is_key_pressed(KeyCode::Home) { self.cam_y = self.min_cam(); }
            if is_key_pressed(KeyCode::End) { self.cam_y = self.max_cam(); }
            if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::F11) { self.do_action(Action::Fullscreen); }
            if is_key_pressed(KeyCode::N) { self.do_action(Action::Names); }
            if is_key_pressed(KeyCode::KpAdd) || is_key_pressed(KeyCode::Equal) { self.do_action(Action::AddFish); }
            for (i, k) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4].iter().enumerate() {
                if is_key_pressed(*k) { self.food_sel = i; if !self.tray_on { self.tray_on = true; self.save(); } }
            }
        }

        // Browser-Namensfeld abfragen
        if let Some(n) = &self.namer {
            if n.web {
                let id = n.id;
                match store::namer_poll() {
                    store::Poll::None => {}
                    store::Poll::Cancel => { self.close_namer(false); self.namer_cool = 0.3; }
                    store::Poll::Release => { self.set_hold(id, false); self.release_fish(id); self.namer_cool = 0.3; }
                    store::Poll::Name(s) => { if let Some(n) = &mut self.namer { n.text = s; } self.close_namer(true); self.namer_cool = 0.3; }
                }
            }
        }

        // Rechtsklick = umbenennen
        if is_mouse_button_pressed(MouseButton::Right) {
            if let Some(id) = self.hit(mx, my) { self.open_namer(id); }
        }

        // Hover (nur Maus)
        if self.ptr.is_none() && !self.touch_mode {
            self.hovered = if self.namer.is_some() { None } else { self.hit(mx, my) };
        }
        self.pointer = if !self.touch_mode && self.ptr.is_none() && self.namer.is_none() && mx > 0.0 && my > 0.0 && mx < self.w && my < self.h {
            Some((mx, my + self.cam_y))
        } else { None };
        if get_last_key_pressed().is_some() { self.idle = 0.0; }
        // Mausbewegung hält die Oberfläche sichtbar und verhindert den Rundflug
        if (mx - self.last_mouse.0).abs() + (my - self.last_mouse.1).abs() > 2.0 { self.idle = 0.0; self.last_mouse = (mx, my); }

        if is_mouse_button_pressed(MouseButton::Left) {
            self.idle_before = self.idle;
            self.idle = 0.0;
            store::wake();
            let mut target = PtrTarget::World;
            let mut consumed = self.namer_cool > 0.0;
            if let Some(n) = &self.namer {
                if !n.web {
                    let (r, ok, rel) = self.namer_rects(n.id);
                    if ok.contains(vec2(mx, my)) { self.close_namer(true); consumed = true; target = PtrTarget::Namer; }
                    else if rel.map(|r| r.contains(vec2(mx, my))).unwrap_or(false) { let id = n.id; self.release_fish(id); consumed = true; target = PtrTarget::Namer; }
                    else if r.contains(vec2(mx, my)) { consumed = true; target = PtrTarget::Namer; }
                    else { self.close_namer(true); consumed = true; }
                } else { self.close_namer(true); consumed = true; }
            }
            let was_visible = self.idle_before < 4.5;
            if target == PtrTarget::World && was_visible {
                if self.toggle_rect().contains(vec2(mx, my)) {
                    target = PtrTarget::Toggle;
                } else if let Some(i) = self.tray_rects().iter().position(|r| r.contains(vec2(mx, my))) {
                    self.food_sel = i;
                    target = PtrTarget::Tray(i);
                } else if self.bar_rect().contains(vec2(mx, my)) {
                    target = PtrTarget::Bar;
                } else if self.ui_visible() {
                    if let Some(bi) = self.buttons().iter().position(|b| b.0.contains(vec2(mx, my))) { target = PtrTarget::Button(bi); }
                }
            }
            self.cam_v = 0.0;
            self.ptr = Some(Ptr { sx: mx, sy: my, last_y: my, last_t: now, vy: 0.0, drag: false, consumed, t0: now, target });
        }

        let mut long_press: Option<(f32, f32)> = None;
        let bar = self.bar_rect();
        let (min_c, max_c) = (self.min_cam(), self.max_cam());
        if let Some(p) = &mut self.ptr {
            if is_mouse_button_down(MouseButton::Left) {
                if !p.drag && ((mx - p.sx).powi(2) + (my - p.sy).powi(2)).sqrt() > 8.0 { p.drag = true; }
                match p.target {
                    PtrTarget::World => {
                        if p.drag {
                            let ddy = my - p.last_y;
                            self.cam_y -= ddy;
                            let dtm = ((now - p.last_t) as f32).max(0.001);
                            p.vy = (-ddy / dtm) * 0.7 + p.vy * 0.3;
                            p.last_y = my;
                            p.last_t = now;
                        } else if !p.consumed && now - p.t0 > 0.52 {
                            p.consumed = true;
                            long_press = Some((p.sx, p.sy));
                        }
                    }
                    PtrTarget::Bar => {
                        let t = cl((my - bar.y) / bar.h, 0.0, 1.0);
                        self.cam_y = min_c + (max_c - min_c) * t;
                    }
                    _ => {}
                }
            }
        }
        self.clamp_cam();
        if let Some((x, y)) = long_press {
            if let Some(id) = self.hit(x, y) { self.open_namer(id); }
        }

        if is_mouse_button_released(MouseButton::Left) {
            if let Some(p) = self.ptr.take() {
                match p.target {
                    PtrTarget::World => {
                        if p.drag { self.cam_v = cl(p.vy, -4000.0, 4000.0); }
                        else if !p.consumed {
                            if let Some(id) = self.hit(mx, my) { self.selected = Some(id); self.sel_t = 3.0; }
                            else if self.tray_on { self.feed(self.food_sel, mx); self.scare(mx, my + self.cam_y); }
                            else { self.bubble(mx, my + self.cam_y, true); }
                        }
                    }
                    PtrTarget::Toggle => {
                        if self.toggle_rect().contains(vec2(mx, my)) { self.tray_on = !self.tray_on; self.save(); }
                    }
                    PtrTarget::Tray(i) => {
                        if p.drag && !self.tray_rects().iter().any(|r| r.contains(vec2(mx, my))) { self.feed(i, mx); }
                    }
                    PtrTarget::Button(bi) => {
                        let bs = self.buttons();
                        if let Some(b) = bs.get(bi) { if b.0.contains(vec2(mx, my)) { let a = b.1; self.do_action(a); } }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn conf() -> Conf {
    Conf {
        window_title: "ASCII Meer".to_owned(),
        window_width: 1100,
        window_height: 760,
        high_dpi: true,
        window_resizable: true,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    macroquad::rand::srand((miniquad::date::now() * 1000.0) as u64);
    let mut app = App::new();
    let (mut lw, mut lh) = (screen_width(), screen_height());
    loop {
        if screen_width() != lw || screen_height() != lh {
            lw = screen_width();
            lh = screen_height();
            app.layout();
        }
        app.safe = store::safe_insets();
        let dt = get_frame_time().min(0.05);
        app.t += dt;
        app.input();
        app.update(dt);
        app.render();
        next_frame().await;
    }
}
