//! 狸哩 Bongo Cat 趴桌版 Windows 桌面宠
//!
//! * Frameless, transparent, always-on-top desktop pet window.
//! * Windows low-level keyboard hook (own thread + message loop) → `key-event`.
//! * System tray: 缩放 / 透明度 / 鼠标穿透 / 显示按键计数 / 开机自启 / 退出.

use std::sync::Mutex;

use serde::Serialize;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State};

#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod keyboard_hook;
mod keymap;

#[cfg(not(windows))]
mod autostart {
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set_enabled(_enable: bool) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(not(windows))]
mod keyboard_hook {
    pub fn start(_app: tauri::AppHandle) {}
}

/// Window size at 100%. The sprite canvas is 640x480 (4:3); 480x360 (75% of the
/// canvas) is a comfortable desktop-pet size on a 1080p screen.
const BASE_WIDTH: f64 = 480.0;
const BASE_HEIGHT: f64 = 360.0;

pub struct PetState {
    pub scale: Mutex<f64>,
    pub opacity: Mutex<f64>,
    pub click_through: Mutex<bool>,
    pub show_counter: Mutex<bool>,
}

impl PetState {
    fn new() -> Self {
        Self {
            scale: Mutex::new(1.0),
            opacity: Mutex::new(1.0),
            click_through: Mutex::new(false),
            show_counter: Mutex::new(true),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct KeyEvent {
    pub side: String,
    pub vk: u32,
    pub down: bool,
}

#[derive(Clone, Serialize)]
struct ScalePayload {
    scale: f64,
}

#[derive(Clone, Serialize)]
struct OpacityPayload {
    opacity: f64,
}

#[derive(Clone, Serialize)]
struct ClickThroughPayload {
    click_through: bool,
}

#[derive(Clone, Serialize)]
struct CounterPayload {
    show: bool,
}

#[derive(Clone, Serialize)]
struct AutostartPayload {
    enabled: bool,
}

#[derive(Serialize)]
pub struct Settings {
    pub scale: f64,
    pub opacity: f64,
    pub click_through: bool,
    pub show_counter: bool,
    pub autostart: bool,
}

#[tauri::command]
fn get_settings(state: State<'_, PetState>) -> Settings {
    Settings {
        scale: *state.scale.lock().unwrap(),
        opacity: *state.opacity.lock().unwrap(),
        click_through: *state.click_through.lock().unwrap(),
        show_counter: *state.show_counter.lock().unwrap(),
        autostart: autostart::is_enabled(),
    }
}

/// Resize the pet window while keeping its bottom-center anchored on screen.
fn apply_scale(app: &AppHandle, scale: f64) {
    if let Some(win) = app.get_webview_window("main") {
        let factor = win.scale_factor().unwrap_or(1.0);
        let old_pos = win
            .outer_position()
            .unwrap_or_else(|_| PhysicalPosition::new(0, 0));
        let old_size = win.outer_size().unwrap_or_default();

        let anchor_x = old_pos.x as f64 + old_size.width as f64 / 2.0;
        let anchor_y = old_pos.y as f64 + old_size.height as f64;

        let new_w = BASE_WIDTH * scale;
        let new_h = BASE_HEIGHT * scale;
        let _ = win.set_size(LogicalSize::new(new_w, new_h));

        let new_pw = new_w * factor;
        let new_ph = new_h * factor;
        let nx = (anchor_x - new_pw / 2.0).round() as i32;
        let ny = (anchor_y - new_ph).round() as i32;
        let _ = win.set_position(PhysicalPosition::new(nx, ny));
    }
    let _ = app.emit("scale-change", ScalePayload { scale });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(PetState::new())
        .invoke_handler(tauri::generate_handler![get_settings])
        .setup(|app| {
            let handle = app.handle().clone();

            // ---------------- system tray menu ----------------
            let s50 = CheckMenuItem::with_id(app, "scale_50", "50%", true, false, None::<&str>)?;
            let s75 = CheckMenuItem::with_id(app, "scale_75", "75%", true, false, None::<&str>)?;
            let s100 = CheckMenuItem::with_id(app, "scale_100", "100%", true, true, None::<&str>)?;
            let s125 = CheckMenuItem::with_id(app, "scale_125", "125%", true, false, None::<&str>)?;
            let scale_menu = Submenu::with_items(app, "缩放", true, &[&s50, &s75, &s100, &s125])?;

            let o100 =
                CheckMenuItem::with_id(app, "opacity_100", "100% 不透明", true, true, None::<&str>)?;
            let o85 =
                CheckMenuItem::with_id(app, "opacity_85", "85% 半透明", true, false, None::<&str>)?;
            let o70 = CheckMenuItem::with_id(app, "opacity_70", "70% 更透", true, false, None::<&str>)?;
            let opacity_menu = Submenu::with_items(app, "透明度", true, &[&o100, &o85, &o70])?;

            let click_item =
                CheckMenuItem::with_id(app, "click_through", "鼠标穿透", true, false, None::<&str>)?;
            let counter_item = CheckMenuItem::with_id(
                app,
                "counter_toggle",
                "显示按键计数",
                true,
                true,
                None::<&str>,
            )?;
            let autostart_on = autostart::is_enabled();
            let autostart_item = CheckMenuItem::with_id(
                app,
                "autostart",
                "开机自启",
                true,
                autostart_on,
                None::<&str>,
            )?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &scale_menu,
                    &opacity_menu,
                    &sep1,
                    &click_item,
                    &counter_item,
                    &autostart_item,
                    &sep2,
                    &quit_item,
                ],
            )?;

            let tray_icon = match app.default_window_icon().cloned() {
                Some(icon) => icon,
                None => tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))?,
            };

            // Clones captured by the menu handler so we can update the radio checks.
            let c_s50 = s50.clone();
            let c_s75 = s75.clone();
            let c_s100 = s100.clone();
            let c_s125 = s125.clone();
            let c_o100 = o100.clone();
            let c_o85 = o85.clone();
            let c_o70 = o70.clone();
            let c_click = click_item.clone();
            let c_counter = counter_item.clone();
            let c_autostart = autostart_item.clone();

            let _tray = TrayIconBuilder::with_id("lili-pet-bongo-tray")
                .icon(tray_icon)
                .tooltip("狸哩桌宠 · Bongo Cat")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |app, event| {
                    let id = event.id().as_ref();
                    let state = app.state::<PetState>();

                    match id {
                        "scale_50" | "scale_75" | "scale_100" | "scale_125" => {
                            let value = match id {
                                "scale_50" => 0.5,
                                "scale_75" => 0.75,
                                "scale_125" => 1.25,
                                _ => 1.0,
                            };
                            *state.scale.lock().unwrap() = value;
                            let _ = c_s50.set_checked(id == "scale_50");
                            let _ = c_s75.set_checked(id == "scale_75");
                            let _ = c_s100.set_checked(id == "scale_100");
                            let _ = c_s125.set_checked(id == "scale_125");
                            apply_scale(app, value);
                        }
                        "opacity_100" | "opacity_85" | "opacity_70" => {
                            let value = match id {
                                "opacity_70" => 0.70,
                                "opacity_85" => 0.85,
                                _ => 1.0,
                            };
                            *state.opacity.lock().unwrap() = value;
                            let _ = c_o100.set_checked(id == "opacity_100");
                            let _ = c_o85.set_checked(id == "opacity_85");
                            let _ = c_o70.set_checked(id == "opacity_70");
                            let _ = app.emit("opacity-change", OpacityPayload { opacity: value });
                        }
                        "click_through" => {
                            let enabled = {
                                let mut cur = state.click_through.lock().unwrap();
                                *cur = !*cur;
                                *cur
                            };
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.set_ignore_cursor_events(enabled);
                            }
                            let _ = c_click.set_checked(enabled);
                            let _ = app.emit(
                                "click-through-change",
                                ClickThroughPayload {
                                    click_through: enabled,
                                },
                            );
                        }
                        "counter_toggle" => {
                            let show = {
                                let mut cur = state.show_counter.lock().unwrap();
                                *cur = !*cur;
                                *cur
                            };
                            let _ = c_counter.set_checked(show);
                            let _ = app.emit("counter-toggle", CounterPayload { show });
                        }
                        "autostart" => {
                            let want = !autostart::is_enabled();
                            if let Err(err) = autostart::set_enabled(want) {
                                eprintln!("[lili-pet] failed to update autostart: {err}");
                            }
                            let enabled = autostart::is_enabled();
                            let _ = c_autostart.set_checked(enabled);
                            let _ = app.emit("autostart-change", AutostartPayload { enabled });
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            // ---------------- global keyboard hook (Windows) ----------------
            keyboard_hook::start(handle);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running 狸哩桌宠");
}
