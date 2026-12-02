use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

use crate::{
    config::{self, config::config_path, persistence::save},
    input::{
        core::{
            event::{KeyEvent, KeyState},
            key::{named_key_to_scancode, ScanCode},
            registry::{register_scancode_handler, unregister_scancode_callback},
        },
        platform::injector::{key_tap, mouse_click},
    },
};

const DELAY: Duration = Duration::from_millis(100);
static BUY_TWICE: AtomicBool = AtomicBool::new(false);
static FIRST_PURCHASE: AtomicBool = AtomicBool::new(true);

fn tap(key: ScanCode) -> Result<(), String> {
    key_tap(key)
}

/// Buys a logistics pallet of the specified type. If the "buy twice" option is enabled, it will buy two pallets.
fn buy_logistics(logi_type: &'static str) {
    thread::spawn(move || {
        let buy_twice = crate::feat::logistics::is_buy_twice_enabled();

        let result = (|| -> Result<(), String> {
            let b = crate::config::config::get()
                .get("logi_menu")
                .ok_or("Missing logistics menu key")?;

            let e = named_key_to_scancode("E")?;
            let escape = named_key_to_scancode("ESC")?;

            // Open logistics menu.
            tap(b)?;
            thread::sleep(DELAY);

            if FIRST_PURCHASE.swap(false, Ordering::Relaxed) {
                thread::sleep(DELAY * 5);
                tap(escape)?;
                thread::sleep(DELAY * 5);
                tap(b)?;
                thread::sleep(DELAY * 5);
            }

            fn buy_logi(logi_type: &'static str, e: ScanCode) -> Result<(), String> {
                mouse_click(950, 539)?;
                thread::sleep(DELAY);

                tap(e)?;
                thread::sleep(DELAY);

                // Select logistics type.
                let position = match logi_type {
                    "build" => (267, 290),
                    "ammo" => (543, 286),
                    "fuel" => (816, 299),
                    "mech" => (1075, 298),
                    _ => return Err(format!("Unknown logistics type: {}", logi_type)),
                };

                mouse_click(position.0, position.1)?;

                Ok(())
            }

            buy_logi(logi_type, e)?;

            if buy_twice {
                thread::sleep(DELAY * 4);
                buy_logi(logi_type, e)?;
            }

            // Close menus.
            // tap(escape)?;
            thread::sleep(DELAY);

            tap(escape)?;

            Ok(())
        })();

        if let Err(error) = result {
            eprintln!("Logistics purchase failed: {}", error);
        } else if buy_twice {
            println!("Purchased logistics twice: {}", logi_type);
        } else {
            println!("Purchased logistics: {}", logi_type);
        }
    });
}

pub fn is_buy_twice_enabled() -> bool {
    BUY_TWICE.load(Ordering::Relaxed)
}

/// Toggles the "buy twice" option for logistics purchases.
pub fn toggle_buy_twice() -> Result<bool, String> {
    let enabled = !is_buy_twice_enabled();
    set_buy_twice(enabled);

    save(config_path())?;
    Ok(enabled)
}

pub fn set_buy_twice(enabled: bool) {
    BUY_TWICE.store(enabled, Ordering::Relaxed);
}

fn on_build(event: KeyEvent) {
    if event.state == KeyState::Pressed {
        buy_logistics("build");
    }
}

fn on_ammo(event: KeyEvent) {
    if event.state == KeyState::Pressed {
        buy_logistics("ammo");
    }
}

fn on_fuel(event: KeyEvent) {
    if event.state == KeyState::Pressed {
        buy_logistics("fuel");
    }
}

fn on_mech(event: KeyEvent) {
    if event.state == KeyState::Pressed {
        buy_logistics("mech");
    }
}

/// Rebinds the logistics feature's keys to the updated keys in the config.
pub fn rebind() -> Result<(), String> {
    unregister_scancode_callback(on_build);
    unregister_scancode_callback(on_ammo);
    unregister_scancode_callback(on_fuel);
    unregister_scancode_callback(on_mech);

    let config = config::config::get();

    let build = config.get("logi_build").ok_or("Missing build binding")?;
    let ammo = config.get("logi_ammo").ok_or("Missing ammo binding")?;
    let fuel = config.get("logi_fuel").ok_or("Missing fuel binding")?;
    let mech = config.get("logi_mech").ok_or("Missing mech binding")?;

    register_scancode_handler(build, on_build, true);
    register_scancode_handler(ammo, on_ammo, true);
    register_scancode_handler(fuel, on_fuel, true);
    register_scancode_handler(mech, on_mech, true);

    Ok(())
}

pub fn init() -> Result<(), String> {
    rebind()?;
    Ok(())
}
