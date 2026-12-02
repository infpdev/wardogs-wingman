use super::input_consts::*;
use super::input_types::*;
use crate::input::core::{key::ScanCode, mouse::MouseButton};
use std::sync::OnceLock;

const REFERENCE_WIDTH: i64 = 1920;
const REFERENCE_HEIGHT: i64 = 1080;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
static SCREEN_RESOLUTION: OnceLock<(i32, i32)> = OnceLock::new();

#[link(name = "user32")]
unsafe extern "system" {
    fn SetCursorPos(x: i32, y: i32) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SendInput(input_count: u32, inputs: *const Input, input_size: i32) -> u32;
}

/// Sends a synthetic key-down event.
pub fn key_down(scancode: ScanCode) -> Result<(), String> {
    send_key(scancode, false)
}

/// Sends a synthetic key-up event.
pub fn key_up(scancode: ScanCode) -> Result<(), String> {
    send_key(scancode, true)
}

/// Sends a synthetic mouse-button down event.
pub fn mouse_button_down(button: MouseButton) -> Result<(), String> {
    send_mouse_button(button, false)
}

/// Sends a synthetic mouse-button up event.
pub fn mouse_button_up(button: MouseButton) -> Result<(), String> {
    send_mouse_button(button, true)
}

/// Sends a synthetic mouse-button click event (down and up).
fn send_mouse_button(button: MouseButton, button_up: bool) -> Result<(), String> {
    let flags = match (button, button_up) {
        (MouseButton::Left, false) => MOUSEEVENTF_LEFTDOWN,
        (MouseButton::Left, true) => MOUSEEVENTF_LEFTUP,

        (MouseButton::Right, false) => MOUSEEVENTF_RIGHTDOWN,
        (MouseButton::Right, true) => MOUSEEVENTF_RIGHTUP,

        (MouseButton::Middle, false) => MOUSEEVENTF_MIDDLEDOWN,
        (MouseButton::Middle, true) => MOUSEEVENTF_MIDDLEUP,
    };

    let input = Input {
        input_type: INPUT_MOUSE,
        data: InputData {
            mouse: MouseInput {
                dx: 0,
                dy: 0,
                mouse_data: 0,
                flags,
                time: 0,
                extra_info: 0,
            },
        },
    };

    let sent = unsafe { SendInput(1, &input, std::mem::size_of::<Input>() as i32) };

    if sent != 1 {
        return Err("Windows failed to inject mouse-button input".into());
    }

    Ok(())
}

/// Sends a synthetic key event (down or up) for the specified scancode.
fn send_key(scancode: ScanCode, key_up: bool) -> Result<(), String> {
    let mut flags = KEYEVENTF_SCANCODE;

    if scancode.extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }

    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }

    let input = Input {
        input_type: INPUT_KEYBOARD,
        data: InputData {
            keyboard: KeyboardInput {
                virtual_key: 0,
                scan_code: scancode.code as u16,
                flags,
                time: 0,
                extra_info: 0,
            },
        },
    };

    let sent = unsafe { SendInput(1, &input, std::mem::size_of::<Input>() as i32) };

    if sent != 1 {
        return Err("Windows failed to inject keyboard input".into());
    }

    Ok(())
}

/// Sends a complete key press.
pub fn key_tap(scancode: ScanCode) -> Result<(), String> {
    key_down(scancode)?;

    std::thread::sleep(std::time::Duration::from_millis(50));

    key_up(scancode)
}

/// Scales a 1920x1080 reference screen position to the current display and clicks it.
pub fn mouse_click(x: i32, y: i32) -> Result<(), String> {
    let (screen_width, screen_height) = *SCREEN_RESOLUTION
        .get_or_init(|| unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) });
    let width = i64::from(screen_width);
    let height = i64::from(screen_height);
    if width <= 0 || height <= 0 {
        return Err("Could not get a usable screen resolution".into());
    }

    let x = (i64::from(x) * width / REFERENCE_WIDTH) as i32;
    let y = (i64::from(y) * height / REFERENCE_HEIGHT) as i32;

    if unsafe { SetCursorPos(x, y) } == 0 {
        return Err("Could not move mouse cursor".into());
    }

    let inputs = [
        Input {
            input_type: INPUT_MOUSE,
            data: InputData {
                mouse: MouseInput {
                    dx: 0,
                    dy: 0,
                    mouse_data: 0,
                    flags: MOUSEEVENTF_LEFTDOWN,
                    time: 0,
                    extra_info: 0,
                },
            },
        },
        Input {
            input_type: INPUT_MOUSE,
            data: InputData {
                mouse: MouseInput {
                    dx: 0,
                    dy: 0,
                    mouse_data: 0,
                    flags: MOUSEEVENTF_LEFTUP,
                    time: 0,
                    extra_info: 0,
                },
            },
        },
    ];

    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<Input>() as i32,
        )
    };

    if sent != inputs.len() as u32 {
        return Err("Windows failed to inject mouse click".into());
    }

    Ok(())
}

pub fn _verify_input_layout() {
    let input_size = std::mem::size_of::<Input>();
    let input_alignment = std::mem::align_of::<Input>();

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(input_size, 40, "Incorrect INPUT structure size");
        assert_eq!(input_alignment, 8, "Incorrect INPUT alignment");
    }

    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(input_size, 28, "Incorrect INPUT structure size");
        assert_eq!(input_alignment, 4, "Incorrect INPUT alignment");
    }

    println!(
        "INPUT layout verified: size = {}, alignment = {}",
        input_size, input_alignment
    );
}
