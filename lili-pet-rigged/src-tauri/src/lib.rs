//! LiliKey — 狸哩磨砂玻璃桌面悬浮键盘 (Windows)
//!
//! * Transparent, frameless, always-on-top keyboard overlay window (820×320 logical,
//!   anchored bottom-center on first launch, draggable by the top bar / chassis).
//! * Global low-level keyboard + mouse hooks on a dedicated thread → `key-event` /
//!   `mouse-event` to the webview; never swallows input.
//! * System tray: 显示/隐藏, 穿透锁定 (Ctrl+Alt+L unlocks), 窗口置顶, 开机自启, 退出.
//! * Commands: get_app_state, set_ignore_cursor_events, set_always_on_top,
//!   toggle_autostart, set_window_scale.

use std::sync::Mutex;

use serde::Serialize;
use tauri::menu::{
    CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, PredefinedMenuItem,
};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, State,
};

mod autostart;
mod keymap;

#[cfg(windows)]
mod input_hook;
#[cfg(not(windows))]
mod input_hook {
    pub fn start(_app: tauri::AppHandle) {}
}

/// Logical window size at 100% scale.
const BASE_W: f64 = 820.0;
const BASE_H: f64 = 320.0;
const TRAY_ID: &str = "lili-key-tray";

/// Snapshot shared with the frontend (`app-state` event + command results).
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    click_through_locked: bool,
    always_on_top: bool,
    autostart: bool,
    scale: f64,
}

pub struct LiliKeyState {
    click_through: Mutex<bool>,
    always_on_top: Mutex<bool>,
    scale: Mutex<f64>,
}

fn snapshot_from_state(state: &State<'_, LiliKeyState>) -> AppSnapshot {
    let click_through_locked = *state.click_through.lock().unwrap();
    let always_on_top = *state.always_on_top.lock().unwrap();
    let scale = *state.scale.lock().unwrap();
    AppSnapshot {
        click_through_locked,
        always_on_top,
        autostart: autostart::is_enabled(),
        scale,
    }
}

fn current_snapshot(app: &AppHandle) -> AppSnapshot {
    let state = app.state::<LiliKeyState>();
    snapshot_from_state(&state)
}

fn click_through_locked(app: &AppHandle) -> bool {
    let state = app.state::<LiliKeyState>();
    let guard = state.click_through.lock().unwrap();
    *guard
}

fn always_on_top_enabled(app: &AppHandle) -> bool {
    let state = app.state::<LiliKeyState>();
    let guard = state.always_on_top.lock().unwrap();
    *guard
}

// ---------------------------------------------------------------------------
// State transitions
// ---------------------------------------------------------------------------
fn apply_click_through(app: &AppHandle, ignore: bool) -> AppSnapshot {
    {
        let state = app.state::<LiliKeyState>();
        let mut guard = state.click_through.lock().unwrap();
        *guard = ignore;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_ignore_cursor_events(ignore);
    }
    let snap = current_snapshot(app);
    refresh_menu(app);
    let _ = app.emit("app-state", snap.clone());
    snap
}

fn apply_always_on_top(app: &AppHandle, top: bool) -> AppSnapshot {
    {
        let state = app.state::<LiliKeyState>();
        let mut guard = state.always_on_top.lock().unwrap();
        *guard = top;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_always_on_top(top);
    }
    let snap = current_snapshot(app);
    refresh_menu(app);
    let _ = app.emit("app-state", snap.clone());
    snap
}

fn toggle_autostart_impl(app: &AppHandle) -> AppSnapshot {
    let want = !autostart::is_enabled();
    let _ = autostart::set_enabled(want);
    let snap = current_snapshot(app);
    refresh_menu(app);
    let _ = app.emit("app-state", snap.clone());
    snap
}

/// Called on the main thread from the keyboard hook when Ctrl+Alt+L is pressed.
pub(crate) fn unlock_click_through(app: &AppHandle) {
    if click_through_locked(app) {
        apply_click_through(app, false);
    }
}

// ---------------------------------------------------------------------------
// Tauri commands
// ---------------------------------------------------------------------------
#[tauri::command]
fn get_app_state(state: State<'_, LiliKeyState>) -> AppSnapshot {
    snapshot_from_state(&state)
}

/// Click-through lock: `ignore = true` makes the overlay click-through (game-safe);
/// false restores normal mouse interaction. Unlock also via tray / Ctrl+Alt+L.
#[tauri::command]
fn set_ignore_cursor_events(app: AppHandle, ignore: bool) -> AppSnapshot {
    apply_click_through(&app, ignore)
}

#[tauri::command]
fn set_always_on_top(app: AppHandle, top: bool) -> AppSnapshot {
    apply_always_on_top(&app, top)
}

#[tauri::command]
fn toggle_autostart(app: AppHandle) -> AppSnapshot {
    toggle_autostart_impl(&app)
}

#[tauri::command]
fn set_window_scale(app: AppHandle, scale: f64) -> f64 {
    let clamped = scale.clamp(0.6, 1.4);
    {
        let state = app.state::<LiliKeyState>();
        let mut guard = state.scale.lock().unwrap();
        *guard = clamped;
    }
    apply_window_scale(&app, clamped);
    clamped
}

