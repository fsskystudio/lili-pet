//! Windows virtual-key → keyboard-event `code` mapping.
//!
//! The returned names follow the DOM `KeyboardEvent.code` convention so the frontend
//! can match keycaps by `data-code` (with a `data-vk` fallback for anything unmapped).
//! Pure Rust, unit-testable on any platform.

const NUMPAD_DIGITS: [&str; 10] = [
    "Numpad0", "Numpad1", "Numpad2", "Numpad3", "Numpad4", "Numpad5", "Numpad6", "Numpad7",
    "Numpad8", "Numpad9",
];

/// Maps a Windows virtual-key code (+ extended flag) to a DOM-style key code.
pub fn code_for_vk(vk: u32, extended: bool) -> &'static str {
    match vk {
        // ---- function row & escape ----
        0x1B => "Escape",
        0x70 => "F1",
        0x71 => "F2",
        0x72 => "F3",
        0x73 => "F4",
        0x74 => "F5",
        0x75 => "F6",
        0x76 => "F7",
        0x77 => "F8",
        0x78 => "F9",
        0x79 => "F10",
        0x7A => "F11",
        0x7B => "F12",

        // ---- number row ----
        0xC0 => "Backquote",
        0x31 => "Digit1",
        0x32 => "Digit2",
        0x33 => "Digit3",
        0x34 => "Digit4",
        0x35 => "Digit5",
        0x36 => "Digit6",
        0x37 => "Digit7",
        0x38 => "Digit8",
        0x39 => "Digit9",
        0x30 => "Digit0",
        0xBD => "Minus",
        0xBB => "Equal",
        0x08 => "Backspace",

        // ---- Q row ----
        0x09 => "Tab",
        0x51 => "KeyQ",
        0x57 => "KeyW",
        0x45 => "KeyE",
        0x52 => "KeyR",
        0x54 => "KeyT",
        0x59 => "KeyY",
        0x55 => "KeyU",
        0x49 => "KeyI",
        0x4F => "KeyO",
        0x50 => "KeyP",
        0xDB => "BracketLeft",
        0xDD => "BracketRight",
        0xDC => "Backslash",

        // ---- A row ----
        0x14 => "CapsLock",
        0x41 => "KeyA",
        0x53 => "KeyS",
        0x44 => "KeyD",
        0x46 => "KeyF",
        0x47 => "KeyG",
        0x48 => "KeyH",
        0x4A => "KeyJ",
        0x4B => "KeyK",
        0x4C => "KeyL",
        0xBA => "Semicolon",
        0xDE => "Quote",
        0x0D => {
            if extended {
                "NumpadEnter"
            } else {
                "Enter"
            }
        }

        // ---- Z row ----
        // Low-level hooks always report the left/right specific modifier VKs; the
        // generic VKs are kept as a safe fallback.
        0xA0 => "ShiftLeft",
        0xA1 => "ShiftRight",
        0x10 => "ShiftLeft",
        0x5A => "KeyZ",
        0x58 => "KeyX",
        0x43 => "KeyC",
        0x56 => "KeyV",
        0x42 => "KeyB",
        0x4E => "KeyN",
        0x4D => "KeyM",
        0xBC => "Comma",
        0xBE => "Period",
        0xBF => "Slash",

        // ---- bottom row & modifiers ----
        0xA2 => "ControlLeft",
        0xA3 => "ControlRight",
        0x11 => "ControlLeft",
        0xA4 => "AltLeft",
        0xA5 => "AltRight",
        0x12 => "AltLeft",
        0x5B => "MetaLeft",
        0x5C => "MetaRight",
        0x5D => "ContextMenu",
        0x20 => "Space",

        // ---- navigation ----
        0x25 => "ArrowLeft",
        0x26 => "ArrowUp",
        0x27 => "ArrowRight",
        0x28 => "ArrowDown",
        0x2D => "Insert",
        0x2E => "Delete",
        0x24 => "Home",
        0x23 => "End",
        0x21 => "PageUp",
        0x22 => "PageDown",
        0x2C => "PrintScreen",
        0x91 => "ScrollLock",
        0x13 => "Pause",

        // ---- numpad ----
        0x60..=0x69 => NUMPAD_DIGITS[(vk - 0x60) as usize],
        0x6A => "NumpadMultiply",
        0x6B => "NumpadAdd",
        0x6D => "NumpadSubtract",
        0x6E => "NumpadDecimal",
        0x6F => "NumpadDivide",

        _ => "Unidentified",
    }
}

#[cfg(test)]
mod tests {
    use super::code_for_vk;

    #[test]
    fn letters_and_digits() {
        assert_eq!(code_for_vk(0x41, false), "KeyA");
        assert_eq!(code_for_vk(0x5A, false), "KeyZ");
        assert_eq!(code_for_vk(0x51, false), "KeyQ");
        assert_eq!(code_for_vk(0x31, false), "Digit1");
        assert_eq!(code_for_vk(0x30, false), "Digit0");
        assert_eq!(code_for_vk(0x60, false), "Numpad0");
        assert_eq!(code_for_vk(0x69, false), "Numpad9");
    }

    #[test]
    fn left_and_right_modifiers_are_distinct() {
        assert_eq!(code_for_vk(0xA0, false), "ShiftLeft");
        assert_eq!(code_for_vk(0xA1, false), "ShiftRight");
        assert_eq!(code_for_vk(0xA2, false), "ControlLeft");
        assert_eq!(code_for_vk(0xA3, false), "ControlRight");
        assert_eq!(code_for_vk(0xA4, false), "AltLeft");
        assert_eq!(code_for_vk(0xA5, false), "AltRight");
        assert_eq!(code_for_vk(0x5B, false), "MetaLeft");
        assert_eq!(code_for_vk(0x5C, false), "MetaRight");
    }

    #[test]
    fn enter_vs_numpad_enter() {
        assert_eq!(code_for_vk(0x0D, false), "Enter");
        assert_eq!(code_for_vk(0x0D, true), "NumpadEnter");
    }

    #[test]
    fn navigation_function_and_symbols() {
        assert_eq!(code_for_vk(0x1B, false), "Escape");
        assert_eq!(code_for_vk(0x20, false), "Space");
        assert_eq!(code_for_vk(0x08, false), "Backspace");
        assert_eq!(code_for_vk(0x09, false), "Tab");
        assert_eq!(code_for_vk(0x14, false), "CapsLock");
        assert_eq!(code_for_vk(0x2E, true), "Delete");
        assert_eq!(code_for_vk(0x25, true), "ArrowLeft");
        assert_eq!(code_for_vk(0x26, true), "ArrowUp");
        assert_eq!(code_for_vk(0x27, true), "ArrowRight");
        assert_eq!(code_for_vk(0x28, true), "ArrowDown");
        assert_eq!(code_for_vk(0x70, false), "F1");
        assert_eq!(code_for_vk(0x7B, false), "F12");
        assert_eq!(code_for_vk(0xBA, false), "Semicolon");
        assert_eq!(code_for_vk(0xBF, false), "Slash");
        assert_eq!(code_for_vk(0xC0, false), "Backquote");
    }

    #[test]
    fn unknown_keys_fall_back() {
        assert_eq!(code_for_vk(0xFF, false), "Unidentified");
        assert_eq!(code_for_vk(0x00, false), "Unidentified");
    }
}
