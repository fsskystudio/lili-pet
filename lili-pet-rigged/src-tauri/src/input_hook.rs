//! Global Windows low-level input hooks (`WH_KEYBOARD_LL` + `WH_MOUSE_LL`).
//!
//! Both hooks live on one dedicated thread with its own message loop. The callbacks are
//! ultra-fast: they mirror the event to the webview and ALWAYS chain to `CallNextHookEx`,
//! so no keystroke or click is ever swallowed or delayed.
//!
//! * `key-event`   `{ code, vk, pressed, isExtended }`
//! * `mouse-event` `{ button: "left"|"right"|"middle"|"x1"|"x2"|"wheel", pressed, delta }`
//! * Ctrl+Alt+L    unlocks click-through from inside the hook (via the main thread)

#![cfg(windows)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT, MSG,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEHWHEEL, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    WM_XBUTTONDOWN, WM_XBUTTONUP,
};

use crate::keymap::code_for_vk;

/// `KBDLLHOOKSTRUCT::flags` bits.
const LLKHF_EXTENDED: u32 = 0x0000_0001;
const LLKHF_INJECTED: u32 = 0x0000_0010;
/// `MSLLHOOKSTRUCT::flags` bit for synthetic input.
const LLMHF_INJECTED: u32 = 0x0000_0001;

static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();
static CTRL_DOWN: AtomicBool = AtomicBool::new(false);
static ALT_DOWN: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct KeyEvent {
    code: String,
    vk: u32,
    pressed: bool,
    is_extended: bool,
}

#[derive(Clone, Serialize)]
struct MouseEvent {
    button: &'static str,
    pressed: bool,
    delta: i32,
}

/// Starts both hooks on a dedicated thread that owns its message loop.
pub fn start(app: AppHandle) {
    let _ = APP_HANDLE.set(app);
    std::thread::Builder::new()
        .name("lili-key-input-hook".into())
        .spawn(|| unsafe {
            let hmod = GetModuleHandleW(std::ptr::null());
            let kb_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0);
            let ms_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0);
            if kb_hook.is_null() {
                eprintln!("[lilikey] SetWindowsHookExW(WH_KEYBOARD_LL) failed");
            }
            if ms_hook.is_null() {
                eprintln!("[lilikey] SetWindowsHookExW(WH_MOUSE_LL) failed");
            }
            if kb_hook.is_null() && ms_hook.is_null() {
                return;
            }
            let mut msg: MSG = std::mem::zeroed();
            // GetMessageW pumps this thread's queue; low-level hook callbacks are
            // delivered on the installing thread while the queue is pumped.
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if !kb_hook.is_null() {
                UnhookWindowsHookEx(kb_hook);
            }
            if !ms_hook.is_null() {
                UnhookWindowsHookEx(ms_hook);
            }
        })
        .expect("failed to spawn input hook thread");
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 {
        let pressed = match wparam as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        if let Some(pressed) = pressed {
            let kb = std::ptr::read_unaligned(lparam as *const KBDLLHOOKSTRUCT);
            if (kb.flags & LLKHF_INJECTED) == 0 {
                let vk = kb.vkCode & 0xFF;
                let is_extended = (kb.flags & LLKHF_EXTENDED) != 0;

                // Track Ctrl / Alt so Ctrl+Alt+L can unlock click-through.
                match vk {
                    0xA2 | 0xA3 | 0x11 => CTRL_DOWN.store(pressed, Ordering::Relaxed),
                    0xA4 | 0xA5 | 0x12 => ALT_DOWN.store(pressed, Ordering::Relaxed),
                    _ => {}
                }
                if pressed
                    && vk == 0x4C
                    && CTRL_DOWN.load(Ordering::Relaxed)
                    && ALT_DOWN.load(Ordering::Relaxed)
                {
                    if let Some(app) = APP_HANDLE.get() {
                        let app_for_main = app.clone();
                        let _ = app.run_on_main_thread(move || {
                            crate::unlock_click_through(&app_for_main);
                        });
                    }
                }

                if let Some(app) = APP_HANDLE.get() {
                    let ev = KeyEvent {
                        code: code_for_vk(vk, is_extended).to_string(),
                        vk,
                        pressed,
                        is_extended,
                    };
                    let _ = app.emit("key-event", ev);
                }
            }
        }
    }
    // Never block the keystroke: let Windows continue dispatch to the next hook / app.
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 {
        let msg = wparam as u32;
        let ms = std::ptr::read_unaligned(lparam as *const MSLLHOOKSTRUCT);
        if (ms.flags & LLMHF_INJECTED) == 0 {
            let mut event: Option<MouseEvent> = None;
            match msg {
                WM_LBUTTONDOWN => {
                    event = Some(MouseEvent {
                        button: "left",
                        pressed: true,
                        delta: 0,
                    })
                }
                WM_LBUTTONUP => {
                    event = Some(MouseEvent {
                        button: "left",
                        pressed: false,
                        delta: 0,
                    })
                }
                WM_RBUTTONDOWN => {
                    event = Some(MouseEvent {
                        button: "right",
                        pressed: true,
                        delta: 0,
                    })
                }
                WM_RBUTTONUP => {
                    event = Some(MouseEvent {
                        button: "right",
                        pressed: false,
                        delta: 0,
                    })
                }
                WM_MBUTTONDOWN => {
                    event = Some(MouseEvent {
                        button: "middle",
                        pressed: true,
                        delta: 0,
                    })
                }
                WM_MBUTTONUP => {
                    event = Some(MouseEvent {
                        button: "middle",
                        pressed: false,
                        delta: 0,
                    })
                }
                WM_XBUTTONDOWN | WM_XBUTTONUP => {
                    let hi = ((ms.mouseData >> 16) & 0xFFFF) as u16;
                    // XBUTTON1 = 1 (Side 4), XBUTTON2 = 2 (Side 5)
                    let button = if hi == 2 { "x2" } else { "x1" };
                    event = Some(MouseEvent {
                        button,
                        pressed: msg == WM_XBUTTONDOWN,
                        delta: 0,
                    });
                }
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                    let delta = ((ms.mouseData >> 16) & 0xFFFF) as i16 as i32;
                    event = Some(MouseEvent {
                        button: "wheel",
                        pressed: true,
                        delta,
                    });
                }
                _ => {}
            }
            if let Some(ev) = event {
                if let Some(app) = APP_HANDLE.get() {
                    let _ = app.emit("mouse-event", ev);
                }
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}