// ---------------------------------------------------------------------------
// Window placement / scaling
// ---------------------------------------------------------------------------
/// Resize the overlay while keeping its bottom-center anchored on screen.
fn apply_window_scale(app: &AppHandle, scale: f64) {
    if let Some(win) = app.get_webview_window("main") {
        let factor = win.scale_factor().unwrap_or(1.0);
        let old_pos = win
            .outer_position()
            .unwrap_or_else(|_| PhysicalPosition::new(0, 0));
        let old_size = win.outer_size().unwrap_or_default();

        let anchor_x = old_pos.x as f64 + old_size.width as f64 / 2.0;
        let anchor_y = old_pos.y as f64 + old_size.height as f64;

        let new_w = BASE_W * scale;
        let new_h = BASE_H * scale;
        let _ = win.set_size(LogicalSize::new(new_w, new_h));

        let new_pw = new_w * factor;
        let new_ph = new_h * factor;
        let nx = (anchor_x - new_pw / 2.0).round() as i32;
        let ny = (anchor_y - new_ph).round() as i32;
        let _ = win.set_position(PhysicalPosition::new(nx, ny));
    }
}

/// First launch: park the keyboard centered horizontally just above the taskbar.
fn place_window_default(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if let Ok(Some(mon)) = win.primary_monitor() {
            let sf = mon.scale_factor();
            let ml_w = mon.size().width as f64 / sf;
            let ml_h = mon.size().height as f64 / sf;
            let x = ((ml_w - BASE_W) / 2.0).max(0.0);
            let y = (ml_h - BASE_H - 72.0).max(0.0);
            let _ = win.set_position(LogicalPosition::new(x, y));
        }
    }
}

// ---------------------------------------------------------------------------
// Tray menu (rebuilt from current state so checkmarks never drift)
// ---------------------------------------------------------------------------
fn window_visible(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(true)
}

fn build_menu(handle: &AppHandle, s: &AppSnapshot) -> tauri::Result<Menu<tauri::Wry>> {
    let show_hide_label = if window_visible(handle) {
        "隐藏悬浮键盘"
    } else {
        "显示悬浮键盘"
    };
    let show_hide = MenuItemBuilder::with_id("toggle-show", show_hide_label).build(handle)?;
    let lock_item = CheckMenuItemBuilder::with_id("toggle-clickthrough", "穿透锁定（游戏不误触）")
        .checked(s.click_through_locked)
        .build(handle)?;
    let top_item = CheckMenuItemBuilder::with_id("toggle-always-on-top", "窗口置顶")
        .checked(s.always_on_top)
        .build(handle)?;
    let autostart_item = CheckMenuItemBuilder::with_id("toggle-autostart", "开机自启")
        .checked(s.autostart)
        .build(handle)?;
    let hint_item = MenuItemBuilder::with_id("hotkey-hint", "  快捷键：Ctrl+Alt+L 解锁穿透")
        .enabled(false)
        .build(handle)?;
    let quit_item = MenuItemBuilder::with_id("quit", "退出 LiliKey").build(handle)?;
    let sep1 = PredefinedMenuItem::separator(handle)?;
    let sep2 = PredefinedMenuItem::separator(handle)?;

    MenuBuilder::new(handle)
        .item(&show_hide)
        .item(&sep1)
        .item(&lock_item)
        .item(&hint_item)
        .item(&top_item)
        .item(&autostart_item)
        .item(&sep2)
        .item(&quit_item)
        .build()
}

fn refresh_menu(app: &AppHandle) {
    let snap = current_snapshot(app);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_menu(app, &snap) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "quit" => {
            app.exit(0);
        }
        "toggle-show" => {
            if let Some(win) = app.get_webview_window("main") {
                let visible = win.is_visible().unwrap_or(true);
                if visible {
                    let _ = win.hide();
                } else {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
            refresh_menu(app);
        }
        "toggle-clickthrough" => {
            let cur = click_through_locked(app);
            apply_click_through(app, !cur);
        }
        "toggle-always-on-top" => {
            let cur = always_on_top_enabled(app);
            apply_always_on_top(app, !cur);
        }
        "toggle-autostart" => {
            toggle_autostart_impl(app);
        }
        _ => {}
    }
}

fn build_tray(_app: &mut tauri::App, handle: &AppHandle, initial: &AppSnapshot) -> tauri::Result<()> {
    let menu = build_menu(handle, initial)?;
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("LiliKey · 狸哩悬浮键盘")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().0.clone();
            handle_menu(app, &id);
        })
        .on_tray_icon_event(|tray, event| {
            // double-click the tray icon -> show / hide the keyboard
            if let TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    let visible = win.is_visible().unwrap_or(true);
                    if visible {
                        let _ = win.hide();
                    } else {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                }
                refresh_menu(app);
            }
        });
    if let Some(icon) = handle.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(handle)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial = AppSnapshot {
        click_through_locked: false,
        always_on_top: true,
        autostart: autostart::is_enabled(),
        scale: 1.0,
    };

    tauri::Builder::default()
        .manage(LiliKeyState {
            click_through: Mutex::new(false),
            always_on_top: Mutex::new(true),
            scale: Mutex::new(1.0),
        })
        .invoke_handler(tauri::generate_handler![
            get_app_state,
            set_ignore_cursor_events,
            set_always_on_top,
            toggle_autostart,
            set_window_scale
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            build_tray(app, &handle, &initial)?;
            place_window_default(&handle);
            input_hook::start(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running LiliKey");
}
