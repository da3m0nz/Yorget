#![cfg_attr(not(windows), allow(dead_code))]
//! The Persian Layout keyboard (source in `keyboard/`), embedded in Yorget.
//!
//! Installing copies the layout DLL into System32 (and the WOW64 copy into
//! SysWOW64), registers it under `Keyboard Layouts`, and adds it to the
//! current user's Persian input methods.

use crate::installer::Outcome;

/// File name in System32.
pub const DLL: &str = "kbdfapl.dll";
/// Name shown in Windows settings and the language bar.
pub const LAYOUT_TEXT: &str = "Persian Layout";
/// Persian (Iran).
pub const LANG: &str = "0429";

// The layout DLLs found by build.rs: X64, ARM64 and WOW64, each an Option.
include!(concat!(env!("OUT_DIR"), "/keyboard_dlls.rs"));

/// True when this build of Yorget carries the layout for at least one CPU.
pub fn available() -> bool {
    X64.is_some() || ARM64.is_some()
}

#[cfg(not(windows))]
pub fn install(log: &dyn Fn(String)) -> Outcome {
    log("    نصب کیبورد فقط روی ویندوز ممکن است.".into());
    Outcome::Failed
}

#[cfg(windows)]
pub fn install(log: &dyn Fn(String)) -> Outcome {
    match win::install(log) {
        Ok(o) => o,
        Err(e) => {
            log(format!("    خطا: {e}"));
            Outcome::Failed
        }
    }
}

/// The registry subkey name for layout number `n`: a0000429, a0010429, ...
pub fn klid(n: u8) -> String {
    format!("a0{n:02x}{LANG}")
}

