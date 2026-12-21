//! Lili Pet — 狸哩原画关节版 Windows 桌面宠
//!
//! * transparent / frameless / always-on-top / skip-taskbar window
//! * global low-level keyboard hook (`WH_KEYBOARD_LL`) on a dedicated thread with its own
//!   message loop — never swallows or delays a keystroke, only mirrors `key-event` to the UI
//! * system tray: 缩放 50/75/100/125%, 透明度 100/85/70%, 鼠标穿透, 开机自启, 退出
//! * autostart via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`reg.exe`, no console)

use std::sync::Mutex;

use serde::Serialize;
use tauri::menu::{
    CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder,
};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State};

/// Full illustration canvas (pixels). The window is resized to `canvas * scale`.
const CANVAS_W: f64 = 1086.0;
const CANVAS_H: f64 = 1448.0;

const REG_RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const REG_VALUE_NAME: &str = "LiliPet";
const TRAY_ID: &str = "lili-tray";

// ---------------------------------------------------------------------------
// Settings shared with the frontend
// ---------------------------------------------------------------------------
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PetSettings {
    scale: f64,
    opacity: f64,
    click_through: bool,
    autostart: bool,
}

struct AppState {
    settings: Mutex<PetSettings>,
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> PetSettings {
    state.settings.lock().unwrap().clone()
}

fn broadcast(app: &AppHandle) {
    if let Ok(s) = app.state::<AppState>().settings.lock() {
        let _ = app.emit("pet-settings", s.clone());
    }
}

fn apply_scale(app: &AppHandle, scale: f64) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_size(LogicalSize::new(
            (CANVAS_W * scale).round(),
            (CANVAS_H * scale).round(),
        ));
    }
}

/// First launch: park the pet at the bottom-right of the primary monitor, just above the taskbar.
fn place_window_default(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let w = CANVAS_W * 0.5;
        let h = CANVAS_H * 0.5;
        if let Ok(Some(mon)) = win.primary_monitor() {
            let sf = mon.scale_factor();
            let ml_w = mon.size().width as f64 / sf;
            let ml_h = mon.size().height as f64 / sf;
            let x = (ml_w - w - 24.0).max(0.0);
            let y = (ml_h - h - 72.0).max(0.0);
            let _ = win.set_position(LogicalPosition::new(x, y));
        }
    }
}

// ---------------------------------------------------------------------------
// Autostart:  HKCU\Software\Microsoft\Windows\CurrentVersion\Run  /v LiliPet
// ---------------------------------------------------------------------------
#[cfg(windows)]
mod autostart {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    use super::{REG_RUN_KEY, REG_VALUE_NAME};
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
        let status = if enable {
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
                .map(|o| o.status.success() || is_disabled_error(&o))
                .unwrap_or(false)
        };
        status
    }

    // deleting an entry that does not exist is fine
    fn is_disabled_error(o: &std::process::Output) -> bool {
        let text = String::from_utf8_lossy(&o.stderr).to_lowercase()
            + &String::from_utf8_lossy(&o.stdout).to_lowercase();
        text.contains("unable to find") || text.contains("找不到")
    }
}

#[cfg(not(windows))]
mod autostart {
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set_enabled(_enable: bool) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// Global low-level keyboard hook (Windows only)
// ---------------------------------------------------------------------------
#[cfg(windows)]
mod keyboard {
    use std::cell::RefCell;

    use serde::Serialize;
    use tauri::Emitter;
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::KBDLLHOOKSTRUCT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        UnhookWindowsHookEx, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
        WM_SYSKEYUP,
    };

    use super::AppHandle;

    thread_local! {
        static HOOK_APP: RefCell<Option<AppHandle>> = const { RefCell::new(None) };
    }

    #[derive(Clone, Serialize)]
    struct KeyEvent {
        side: &'static str,
        vk: u32,
        down: bool,
    }

