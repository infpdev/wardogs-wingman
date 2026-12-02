use crate::{
    config,
    feat::{bob, deposit, forward},
    input::core::{
        event::{KeyEvent, KeyState},
        key::{named_key_to_scancode, scancode_to_name},
        mouse::MouseButton,
        registry::{clear_pressed_keys, register_scancode_handler},
    },
};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeybindInfo {
    pub name: String,
    pub label: String,
    pub key: String,
    pub kind: String,
}

/// Returns all currently configured keyboard and mouse bindings.
pub fn get_keybinds_data() -> Vec<KeybindInfo> {
    let config = config::config::get();
    keybinds_from_config(&config)
}

/// Returns the initial defaults for all keyboard and mouse bindings.
pub fn get_default_keybinds_data() -> Vec<KeybindInfo> {
    keybinds_from_config(&config::config::get_default())
}

fn keybinds_from_config(config: &config::config::InputConfig) -> Vec<KeybindInfo> {
    let mut result = Vec::new();

    for (name, scancode) in config.key_bindings() {
        result.push(KeybindInfo {
            label: get_label(&name),
            name,
            key: scancode_to_name(scancode),
            kind: "keyboard".into(),
        });
    }

    for (name, button) in config.mouse_bindings() {
        result.push(KeybindInfo {
            label: get_label(&name),
            name,
            key: mouse_button_name(button),
            kind: "mouse".into(),
        });
    }

    result.sort_by(|a, b| a.name.cmp(&b.name));

    result
}

/// Sets a helicopter binding and rebinds the helicopter forward keys.
pub fn set_heli_binding(name: &str, key: &str) -> Result<(), String> {
    let scancode = named_key_to_scancode(key)?;

    match name {
        "collective_raise" | "forward_cancel_1" => {
            config::config::set_key_binding(name, scancode)?;
            crate::feat::forward::rebind_heli()?;
            println!("Helicopter binding set: {} -> {}", name, key);
        }
        _ => return Err(format!("Invalid helicopter binding: {}", name)),
    }

    Ok(())
}

/// Sets a ground vehicle binding and rebinds the ground vehicle forward keys.
pub fn set_ground_binding(name: &str, key: &str) -> Result<(), String> {
    let scancode = named_key_to_scancode(key)?;

    match name {
        "forward" | "forward_cancel_2" => {
            config::config::set_key_binding(name, scancode)?;
            crate::feat::forward::rebind_ground()?;
            println!("Ground vehicle binding set: {} -> {}", name, key);
        }
        _ => return Err(format!("Invalid ground vehicle binding: {}", name)),
    }

    Ok(())
}

/// Sets the forward modifier binding for the heli and ground vehicles.
pub fn set_forward_modifier(key: &str) -> Result<(), String> {
    let scancode = named_key_to_scancode(key)?;

    config::config::set_key_binding("forward_modifier", scancode)?;

    println!("Forward modifier binding set: forward_modifier -> {}", key);
    crate::feat::forward::rebind_heli()?;
    crate::feat::forward::rebind_ground()?;

    Ok(())
}

/// Sets the bob modifier binding.
pub fn set_bob_modifier(key: &str) -> Result<(), String> {
    let scancode = named_key_to_scancode(key)?;

    config::config::set_key_binding("bob_modifier", scancode)?;

    println!("Bob modifier updated: {}", scancode_to_name(scancode));

    Ok(())
}

/// Sets the deposit binding.
pub fn set_deposit_binding(key: &str) -> Result<(), String> {
    let scancode = named_key_to_scancode(key)?;

    config::config::set_key_binding("deposit", scancode)?;

    println!("Deposit binding updated: {}", scancode_to_name(scancode));

    crate::feat::deposit::rebind()
}