/// Next free "Layout Id": one above the highest in use.
pub fn next_layout_id(used: &[u16]) -> u16 {
    used.iter().copied().max().map_or(0x00c0, |m| m.saturating_add(1).max(0x00c0))
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::io;
    use std::path::{Path, PathBuf};
    use winreg::enums::*;
    use winreg::{RegKey, RegValue};

    const LAYOUTS: &str = r"SYSTEM\CurrentControlSet\Control\Keyboard Layouts";

    pub fn install(log: &dyn Fn(String)) -> io::Result<Outcome> {
        let arch = native_arch();
        let main = match arch.as_str() {
            "AMD64" => X64,
            "ARM64" => ARM64,
            _ => None,
        };
        let Some(main) = main else {
            log(format!("    فایل کیبورد برای این نوع ویندوز ({arch}) در این نسخه یورگت نیست."));
            return Ok(Outcome::Failed);
        };

        let windir = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()));
        let mut changed = write_if_different(&windir.join("System32").join(DLL), main)?;
        let wow = windir.join("SysWOW64");
        if let (Some(bytes), true) = (WOW64, wow.is_dir()) {
            changed |= write_if_different(&wow.join(DLL), bytes)?;
        }

        let (klid, created) = register()?;
        changed |= created;
        log(format!("    چیدمان «{LAYOUT_TEXT}» با شناسه {klid} ثبت شد."));

        if add_to_user(&klid) {
            log("    به زبان فارسی کاربر اضافه شد. با Win+Space انتخابش کنید.".into());
        } else {
            log("    کیبورد نصب شد ولی به لیست زبان‌ها اضافه نشد. از تنظیمات زبان ویندوز، Persian و بعد Add a keyboard، «Persian Layout» را اضافه کنید.".into());
        }
        Ok(if changed { Outcome::Success } else { Outcome::AlreadyInstalled })
    }

    /// The real CPU of Windows (not of this process, which may be emulated).
    fn native_arch() -> String {
        RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
            .and_then(|k| k.get_value::<String, _>("PROCESSOR_ARCHITECTURE"))
            .unwrap_or_default()
            .to_uppercase()
    }

    /// Writes `bytes` to `path` unless it already holds them. A file in use
    /// is renamed out of the way first (Windows allows renaming a loaded DLL).
    fn write_if_different(path: &Path, bytes: &[u8]) -> io::Result<bool> {
        if std::fs::read(path).map(|b| b == bytes).unwrap_or(false) {
            return Ok(false);
        }
        if let Err(e) = std::fs::write(path, bytes) {
            if !path.exists() {
                return Err(e);
            }
            let old = path.with_extension(format!("old{}", std::process::id()));
            std::fs::rename(path, &old)?;
            std::fs::write(path, bytes)?;
        }
        Ok(true)
    }

    /// Finds our layout in the registry or adds it. Returns (KLID, created).
    fn register() -> io::Result<(String, bool)> {
        let layouts = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(LAYOUTS, KEY_ALL_ACCESS)?;
        let mut used_ids = Vec::new();
        let mut names = Vec::new();
        let mut existing = None;
        for name in layouts.enum_keys().flatten() {
            if let Ok(k) = layouts.open_subkey(&name) {
                let file: String = k.get_value("Layout File").unwrap_or_default();
                if file.eq_ignore_ascii_case(DLL) && existing.is_none() {
                    existing = Some(name.clone());
                }
                if let Some(id) = k.get_value::<String, _>("Layout Id").ok().and_then(|v| u16::from_str_radix(v.trim(), 16).ok()) {
                    used_ids.push(id);
                }
            }
            names.push(name.to_lowercase());
        }

        if let Some(klid) = existing {
            let (k, _) = layouts.create_subkey(&klid)?;
            set_values(&k, None)?;
            return Ok((klid, false));
        }
        let klid = (0..=255u8)
            .map(klid)
            .find(|k| !names.contains(k))
            .ok_or_else(|| io::Error::other("no free keyboard layout id"))?;
        let (k, _) = layouts.create_subkey(&klid)?;
        set_values(&k, Some(next_layout_id(&used_ids)))?;
        Ok((klid, true))
    }

    fn set_values(k: &RegKey, layout_id: Option<u16>) -> io::Result<()> {
        k.set_value("Layout File", &DLL)?;
        k.set_value("Layout Text", &LAYOUT_TEXT)?;
        let display = format!(r"@%SystemRoot%\system32\{DLL},-1000");
        let bytes = display.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        k.set_raw_value("Layout Display Name", &RegValue { bytes, vtype: REG_EXPAND_SZ })?;
        if let Some(id) = layout_id {
            k.set_value("Layout Id", &format!("{id:04x}"))?;
        }
        Ok(())
    }

    /// Adds the layout to the current user's input methods (input.dll).
    fn add_to_user(klid: &str) -> bool {
        use std::ffi::c_void;
        #[link(name = "kernel32")]
        extern "system" {
            fn LoadLibraryW(name: *const u16) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
        }
        type InstallLayoutOrTip = unsafe extern "system" fn(*const u16, u32) -> i32;

        let dll: Vec<u16> = "input.dll".encode_utf16().chain([0]).collect();
        let tip: Vec<u16> = format!("{LANG}:{}", klid.to_uppercase()).encode_utf16().chain([0]).collect();
        // SAFETY: plain Win32 calls with null-terminated strings; the function
        // pointer is checked for null and has the documented signature.
        unsafe {
            let module = LoadLibraryW(dll.as_ptr());
            if module.is_null() {
                return false;
            }
            let f = GetProcAddress(module, c"InstallLayoutOrTip".as_ptr().cast());
            if f.is_null() {
                return false;
            }
            let f: InstallLayoutOrTip = std::mem::transmute(f);
            f(tip.as_ptr(), 0) != 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klid_format() {
        assert_eq!(klid(0), "a0000429");
        assert_eq!(klid(1), "a0010429");
        assert_eq!(klid(0x1f), "a01f0429");
    }

    #[test]
    fn layout_ids() {
        assert_eq!(next_layout_id(&[]), 0x00c0);
        assert_eq!(next_layout_id(&[0x0001, 0x0028]), 0x00c0);
        assert_eq!(next_layout_id(&[0x00c0, 0x00d3]), 0x00d4);
    }
}