    /// Spawns the dedicated hook thread; it installs the hook and pumps its message loop
    /// forever. The callback only mirrors the event and always chains to the next hook,
    /// so no keystroke is ever blocked or delayed.
    pub fn start(app: AppHandle) {
        std::thread::Builder::new()
            .name("lili-key-hook".into())
            .spawn(move || unsafe {
                HOOK_APP.with(|slot| *slot.borrow_mut() = Some(app));
                let hmod = GetModuleHandleW(std::ptr::null());
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), hmod, 0);
                if hook.is_null() {
                    return;
                }
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                UnhookWindowsHookEx(hook);
            })
            .ok();
    }

    unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 && lparam != 0 {
            let kb = std::ptr::read_unaligned(lparam as *const KBDLLHOOKSTRUCT);
            let msg = wparam as u32;
            let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
            if down || up {
                let vk = kb.vkCode;
                let ev = KeyEvent {
                    side: key_side(vk),
                    vk,
                    down,
                };
                HOOK_APP.with(|slot| {
                    if let Some(app) = slot.borrow().as_ref() {
                        let _ = app.emit("key-event", ev);
                    }
                });
            }
        }
        CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
    }

    /// Which hand types this VK code: left half / right half of the keyboard / both.
    fn key_side(vk: u32) -> &'static str {
        match vk {
            // Space and Enter tap both arms
            0x20 | 0x0D => "both",
            // left hand cluster: ` 1-5 QWERTY ASDFG ZXCVB + Tab Caps LShift LCtrl LAlt LWin Esc
            0xC0 | 0x31..=0x35 | 0x51 | 0x57 | 0x45 | 0x52 | 0x54 | 0x41 | 0x53 | 0x44 | 0x46
            | 0x47 | 0x5A | 0x58 | 0x43 | 0x56 | 0x42 | 0x09 | 0x14 | 0xA0 | 0xA2 | 0xA4
            | 0x5B | 0x1B => "left",
            // right hand cluster: 6-0 YUIOP HJKL NM - = [ ] \ ; ' / Backspace RShift RCtrl RAlt RWin
            0x36..=0x39 | 0x30 | 0x59 | 0x55 | 0x49 | 0x4F | 0x50 | 0x48 | 0x4A | 0x4B | 0x4C
            | 0x4E | 0x4D | 0xBD | 0xBB | 0xDB | 0xDD | 0xDC | 0xBA | 0xDE | 0xBF | 0xBC | 0xBE
            | 0x08 | 0xA1 | 0xA3 | 0xA5 | 0x5C => "right",
            _ => "left",
        }
    }

    #[allow(dead_code)]
    fn _assert_struct(_: KBDLLHOOKSTRUCT) {}
}

#[cfg(not(windows))]
mod keyboard {
    use super::AppHandle;
    pub fn start(_app: AppHandle) {}
}

