#[link(name = "user32")]
unsafe extern "system" {
    fn MapVirtualKeyW(code: u32, map_type: u32) -> u32;
    fn MapVirtualKeyExW(code: u32, map_type: u32, layout: isize) -> u32;
    fn GetKeyNameTextW(lparam: i32, name: *mut u16, size: i32) -> i32;
    fn GetKeyboardLayout(thread_id: u32) -> isize;
    fn ToUnicodeEx(
        vk: u32,
        scan_code: u32,
        key_state: *const u8,
        buffer: *mut u16,
        buffer_size: i32,
        flags: u32,
        layout: isize,
    ) -> i32;
}

const MAPVK_VK_TO_VSC_EX: u32 = 4;
const MAPVK_VSC_TO_VK_EX: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScanCode {
    pub code: u32,
    pub extended: bool,
}

fn vk_to_scancode(vk: u32) -> Result<ScanCode, String> {
    let scancode = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX) };

    if scancode == 0 {
        return Err(format!("Could not map virtual key: {:#X}", vk));
    }

    Ok(ScanCode {
        code: scancode & 0xFF,
        extended: scancode & 0xFF00 == 0xE000,
    })
}

/// Converts a scan code into a human-readable key name based on the current keyboard layout.
pub fn scancode_to_name(scancode: ScanCode) -> String {
    let layout = unsafe { GetKeyboardLayout(0) };

    // Convert scan code to virtual key using the active layout.
    let raw_scancode = scancode.code | if scancode.extended { 0xE000 } else { 0 };

    let vk = unsafe { MapVirtualKeyExW(raw_scancode, MAPVK_VSC_TO_VK_EX, layout) };

    if vk != 0 {
        let key_state = [0u8; 256];
        let mut buffer = [0u16; 128];

        // Translate the key into its character in the active layout.
        // Flag 4 prevents ToUnicodeEx from modifying keyboard state.
        let length = unsafe {
            ToUnicodeEx(
                vk,
                scancode.code,
                key_state.as_ptr(),
                buffer.as_mut_ptr(),
                buffer.len() as i32,
                4,
                layout,
            )
        };

        if length > 0 {
            return String::from_utf16_lossy(&buffer[..length as usize]);
        }
    }

    // Fallback for special keys.
    let mut lparam = scancode.code << 16;

    if scancode.extended {
        lparam |= 1 << 24;
    }

    let mut buffer = [0u16; 128];

    let length =
        unsafe { GetKeyNameTextW(lparam as i32, buffer.as_mut_ptr(), buffer.len() as i32) };

    if length == 0 {
        return "?".into();
    }

    String::from_utf16_lossy(&buffer[..length as usize])
}

/// Converts a named key into a scan code.
pub fn named_key_to_scancode(key: &str) -> Result<ScanCode, String> {
    let normalized = key.to_ascii_uppercase();

    let vk = match normalized.as_str() {
        "CTRL" | "LCTRL" | "LEFTCTRL" | "LEFTCONTROL" => 0xA2,
        "RCTRL" | "RIGHTCTRL" | "RIGHTCONTROL" | "RIGHT CTRL" | "RIGHT CONTROL" => 0xA3,

        "SHIFT" | "LSHIFT" | "LEFTSHIFT" => 0xA0,
        "RSHIFT" | "RIGHTSHIFT" | "RIGHT SHIFT" => 0xA1,

        "ALT" | "LALT" | "LEFTALT" => 0xA4,
        "RALT" | "RIGHTALT" | "RIGHT ALT" => 0xA5,

        "SPACE" => 0x20,
        "ENTER" => 0x0D,
        "TAB" => 0x09,
        "ESC" | "ESCAPE" => 0x1B,
        "BACKSPACE" => 0x08,

        "UP" => 0x26,
        "DOWN" => 0x28,
        "LEFT" => 0x25,
        "RIGHT" => 0x27,

        "CAPSLOCK" => 0x14,

        "F1" => 0x70,
        "F2" => 0x71,
        "F3" => 0x72,
        "F4" => 0x73,
        "F5" => 0x74,
        "F6" => 0x75,
        "F7" => 0x76,
        "F8" => 0x77,
        "F9" => 0x78,
        "F10" => 0x79,
        "F11" => 0x7A,
        "F12" => 0x7B,

        _ => {
            if normalized.len() == 1 {
                let byte = normalized.as_bytes()[0];

                if byte.is_ascii_alphanumeric() {
                    return vk_to_scancode(byte as u32);
                }
            }

            return Err(format!("Unknown key: {}", key));
        }
    };

    vk_to_scancode(vk)
}
