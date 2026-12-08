//! Speichern, Zeitzone und Namensfeld – nativ über Dateien, im Browser über kleine JS-Funktionen (web/meer.js).

#[allow(dead_code)]
pub enum Poll {
    None,
    Cancel,
    Release,
    Name(String),
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::Poll;
    extern "C" {
        fn meer_storage_set(ptr: *const u8, len: u32);
        fn meer_storage_get(ptr: *mut u8, cap: u32) -> i32;
        fn meer_tz_offset() -> f64;
        fn meer_namer_open(ptr: *const u8, len: u32, x: f32, y: f32, kind: i32);
        fn meer_namer_close();
        fn meer_namer_poll(ptr: *mut u8, cap: u32) -> i32;
        fn meer_wake();
        fn meer_safe_inset(i: i32) -> f32;
    }
    /// Abstände zu Notch, Home-Leiste und runden Ecken (CSS env(safe-area-inset-*))
    pub fn safe_insets() -> [f32; 4] { unsafe { [meer_safe_inset(0), meer_safe_inset(1), meer_safe_inset(2), meer_safe_inset(3)] } }
    pub fn save(s: &str) { unsafe { meer_storage_set(s.as_ptr(), s.len() as u32) } }
    pub fn load() -> Option<String> {
        let mut buf = vec![0u8; 1 << 16];
        let n = unsafe { meer_storage_get(buf.as_mut_ptr(), buf.len() as u32) };
        if n <= 0 { return None; }
        buf.truncate(n as usize);
        String::from_utf8(buf).ok()
    }
    pub fn tz_offset_seconds() -> f64 { unsafe { meer_tz_offset() } }
    pub fn namer_supported() -> bool { true }
    pub fn namer_open(name: &str, x: f32, y: f32, kind: i32) { unsafe { meer_namer_open(name.as_ptr(), name.len() as u32, x, y, kind) } }
    pub fn namer_close() { unsafe { meer_namer_close() } }
    pub fn namer_poll() -> Poll {
        let mut buf = [0u8; 256];
        let n = unsafe { meer_namer_poll(buf.as_mut_ptr(), buf.len() as u32) };
        match n {
            -1 => Poll::Cancel,
            -2 => Poll::Release,
            n if n > 0 => Poll::Name(String::from_utf8_lossy(&buf[..n as usize]).into_owned()),
            _ => Poll::None,
        }
    }
    pub fn wake() { unsafe { meer_wake() } }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::Poll;
    use std::path::PathBuf;

    fn path() -> PathBuf {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("APPDATA"));
        match home {
            Some(h) => PathBuf::from(h).join(".ascii-meer-v2.txt"),
            None => PathBuf::from("ascii-meer-speicher.txt"),
        }
    }
    pub fn save(s: &str) { let _ = std::fs::write(path(), s); }
    pub fn load() -> Option<String> { std::fs::read_to_string(path()).ok() }
    /// Zeitzone über `date +%z` (Linux/macOS); sonst UTC.
    #[cfg(not(windows))]
    pub fn tz_offset_seconds() -> f64 {
        let out = std::process::Command::new("date").arg("+%z").output();
        if let Ok(o) = out {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if s.len() == 5 {
                let sign = if s.starts_with('-') { -1.0 } else { 1.0 };
                let h: f64 = s[1..3].parse().unwrap_or(0.0);
                let m: f64 = s[3..5].parse().unwrap_or(0.0);
                return sign * (h * 3600.0 + m * 60.0);
            }
        }
        0.0
    }

    /// Zeitzone unter Windows über GetTimeZoneInformation (Sekunden östlich von UTC).
    #[cfg(windows)]
    pub fn tz_offset_seconds() -> f64 {
        #[repr(C)]
        struct Tzi { bias: i32, std_name: [u16; 32], std_date: [u16; 8], std_bias: i32, dst_name: [u16; 32], dst_date: [u16; 8], dst_bias: i32 }
        extern "system" { fn GetTimeZoneInformation(p: *mut Tzi) -> u32; }
        let mut t = Tzi { bias: 0, std_name: [0; 32], std_date: [0; 8], std_bias: 0, dst_name: [0; 32], dst_date: [0; 8], dst_bias: 0 };
        let id = unsafe { GetTimeZoneInformation(&mut t) };
        let extra = if id == 2 { t.dst_bias } else { t.std_bias };
        -((t.bias + extra) as f64) * 60.0
    }
    pub fn namer_supported() -> bool { false }
    pub fn safe_insets() -> [f32; 4] { [0.0; 4] }
    pub fn namer_open(_: &str, _: f32, _: f32, _: i32) {}
    pub fn namer_close() {}
    pub fn namer_poll() -> Poll { Poll::None }
    pub fn wake() {}
}

pub use imp::*;
