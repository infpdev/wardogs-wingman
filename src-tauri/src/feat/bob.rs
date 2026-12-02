use std::sync::{Mutex, OnceLock};

use crate::{
    input::{
        core::{event::KeyState, mouse::MouseButton},
        platform::injector::{mouse_button_down, mouse_button_up},
    },
    wardogs::status,
};

#[derive(Debug, PartialEq, Eq)]
enum BobState {
    Idle,
    WaitingForRelease,
    Holding,
}

static STATE: OnceLock<Mutex<BobState>> = OnceLock::new();

fn state() -> &'static Mutex<BobState> {
    STATE.get_or_init(|| Mutex::new(BobState::Idle))
}

/// Returns true if the configured Bob modifier key is currently pressed.
fn modifier_pressed() -> bool {
    let config = crate::config::config::get();

    let modifier = match config.get("bob_modifier") {
        Some(key) => key,
        None => return false,
    };

    const MAPVK_VSC_TO_VK_EX: u32 = 3;

    unsafe extern "system" {
        fn MapVirtualKeyW(code: u32, map_type: u32) -> u32;
        fn GetAsyncKeyState(v_key: i32) -> i16;
    }

    let scan_code = modifier.code | if modifier.extended { 0xE000 } else { 0 };

    let virtual_key = unsafe { MapVirtualKeyW(scan_code, MAPVK_VSC_TO_VK_EX) };

    if virtual_key == 0 {
        return false;
    }

    unsafe { GetAsyncKeyState(virtual_key as i32) < 0 }
}

/// Handles a mouse button event for the Bob feature. Returns true if the event should be blocked.
pub fn handle_event(button: MouseButton, event_state: KeyState) -> bool {
    let primary_use = match crate::config::config::get().get_mouse("primary_use") {
        Some(button) => button,
        None => {
            eprintln!("Bob: PrimaryUse missing from config!");
            return false;
        }
    };

    if button != primary_use {
        return false;
    }

    // println!("Bob mouse callback: {:?} {:?}", button, event_state);

    match event_state {
        KeyState::Pressed => {
            let mut current = state().lock().unwrap();

            // println!("Current Bob state: {:?}", *current);

            match *current {
                BobState::Idle => {
                    if !modifier_pressed() {
                        // println!("Bob: PrimaryUse pressed without Left Alt. Ignoring.");
                        return false;
                    }

                    println!("Bob activated. Waiting for physical mouse release...");
                    *current = BobState::WaitingForRelease;

                    true
                }

                BobState::WaitingForRelease => {
                    println!("Bob: Already waiting for physical release.");
                    true
                }

                BobState::Holding => {
                    println!("Bob: PrimaryUse pressed again. Deactivating...");

                    match mouse_button_up(button) {
                        Ok(()) => {
                            *current = BobState::Idle;
                            println!("Bob deactivated! Synthetic mouse-up sent.");

                            if let Err(error) = status::set_status("bob", false, None) {
                                eprintln!("Bob: Failed to update status: {}", error);
                            }
                        }
                        Err(error) => {
                            eprintln!("Bob: Failed to send mouse-up: {}", error);
                        }
                    }

                    // Let this physical press through normally.
                    false
                }
            }
        }

        KeyState::Released => {
            let should_activate = {
                let current = state().lock().unwrap();

                // println!("Bob release callback. Current state: {:?}", *current);

                *current == BobState::WaitingForRelease
            };

            if should_activate {
                println!("Bob: Physical release detected. Waiting 30ms...");

                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(30));

                    let mut current = state().lock().unwrap();

                    if *current != BobState::WaitingForRelease {
                        println!("Bob: Activation cancelled during delay.");
                        return;
                    }

                    match mouse_button_down(button) {
                        Ok(()) => {
                            *current = BobState::Holding;
                            println!("Bob activated! Synthetic mouse-down sent.");

                            if let Err(error) = status::set_status("bob", true, None) {
                                eprintln!("Bob: Failed to update status: {}", error);
                            }
                        }
                        Err(error) => {
                            *current = BobState::Idle;
                            eprintln!("Bob: Failed to send mouse-down: {}", error);
                        }
                    }
                });

                return true;
            }

            let current = state().lock().unwrap();

            if *current == BobState::Holding {
                println!("Bob: Physical mouse release blocked. Synthetic hold continues!");
                true
            } else {
                false
            }
        }
    }
}

/// Deactivates Bob if it is currently active. Returns an error if the synthetic mouse-up could not be sent.
/// Used to stop Bob when the game loses focus.
pub fn deactivate() -> Result<(), String> {
    let mut current = state().lock().unwrap();

    match *current {
        BobState::Idle => return Ok(()),

        BobState::WaitingForRelease => {
            *current = BobState::Idle;
            println!("Bob deactivation: pending activation cancelled.");
        }

        BobState::Holding => {
            let button = crate::config::config::get()
                .get_mouse("primary_use")
                .ok_or("Bob: PrimaryUse missing from config")?;

            mouse_button_up(button).map_err(|error| {
                format!("Bob: Failed to release synthetic mouse button: {}", error)
            })?;

            *current = BobState::Idle;
            println!("Bob deactivated: synthetic mouse-up sent.");

            if let Err(error) = status::set_status("bob", false, None) {
                eprintln!("Bob: Failed to update status: {}", error);
            }
        }
    }

    Ok(())
}

/// Restarts Bob if it is currently active. Used when the user presses ESC to close the inventory menu.
pub fn restart() -> Result<(), String> {
    let mut current = state().lock().unwrap();

    if *current != BobState::Holding {
        return Ok(());
    }

    let button = crate::config::config::get()
        .get_mouse("primary_use")
        .ok_or("Bob: PrimaryUse missing from config")?;

    mouse_button_up(button)
        .map_err(|error| format!("Bob: Failed to release mouse button: {}", error))?;

    *current = BobState::Idle;

    if let Err(error) = status::set_status("bob", false, None) {
        eprintln!("Bob: Failed to update status: {}", error);
    }

    match mouse_button_down(button) {
        Ok(()) => {
            *current = BobState::Holding;

            if let Err(error) = status::set_status("bob", true, None) {
                eprintln!("Bob: Failed to update status: {}", error);
            }

            println!("Bob restarted successfully.");
        }
        Err(error) => {
            eprintln!("Bob: Failed to re-press mouse button: {}", error);
        }
    }

    Ok(())
}

pub fn init() -> Result<(), String> {
    Ok(())
}
