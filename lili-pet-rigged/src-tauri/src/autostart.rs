//! 开机自启 via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` /v LiliKey.
//!
//! Uses `reg.exe` with CREATE_NO_WINDOW (no extra console flash) and reads the real
//! registry state back so the tray checkmark can never lie.

#[cfg(windows)]
mod imp {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const REG_RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    const REG_VALUE_NAME: &str = "LiliKey";
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub fn is_enabled() -> bool {
        Command::new("reg")
            .args(["query", REG_RUN_KEY, "/v", REG_VALUE_NAME])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    pub fn set_enabled(enable: bool) -> bool {
        if enable {
            let exe = std::env::current_exe()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            // `reg add` needs the exe path quoted inside the /d value
            let quoted = format!("\"{}\"", exe);
            Command::new("reg")
                .args([
                    "add",
                    REG_RUN_KEY,
                    "/v",
                    REG_VALUE_NAME,
                    "/t",
                    "REG_SZ",
                    "/d",
                    quoted.as_str(),
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        } else {
            Command::new("reg")
                .args(["delete", REG_RUN_KEY, "/v", REG_VALUE_NAME, "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map(|o| o.status.success() || is_missing_error(&o))
                .unwrap_or(false)
        }
    }

    // deleting an entry that does not exist is fine
    fn is_missing_error(o: &std::process::Output) -> bool {
        let text = String::from_utf8_lossy(&o.stderr).to_lowercase()
            + &String::from_utf8_lossy(&o.stdout).to_lowercase();
        text.contains("unable to find") || text.contains("找不到")
    }
}

#[cfg(windows)]
pub use imp::{is_enabled, set_enabled};

#[cfg(not(windows))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_enabled(_enable: bool) -> bool {
    false
}
