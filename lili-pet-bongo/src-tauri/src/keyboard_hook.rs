//! Global Windows low-level keyboard hook (`WH_KEYBOARD_LL`).
//!
//! Runs on its own thread with a message loop and never swallows a keystroke:
//! the callback always forwards to `CallNextHookEx`. Each key down/up is emitted to the
//! webview as a `key-event` `{ side: "left" | "right" | "both", vk: u32, down: bool }`.

#![cfg(windows)]

use std::sync::OnceLock;

use tauri::{AppHandle, Emitter};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::KBDLLHOOKSTRUCT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, SetWindowsHookExW, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::keymap::side_for_vk;
use crate::KeyEvent;

/// `KBDLLHOOKSTRUCT::flags` bit for synthetic input (SendInput / keybd_event / macros).
const LLKHF_INJECTED: u32 = 0x0000_0010;

static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();

/// Starts the hook on a dedicated thread that owns its message loop.
pub fn start(app: AppHandle) {
    let _ = APP_HANDLE.set(app);
    std::thread::Builder::new()
        .name("lili-keyboard-hook".into())
        .spawn(|| unsafe {
            let hmod = GetModuleHandleW(std::ptr::null());
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0);
            if hook.is_null() {
                eprintln!("[lili-pet] SetWindowsHookExW(WH_KEYBOARD_LL) failed");
                return;
            }
            let mut msg: MSG = std::mem::zeroed();
            // GetMessageW pumps this thread's queue; low-level hook callbacks are
            // delivered on the installing thread while the queue is pumped.
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
        })
        .expect("failed to spawn keyboard hook thread");
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let down = match wparam as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };

        if let Some(down) = down {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
            let injected = (kb.flags & LLKHF_INJECTED) != 0;
            if !injected {
                let vk = kb.vkCode & 0xFF;
                if let Some(app) = APP_HANDLE.get() {
                    let _ = app.emit(
                        "key-event",
                        KeyEvent {
                            side: side_for_vk(vk).to_string(),
                            vk,
                            down,
                        },
                    );
                }
            }
        }
    }
    // Never block the keystroke: let Windows continue dispatch to the next hook / app.
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}
