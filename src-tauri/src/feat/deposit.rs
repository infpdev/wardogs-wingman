use std::{
    sync::{Mutex, OnceLock, RwLock},
    thread,
    time::Duration,
};

use crate::{
    config,
    input::{
        core::{
            event::{KeyEvent, KeyState},
            key::ScanCode,
        },
        platform::injector::{key_down, key_up},
    },
    wardogs::status,
};

const HOLD_DURATION: Duration = Duration::from_millis(1600);

#[derive(Default)]
struct DepositState {
    physical_down: bool,
    holding: bool,
    ignore_release: bool,
    generation: u64,
}

static KEY: OnceLock<RwLock<ScanCode>> = OnceLock::new();
static STATE: OnceLock<Mutex<DepositState>> = OnceLock::new();

fn state() -> &'static Mutex<DepositState> {
    STATE.get_or_init(|| Mutex::new(DepositState::default()))
}

/// Handles a key event for the Deposit feature. Returns true if the event should be blocked.
pub fn handle_event(event: KeyEvent) -> bool {
    let Some(key_lock) = KEY.get() else {
        return false;
    };

    let key = *key_lock.read().unwrap();

    let key_name = crate::input::core::key::scancode_to_name(key);

    if event.scancode != key {
        return false;
    }

    match event.state {
        KeyState::Pressed => {
            let (generation, action) = {
                let mut current = state().lock().unwrap();

                // Ignore keyboard auto-repeat.
                if current.physical_down {
                    return true;
                }

                current.physical_down = true;
                current.generation += 1;

                if current.holding {
                    // A new physical press cancels the synthetic hold.
                    current.holding = false;
                    current.ignore_release = true;
                    (current.generation, false)
                } else {
                    (current.generation, true)
                }
            };

            if action {
                if let Err(error) = key_down(key) {
                    let mut current = state().lock().unwrap();
                    current.physical_down = false;
                    current.generation += 1;
                    eprintln!("Failed to send {}-down: {}", key_name, error);
                    return true;
                }

                println!("{}-down sent. Waiting for hold threshold...", key_name);

                thread::spawn(move || {
                    thread::sleep(HOLD_DURATION);

                    let mut current = state().lock().unwrap();

                    if current.physical_down && current.generation == generation && !current.holding
                    {
                        current.holding = true;
                        println!("Deposit hold activated!");

                        if let Err(error) = status::set_status("deposit", true, None) {
                            eprintln!("Deposit: Failed to update status: {}", error);
                        }
                    }
                });
            } else {
                if let Err(error) = key_up(key) {
                    eprintln!("Failed to send {}-up: {}", key_name, error);
                } else {
                    println!("Deposit hold deactivated!");

                    if let Err(error) = status::set_status("deposit", false, None) {
                        eprintln!("Deposit: Failed to update status: {}", error);
                    }
                }
            }

            true
        }

        KeyState::Released => {
            let should_release = {
                let mut current = state().lock().unwrap();

                if current.ignore_release {
                    current.ignore_release = false;
                    current.physical_down = false;
                    current.generation += 1;
                    return true;
                }

                if !current.physical_down {
                    return true;
                }

                current.physical_down = false;
                current.generation += 1;

                // If the hold activated, keep synthetic F down.
                !current.holding
            };

            if should_release {
                if let Err(error) = key_up(key) {
                    eprintln!("Failed to send F-up: {}", error);
                } else {
                    println!("F released before threshold.");
                }
            }

            true
        }
    }
}

/// Deactivates Deposit if it is currently active. Returns an error if the synthetic key-up could not be sent.
/// Used to stop Deposit when the game loses focus.
pub fn deactivate() -> Result<(), String> {
    let mut current = state().lock().unwrap();

    // Invalidate any pending 1500 ms activation thread.
    current.generation += 1;

    let should_release = current.physical_down || current.holding;
    let was_holding = current.holding;

    if should_release {
        let key = *KEY
            .get()
            .ok_or("Deposit holder not initialized")?
            .read()
            .unwrap();

        key_up(key)
            .map_err(|error| format!("Deposit: Failed to release synthetic key: {}", error))?;

        println!("Deposit deactivated: synthetic key-up sent.");
    }

    current.physical_down = false;
    current.holding = false;
    current.ignore_release = false;

    drop(current);

    if was_holding {
        if let Err(error) = status::set_status("deposit", false, None) {
            eprintln!("Deposit: Failed to update status: {}", error);
        }
    }

    Ok(())
}

/// Restarts Deposit if it is currently active. Used when the user presses ESC to close the inventory menu.
pub fn restart() -> Result<(), String> {
    let mut current = state().lock().unwrap();

    if !current.holding {
        return Ok(());
    }

    let key = *KEY
        .get()
        .ok_or("Deposit holder not initialized")?
        .read()
        .unwrap();

    let key_name = crate::input::core::key::scancode_to_name(key);

    key_up(key).map_err(|error| format!("Deposit: Failed to release {}: {}", key_name, error))?;

    current.holding = false;

    if let Err(error) = status::set_status("deposit", false, None) {
        eprintln!("Deposit: Failed to update status: {}", error);
    }

    match key_down(key) {
        Ok(()) => {
            current.holding = true;

            if let Err(error) = status::set_status("deposit", true, None) {
                eprintln!("Deposit: Failed to update status: {}", error);
            }

            println!("Deposit restarted: {} pressed again.", key_name);
        }
        Err(error) => {
            eprintln!("Deposit: Failed to re-press {}: {}", key_name, error);
        }
    }

    Ok(())
}

/// Rebinds the Deposit key to the updated key in the config.
pub fn rebind() -> Result<(), String> {
    let key = config::config::get()
        .get("deposit")
        .ok_or("Deposit key missing from config")?;

    let key_lock = KEY.get().ok_or("Deposit holder not initialized")?;

    let current = state().lock().unwrap();

    if current.physical_down || current.holding {
        deactivate()?;
    }

    drop(current);

    *key_lock.write().unwrap() = key;

    Ok(())
}

pub fn init() -> Result<(), String> {
    let key = config::config::get()
        .get("deposit")
        .ok_or("Deposit key missing from config")?;

    KEY.set(RwLock::new(key))
        .map_err(|_| "Deposit holder already initialized".to_string())?;

    println!("Deposit holder registered.");

    Ok(())
}
