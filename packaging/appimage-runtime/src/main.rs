//! Minimale AppImage-Typ-2-Startdatei.
//!
//! Eine AppImage-Datei besteht aus dieser (statisch gelinkten) Startdatei, direkt gefolgt von einem Squashfs-Abbild.
//! Die Startdatei findet das Abbild über die ELF-Abschnittstabelle, entpackt es OHNE FUSE in den Cache-Ordner
//! und startet `AppRun`. Das funktioniert auf jedem Linux, auch ohne FUSE und auch auf NixOS.
//!
//! Unterstützte Schalter (wie beim offiziellen Runtime): --appimage-extract, --appimage-offset,
//! --appimage-version, --appimage-help, --appimage-extract-and-run. Alle anderen Argumente gehen an die Anwendung.

use backhand::{FilesystemReader, InnerNode};
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const VERSION: &str = "ascii-meer-runtime 0.1 (AppImage type 2, ohne FUSE)";

fn fail(msg: &str) -> ! {
    eprintln!("AppImage: {msg}");
    std::process::exit(127);
}

/// Squashfs-Beginn = Ende der ELF-Abschnittstabelle (gleiche Regel wie beim offiziellen AppImage-Runtime).
fn squashfs_offset(f: &mut File) -> io::Result<u64> {
    let mut h = [0u8; 64];
    f.seek(SeekFrom::Start(0))?;
    f.read_exact(&mut h)?;
    if &h[0..4] != b"\x7fELF" || h[4] != 2 || h[5] != 1 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "kein 64-Bit-ELF"));
    }
    let shoff = u64::from_le_bytes(h[0x28..0x30].try_into().unwrap());
    let shentsize = u16::from_le_bytes(h[0x3A..0x3C].try_into().unwrap()) as u64;
    let shnum = u16::from_le_bytes(h[0x3C..0x3E].try_into().unwrap()) as u64;
    Ok(shoff + shentsize * shnum)
}

/// Nur sichere, relative Pfade innerhalb des Zielordners zulassen (kein "..", kein absoluter Pfad).
fn safe_rel(p: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(n) => out.push(n),
            Component::RootDir | Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

fn extract(exe: &Path, dest: &Path) -> Result<(), String> {
    let mut f = File::open(exe).map_err(|e| format!("kann {} nicht öffnen: {e}", exe.display()))?;
    let off = squashfs_offset(&mut f).map_err(|e| format!("ungültige Datei: {e}"))?;
    let fs_reader = FilesystemReader::from_reader_with_offset(BufReader::new(f), off).map_err(|e| format!("Squashfs nicht lesbar: {e}"))?;
    fs::create_dir_all(dest).map_err(|e| format!("kann {} nicht anlegen: {e}", dest.display()))?;

    let mut dirs: Vec<(PathBuf, u32)> = vec![];
    for node in fs_reader.files() {
        let Some(rel) = safe_rel(&node.fullpath) else { return Err(format!("unsicherer Pfad im Abbild: {}", node.fullpath.display())) };
        if rel.as_os_str().is_empty() { continue; }
        let target = dest.join(&rel);
        let mode = node.header.permissions as u32 & 0o7777;
        match &node.inner {
            InnerNode::Dir(_) => {
                fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
                dirs.push((target, mode));
            }
            InnerNode::File(file) => {
                if let Some(parent) = target.parent() { fs::create_dir_all(parent).ok(); }
                let mut out = File::create(&target).map_err(|e| format!("{}: {e}", target.display()))?;
                let mut rd = fs_reader.file(&file.basic).reader();
                io::copy(&mut rd, &mut out).map_err(|e| format!("{}: {e}", target.display()))?;
                fs::set_permissions(&target, fs::Permissions::from_mode(mode | 0o200)).ok();
            }
            InnerNode::Symlink(l) => {
                if let Some(parent) = target.parent() { fs::create_dir_all(parent).ok(); }
                let _ = fs::remove_file(&target);
                symlink(&l.link, &target).map_err(|e| format!("{}: {e}", target.display()))?;
            }
            _ => {}
        }
    }
    // Ordnerrechte erst am Ende setzen (sonst könnten schreibgeschützte Ordner das Entpacken stören)
    for (d, m) in dirs.into_iter().rev() {
        fs::set_permissions(&d, fs::Permissions::from_mode((m | 0o700) & 0o7755)).ok();
    }
    Ok(())
}

fn cache_dir(exe: &Path) -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(std::env::temp_dir);
    // Schlüssel aus Größe + Änderungszeit: neue Version = neuer Ordner
    let key = fs::metadata(exe).map(|m| {
        let t = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        format!("{:x}-{:x}", m.len(), t)
    }).unwrap_or_else(|_| "0".into());
    base.join("appimage-ascii-meer").join(key)
}

fn main() {
    let exe = fs::read_link("/proc/self/exe").unwrap_or_else(|_| fail("kann eigenen Pfad nicht bestimmen"));
    let args: Vec<String> = std::env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("--appimage-version") => { println!("{VERSION}"); return; }
        Some("--appimage-help") => {
            println!("{VERSION}\n  --appimage-extract    entpackt nach ./squashfs-root\n  --appimage-offset     gibt den Squashfs-Beginn aus\n  --appimage-version    Version\n  alle anderen Argumente gehen an die Anwendung");
            return;
        }
        Some("--appimage-offset") => {
            let mut f = File::open(&exe).unwrap_or_else(|e| fail(&e.to_string()));
            println!("{}", squashfs_offset(&mut f).unwrap_or_else(|e| fail(&e.to_string())));
            return;
        }
        Some("--appimage-extract") => {
            extract(&exe, Path::new("squashfs-root")).unwrap_or_else(|e| fail(&e));
            return;
        }
        _ => {}
    }

    let dir = cache_dir(&exe);
    let done = dir.join(".entpackt");
    if !done.exists() {
        let tmp = dir.with_extension(format!("tmp{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        if let Err(e) = extract(&exe, &tmp) { let _ = fs::remove_dir_all(&tmp); fail(&e); }
        let _ = fs::write(tmp.join(".entpackt"), b"");
        let _ = fs::remove_dir_all(&dir);
        if fs::rename(&tmp, &dir).is_err() && !done.exists() { fail("kann Cache-Ordner nicht anlegen"); }
    }

    let apprun = dir.join("AppRun");
    let mut rest: Vec<String> = args.into_iter().skip(1).filter(|a| a != "--appimage-extract-and-run").collect();
    let err = Command::new(&apprun)
        .args(rest.drain(..))
        .env("APPIMAGE", &exe)
        .env("APPDIR", &dir)
        .env("ARGV0", std::env::args().next().unwrap_or_default())
        .exec();
    fail(&format!("kann {} nicht starten: {err}", apprun.display()));
}