// ---------------------------------------------------------------------------
// Tray menu (rebuilt from current settings so checkmarks can never drift)
// ---------------------------------------------------------------------------
fn build_menu(handle: &AppHandle, s: &PetSettings) -> tauri::Result<Menu<tauri::Wry>> {
    let scale_defs: [(f64, &str); 4] = [(0.5, "50%"), (0.75, "75%"), (1.0, "100%"), (1.25, "125%")];
    let mut scale_sub = SubmenuBuilder::new(handle, "缩放");
    for (val, label) in scale_defs {
        let item = CheckMenuItemBuilder::with_id(
            format!("scale-{}", (val * 100.0).round() as i32),
            label,
        )
        .checked((val - s.scale).abs() < 1e-6)
        .build(handle)?;
        scale_sub = scale_sub.item(&item);
    }
    let scale_sub = scale_sub.build()?;

    let opacity_defs: [(f64, &str); 3] = [(1.0, "100%"), (0.85, "85%"), (0.7, "70%")];
    let mut opacity_sub = SubmenuBuilder::new(handle, "透明度");
    for (val, label) in opacity_defs {
        let item = CheckMenuItemBuilder::with_id(
            format!("opacity-{}", (val * 100.0).round() as i32),
            label,
        )
        .checked((val - s.opacity).abs() < 1e-6)
        .build(handle)?;
        opacity_sub = opacity_sub.item(&item);
    }
    let opacity_sub = opacity_sub.build()?;

    let click_item = CheckMenuItemBuilder::with_id("toggle-clickthrough", "鼠标穿透")
        .checked(s.click_through)
        .build(handle)?;
    let autostart_item = CheckMenuItemBuilder::with_id("toggle-autostart", "开机自启")
        .checked(s.autostart)
        .build(handle)?;
    let quit_item = MenuItemBuilder::with_id("quit", "退出").build(handle)?;
    let sep1 = PredefinedMenuItem::separator(handle)?;
    let sep2 = PredefinedMenuItem::separator(handle)?;

    MenuBuilder::new(handle)
        .item(&scale_sub)
        .item(&opacity_sub)
        .item(&sep1)
        .item(&click_item)
        .item(&autostart_item)
        .item(&sep2)
        .item(&quit_item)
        .build()
}

fn refresh_menu(app: &AppHandle) {
    let s = match app.state::<AppState>().settings.lock() {
        Ok(g) => g.clone(),
        Err(_) => return,
    };
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_menu(app, &s) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn build_tray(_app: &mut tauri::App, handle: &AppHandle, initial: &PetSettings) -> tauri::Result<()> {
    let menu = build_menu(handle, initial)?;
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("狸哩桌宠 · Lili Pet")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().0.clone();
            handle_menu(app, &id);
        })
        .on_tray_icon_event(|tray, event| {
            // double-click the tray icon -> bring the pet back to front
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
        });
    if let Some(icon) = handle.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(handle)?;
    Ok(())
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "quit" => {
            app.exit(0);
            return;
        }
        "toggle-clickthrough" => {
            let new_val = {
                let state = app.state::<AppState>();
                let mut s = state.settings.lock().unwrap();
                s.click_through = !s.click_through;
                s.click_through
            };
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_ignore_cursor_events(new_val);
            }
        }
        "toggle-autostart" => {
            let want = {
                let state = app.state::<AppState>();
                !state.settings.lock().unwrap().autostart
            };
            let _ok = autostart::set_enabled(want);
            // read back the real registry state so the menu never lies
            let actual = autostart::is_enabled();
            {
                let state = app.state::<AppState>();
                state.settings.lock().unwrap().autostart = actual;
            }
        }
        other => {
            if let Some(num) = other.strip_prefix("scale-") {
                if let Ok(pct) = num.parse::<f64>() {
                    let scale = pct / 100.0;
                    {
                        let state = app.state::<AppState>();
                        state.settings.lock().unwrap().scale = scale;
                    }
                    apply_scale(app, scale);
                } else {
                    return;
                }
            } else if let Some(num) = other.strip_prefix("opacity-") {
                if let Ok(pct) = num.parse::<f64>() {
                    let op = pct / 100.0;
                    {
                        let state = app.state::<AppState>();
                        state.settings.lock().unwrap().opacity = op;
                    }
                } else {
                    return;
                }
            } else {
                return;
            }
        }
    }
    refresh_menu(app);
    broadcast(app);
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial = PetSettings {
        scale: 0.5,
        opacity: 1.0,
        click_through: false,
        autostart: autostart::is_enabled(),
    };

    tauri::Builder::default()
        .manage(AppState {
            settings: Mutex::new(initial.clone()),
        })
        .invoke_handler(tauri::generate_handler![get_settings])
        .setup(move |app| {
            let handle = app.handle().clone();
            build_tray(app, &handle, &initial)?;
            place_window_default(&handle);
            keyboard::start(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Lili Pet");
}
