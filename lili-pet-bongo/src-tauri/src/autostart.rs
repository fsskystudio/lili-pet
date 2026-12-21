//! Windows "开机自启" via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
//!
//! Writes a single `LiliPetBongo` string value pointing at the current executable,
//! and removes it when switched off. No admin rights required (per-user hive).

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "LiliPetBongo";

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// True when a `LiliPetBongo` value exists under the per-user Run key.
pub fn is_enabled() -> bool {
    unsafe {
        let sub = wide(RUN_KEY);
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) != ERROR_SUCCESS
        {
            return false;
        }
        let name = wide(VALUE_NAME);
        let mut ty: u32 = 0;
        let mut size: u32 = 0;
        let rc = RegQueryValueExW(
            hkey,
            name.as_ptr(),
            std::ptr::null(),
            &mut ty,
            std::ptr::null_mut(),
            &mut size,
        );
        RegCloseKey(hkey);
        rc == ERROR_SUCCESS
    }
}

/// Enable: register the current exe in the Run key. Disable: delete the value.
pub fn set_enabled(enable: bool) -> Result<(), String> {
    unsafe {
        let sub = wide(RUN_KEY);
        let mut hkey: HKEY = std::ptr::null_mut();
        let rc = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        );
        if rc != ERROR_SUCCESS {
            return Err(format!("RegCreateKeyExW failed with code {rc}"));
        }

        let name = wide(VALUE_NAME);
        let result = if enable {
            let exe = std::env::current_exe()
                .map_err(|e| format!("cannot resolve current executable: {e}"))?;
            let command = format!("\"{}\"", exe.display());
            let data = wide(&command);
            RegSetValueExW(
                hkey,
                name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * std::mem::size_of::<u16>()) as u32,
            )
        } else {
            // Deleting a value that does not exist is fine — treat as success.
            let _ = RegDeleteValueW(hkey, name.as_ptr());
            ERROR_SUCCESS
        };

        RegCloseKey(hkey);
        if result == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("registry update failed with code {result}"))
        }
    }
}
