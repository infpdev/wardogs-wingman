use std::sync::{Mutex, OnceLock};

use crate::{
    input::{
        core::{
            event::{KeyEvent, KeyState},
            registry::{register_combo_handler, register_scancode_handler},
        },
        platform::injector::{key_down, key_up},
    },
    wardogs::status,
};

#[derive(Debug, PartialEq, Eq)]
enum ForwardState {
    Idle,
    WaitingForRelease,
    Holding(crate::input::core::key::ScanCode),
}

static STATE: OnceLock<Mutex<ForwardState>> = OnceLock::new();

fn state() -> &'static Mutex<ForwardState> {
    STATE.get_or_init(|| Mutex::new(ForwardState::Idle))
}

fn on_forward(_event: KeyEvent) {
    let mut current = state().lock().unwrap();

    if *current == ForwardState::Idle {
        *current = ForwardState::WaitingForRelease;
        println!("Forward activated. Waiting for activation key release...");
    }
}

// Called when either activation key is released.
fn on_key_release_for(event: KeyEvent, helicopter: bool) {
    if event.state != KeyState::Released {
        return;
    }

    let config = crate::config::config::get();

    let hold_key = if helicopter {
        config.get("collective_raise").unwrap()
    } else {
        config.get("forward").unwrap()
    };

    if event.scancode != hold_key {
        return;
    }

    let should_hold = {
        let mut current = state().lock().unwrap();

        if *current == ForwardState::WaitingForRelease {
            *current = ForwardState::Holding(hold_key);
            true
        } else {
            false
        }
    };

    if should_hold {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(30));

            let mut current = state().lock().unwrap();

            if !matches!(*current, ForwardState::Holding(key) if key == hold_key) {
                return;
            }
            if let Err(error) = key_down(hold_key) {
                *current = ForwardState::Idle;
                eprintln!("Failed to send synthetic key-down: {}", error);
            } else {
                println!("Synthetic key-down sent: {:?}", hold_key);
                if let Err(error) = status::set_status(
                    "forward",
                    true,
                    Some(crate::input::core::key::scancode_to_name(hold_key)),
                ) {
                    eprintln!("Failed to update forward status: {}", error);
                }
            }
        });
    }
}

/// Called when either movement key is pressed, to cancel Forward if it's active.
fn on_movement_key_for(event: KeyEvent, helicopter: bool) {
    if event.state != KeyState::Pressed {
        return;
    }

    let config = crate::config::config::get();

    let (hold_key, cancel_key) = if helicopter {
        (
            config.get("collective_raise").unwrap(),
            config.get("forward_cancel_1").unwrap(),
        )
    } else {
        (
            config.get("forward").unwrap(),
            config.get("forward_cancel_2").unwrap(),
        )
    };

    if event.scancode != hold_key && event.scancode != cancel_key {
        return;
    }

    let held_key = {
        let current = state().lock().unwrap();

        match *current {
            ForwardState::Holding(key) if event.scancode == key || event.scancode == cancel_key => {
                Some(key)
            }
            _ => None,
        }
    };

    if let Some(held_key) = held_key {
        if let Err(error) = key_up(held_key) {
            eprintln!("Failed to release synthetic key: {}", error);
        } else {
            *state().lock().unwrap() = ForwardState::Idle;
            println!("Forward deactivated: {:?}", held_key);

            if let Err(error) = status::set_status("forward", false, None) {
                eprintln!("Failed to update forward status: {}", error);
            }
        }
    }
}

/// Rebinds the Forward feature's heli controls to the updated keys in the config.
pub fn rebind_heli() -> Result<(), String> {
    use crate::input::core::registry::{unregister_combo_callback, unregister_scancode_callback};

    deactivate()?;

    unregister_combo_callback(on_heli_forward);
    unregister_scancode_callback(on_heli_key_release);
    unregister_scancode_callback(on_heli_movement_key);

    let config = crate::config::config::get();

    let raise = config
        .get("collective_raise")
        .ok_or("Missing collective raise")?;
    let lower = config
        .get("forward_cancel_1")
        .ok_or("Missing collective lower")?;
    let modifier = config
        .get("forward_modifier")
        .ok_or("Missing forward modifier")?;

    register_combo_handler(vec![modifier, raise], on_heli_forward);

    let mut keys = vec![raise, lower];
    keys.sort_by_key(|key| (key.code, key.extended));
    keys.dedup();

    register_scancode_handler(raise, on_heli_key_release, false);

    for key in keys {
        register_scancode_handler(key, on_heli_movement_key, false);
    }

    Ok(())
}

