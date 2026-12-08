#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use wingman::{eprintln, println, wardogs::wardogs::focus_wardogs};

fn main() {
    let log_path = std::path::PathBuf::from("wingman.log");

    if let Err(error) = wingman::logging::init(&log_path) {
        eprintln!("Logger initialization failed: {}", error);
    }

    if let Err(error) = focus_wardogs() {
        eprintln!("Failed to focus Wardogs: {}", error);
    }

    let config_path = std::path::PathBuf::from("keybinds.json");
    println!("Loading config from: {:?}", config_path);

    if let Err(error) = wingman::config::config::init(&config_path) {
        eprintln!("Config initialization failed: {}", error);
        return;
    }

    if let Err(error) = wingman::feat::forward::init() {
        eprintln!("Forward initialization failed: {}", error);
        return;
    }

    if let Err(error) = wingman::feat::deposit::init() {
        eprintln!("Deposit initialization failed: {}", error);
        return;
    }

    if let Err(error) = wingman::feat::logistics::init() {
        eprintln!("Logistics initialization failed: {}", error);
        return;
    }

    if let Err(error) = wingman::feat::bob::init() {
        eprintln!("Bob initialization failed: {}", error);
        return;
    }

    if let Err(error) = wingman::commands::bindings::init() {
        eprintln!("Global bindings initialization failed: {}", error);
        return;
    }

    // if let Err(error) = debug_set_keys() {
    //     eprintln!("Debug key setup failed: {}", error);
    // }

    wingman::run();
}

fn _debug_set_keys() -> Result<(), String> {
    // debug

    use wingman::commands::bindings::{set_ground_binding, set_heli_binding};

    // Test helicopter bindings
    set_heli_binding("collective_raise", "LSHIFT")?;
    set_heli_binding("forward_cancel_1", "LCTRL")?;

    // Test ground vehicle bindings
    set_ground_binding("forward", "U")?;
    set_ground_binding("forward_cancel_2", "I")?;

    use wingman::commands::bindings::set_logi_binding;

    set_logi_binding("logi_build", "F5")?;
    set_logi_binding("logi_ammo", "F6")?;
    set_logi_binding("logi_fuel", "F7")?;
    set_logi_binding("logi_mech", "F8")?;

    use wingman::commands::bindings::set_bob_modifier;

    set_bob_modifier("LCTRL")?;

    wingman::commands::bindings::set_deposit_binding("G")?;

    Ok(())
}
