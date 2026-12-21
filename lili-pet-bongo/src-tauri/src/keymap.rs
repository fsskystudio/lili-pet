//! Virtual-key → hand mapping shared by the keyboard hook (and unit-testable anywhere).
//!
//! Left-hand keys drive the left hand, right-hand keys the right hand, and shared keys
//! (Space / Enter / arrows / F-keys / numpad / unknown) slap the keyboard with both hands.

/// Maps a Windows virtual-key code to `"left"`, `"right"` or `"both"`.
pub fn side_for_vk(vk: u32) -> &'static str {
    match vk {
        // Left / right specific modifiers
        0xA0 | 0xA2 | 0xA4 => "left",  // VK_LSHIFT / VK_LCONTROL / VK_LMENU
        0xA1 | 0xA3 | 0xA5 => "right", // VK_RSHIFT / VK_RCONTROL / VK_RMENU

        // Left hand: number row 1-5, QWERT, ASDFG, ZXCVB, CapsLock, `~
        0x31..=0x35 => "left",                      // 1 2 3 4 5
        0x51 | 0x57 | 0x45 | 0x52 | 0x54 => "left", // Q W E R T
        0x41 | 0x53 | 0x44 | 0x46 | 0x47 => "left", // A S D F G
        0x5A | 0x58 | 0x43 | 0x56 | 0x42 => "left", // Z X C V B
        0x14 | 0xC0 => "left",                      // CapsLock / ~`

        // Right hand: number row 6-0, YUIOP, HJKL, NM, punctuation
        0x36..=0x39 | 0x30 => "right", // 6 7 8 9 0
        0x59 | 0x55 | 0x49 | 0x4F | 0x50 => "right", // Y U I O P
        0x48 | 0x4A | 0x4B | 0x4C => "right", // H J K L
        0x4E | 0x4D => "right",       // N M
        0xBA | 0xBB | 0xBC | 0xBD | 0xBE | 0xBF | 0xDB | 0xDC | 0xDD | 0xDE => "right",

        // Shared / both hands: Space, Enter, Backspace, Tab, Esc, generic modifiers,
        // Win / Apps keys, navigation & editing keys, F1-F24, numpad, media keys, etc.
        0x08 | 0x09 | 0x0D | 0x1B | 0x20 => "both",
        0x10 | 0x11 | 0x12 => "both", // generic Shift / Ctrl / Alt
        0x5B | 0x5C | 0x5D => "both", // LWin / RWin / Apps
        0x21..=0x28 => "both",        // PgUp PgDn End Home arrows
        0x2C..=0x2E => "both",        // PrintScreen ScrollLock Pause
        0x70..=0x87 => "both",        // F1..F24
        _ => "both",
    }
}

#[cfg(test)]
mod tests {
    use super::side_for_vk;

    #[test]
    fn left_hand_letters() {
        for vk in [b'Q', b'W', b'E', b'R', b'T', b'A', b'S', b'D', b'F', b'G'] {
            assert_eq!(side_for_vk(vk as u32), "left", "vk {}", vk as char);
        }
        assert_eq!(side_for_vk(b'1' as u32), "left");
        assert_eq!(side_for_vk(0xA0), "left");
    }

    #[test]
    fn right_hand_letters() {
        for vk in [b'Y', b'U', b'I', b'O', b'P', b'H', b'J', b'K', b'L', b'N', b'M'] {
            assert_eq!(side_for_vk(vk as u32), "right", "vk {}", vk as char);
        }
        assert_eq!(side_for_vk(b'0' as u32), "right");
        assert_eq!(side_for_vk(0xA1), "right");
    }

    #[test]
    fn shared_keys_use_both_hands() {
        assert_eq!(side_for_vk(0x20), "both"); // Space
        assert_eq!(side_for_vk(0x0D), "both"); // Enter
        assert_eq!(side_for_vk(0x08), "both"); // Backspace
        assert_eq!(side_for_vk(0x25), "both"); // ArrowLeft
        assert_eq!(side_for_vk(0x7B), "both"); // F12
        assert_eq!(side_for_vk(0xFF), "both"); // unknown
    }
}