/// Rebinds the Forward feature's ground controls to the updated keys in the config.
pub fn rebind_ground() -> Result<(), String> {
    use crate::input::core::registry::{unregister_combo_callback, unregister_scancode_callback};

    deactivate()?;

    unregister_combo_callback(on_ground_forward);
    unregister_scancode_callback(on_ground_key_release);
    unregister_scancode_callback(on_ground_movement_key);

    let config = crate::config::config::get();

    let forward = config.get("forward").ok_or("Missing forward")?;
    let brake = config.get("forward_cancel_2").ok_or("Missing brake")?;
    let modifier = config
        .get("forward_modifier")
        .ok_or("Missing forward modifier")?;

    register_combo_handler(vec![modifier, forward], on_ground_forward);

    let mut keys = vec![forward, brake];
    keys.sort_by_key(|key| (key.code, key.extended));
    keys.dedup();

    register_scancode_handler(forward, on_ground_key_release, false);

    for key in keys {
        register_scancode_handler(key, on_ground_movement_key, false);
    }

    Ok(())
}

// Helicopter callbacks
fn on_heli_forward(event: KeyEvent) {
    on_forward(event);
}

fn on_heli_key_release(event: KeyEvent) {
    on_key_release_for(event, true);
}

fn on_heli_movement_key(event: KeyEvent) {
    on_movement_key_for(event, true);
}

// Ground vehicle callbacks
fn on_ground_forward(event: KeyEvent) {
    on_forward(event);
}

fn on_ground_key_release(event: KeyEvent) {
    on_key_release_for(event, false);
}

fn on_ground_movement_key(event: KeyEvent) {
    on_movement_key_for(event, false);
}

/// Deactivates Forward if it is currently active. Returns an error if the synthetic key-up could not be sent.
/// Used to stop Forward when the game loses focus.
pub fn deactivate() -> Result<(), String> {
    let mut current = state().lock().unwrap();

    match *current {
        ForwardState::Idle => return Ok(()),

        ForwardState::WaitingForRelease => {
            *current = ForwardState::Idle;
            println!("Forward deactivation: pending activation cancelled.");
        }

        ForwardState::Holding(hold_key) => {
            key_up(hold_key)
                .map_err(|error| format!("Forward: Failed to release synthetic key: {}", error))?;

            *current = ForwardState::Idle;
            println!("Forward deactivated: synthetic key-up sent.");

            if let Err(error) = status::set_status("forward", false, None) {
                eprintln!("Forward: Failed to update status: {}", error);
            }
        }
    }

    Ok(())
}

/// Restarts Forward if it is currently active. Used when the user presses ESC to close the inventory menu.
pub fn restart() -> Result<(), String> {
    let mut current = state().lock().unwrap();

    let hold_key = match *current {
        ForwardState::Holding(key) => key,
        _ => return Ok(()),
    };

    key_up(hold_key)
        .map_err(|error| format!("Forward: Failed to release synthetic key: {}", error))?;

    *current = ForwardState::Idle;

    if let Err(error) = status::set_status("forward", false, None) {
        eprintln!("Forward: Failed to update status: {}", error);
    }

    match key_down(hold_key) {
        Ok(()) => {
            *current = ForwardState::Holding(hold_key);

            if let Err(error) = status::set_status(
                "forward",
                true,
                Some(crate::input::core::key::scancode_to_name(hold_key)),
            ) {
                eprintln!("Forward: Failed to update status: {}", error);
            }

            println!("Forward restarted successfully: {:?}", hold_key);
        }
        Err(error) => {
            eprintln!("Forward: Failed to re-press synthetic key: {}", error);
        }
    }

    Ok(())
}

pub fn init() -> Result<(), String> {
    rebind_heli()?;
    rebind_ground()?;
    Ok(())
}