/// Sets a logistics binding and rebinds the logistics keys.
pub fn set_logi_binding(name: &str, key: &str) -> Result<(), String> {
    const LOGISTICS_BINDINGS: [&str; 4] = ["logi_build", "logi_ammo", "logi_fuel", "logi_mech"];

    if !LOGISTICS_BINDINGS.contains(&name) {
        return Err(format!("Invalid logistics binding: {}", name));
    }

    let scancode = named_key_to_scancode(key)?;
    let active_config = config::config::get();
    let current_scancode = active_config
        .get(name)
        .ok_or_else(|| format!("Unknown keyboard binding: {}", name))?;
    let conflicting_binding = LOGISTICS_BINDINGS
        .iter()
        .copied()
        .find(|other| *other != name && active_config.get(other) == Some(scancode));
    drop(active_config);

    if current_scancode == scancode {
        return Ok(());
    }

    if let Some(other) = conflicting_binding {
        config::config::swap_key_bindings(name, other)?;
    } else {
        config::config::set_key_binding(name, scancode)?;
    }

    println!(
        "Logistics binding updated: {} -> {}",
        name,
        scancode_to_name(scancode)
    );

    crate::feat::logistics::rebind()
}

/// Sets the mouse button binding for building.
pub fn set_primary_use_binding(button: &str) -> Result<(), String> {
    let mouse_button = match button.to_ascii_lowercase().as_str() {
        "left" | "leftmousebutton" | "left mouse" => MouseButton::Left,
        "right" | "rightmousebutton" | "right mouse" => MouseButton::Right,
        "middle" | "middlemousebutton" | "middle mouse" => MouseButton::Middle,
        _ => return Err(format!("Invalid mouse button: {}", button)),
    };

    config::config::set_mouse_binding("primary_use", mouse_button)?;

    println!("Primary use binding updated: {:?}", mouse_button);

    Ok(())
}

fn get_label(name: &str) -> String {
    match name {
        "forward" => "Forward",
        "forward_cancel_1" => "Collective Lower",
        "forward_cancel_2" => "Brake",
        "forward_modifier" => "Forward Modifier",
        "collective_raise" => "Collective Raise",
        "deposit" => "Interact",
        "logi_menu" => "Open Garage",
        "bob_modifier" => "Bob Modifier",
        "logi_build" => "Build",
        "logi_ammo" => "Ammo",
        "logi_fuel" => "Fuel",
        "logi_mech" => "Mechanic",
        "primary_use" => "Primary Use",
        _ => name,
    }
    .to_string()
}

fn mouse_button_name(button: MouseButton) -> String {
    match button {
        MouseButton::Left => "Left Mouse",
        MouseButton::Right => "Right Mouse",
        MouseButton::Middle => "Middle Mouse",
    }
    .to_string()
}

/// Restarts all held keys on pressing ESC or TAB.
fn on_restart_holders(event: KeyEvent) {
    if event.state != KeyState::Pressed {
        clear_pressed_keys();
        return;
    }

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(300));

        if !crate::wardogs::focus::is_game_focused() {
            clear_pressed_keys();
            return;
        }

        for (name, restart) in [
            ("Forward", forward::restart as fn() -> Result<(), String>),
            ("Deposit", deposit::restart),
            ("Bob", bob::restart),
        ] {
            if let Err(error) = restart() {
                eprintln!("{} restart failed: {}", name, error);
            }
        }
    });
}

/// Resets a binding to the Wardogs' binding.
pub fn reset_binding(name: &str) -> Result<(), String> {
    let defaults = config::config::get_default();

    if let Some(scancode) = defaults.keys.get(name).copied() {
        let key = scancode_to_name(scancode);

        return match name {
            "collective_raise" | "forward_cancel_1" => set_heli_binding(name, &key),
            "forward" | "forward_cancel_2" => set_ground_binding(name, &key),
            "forward_modifier" => set_forward_modifier(&key),
            "bob_modifier" => set_bob_modifier(&key),
            "deposit" => set_deposit_binding(&key),
            "logi_build" | "logi_ammo" | "logi_fuel" | "logi_mech" => set_logi_binding(name, &key),
            _ => Err(format!("Unknown keyboard binding: {}", name)),
        };
    }

    if name == "primary_use" {
        let button = defaults
            .mouse_buttons
            .get(name)
            .copied()
            .ok_or_else(|| format!("Unknown binding: {}", name))?;

        let button_name = mouse_button_name(button);
        return set_primary_use_binding(&button_name);
    }

    Err(format!("Unknown binding: {}", name))
}

pub fn init() -> Result<(), String> {
    for code in [0x01, 0x0F] {
        let key = crate::input::core::key::ScanCode {
            code,
            extended: false,
        };
        register_scancode_handler(key, on_restart_holders, false);
    }

    Ok(())
}
