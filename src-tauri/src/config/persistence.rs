use crate::{
    config,
    input::core::{
        key::{named_key_to_scancode, scancode_to_name},
        mouse::MouseButton,
    },
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::Path};

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct SavedSettings {
    buy_twice: bool,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(default)]
struct SavedConfig {
    keys: HashMap<String, String>,
    mouse_buttons: HashMap<String, String>,
    settings: SavedSettings,
}

impl Default for SavedSettings {
    fn default() -> Self {
        Self { buy_twice: false }
    }
}

fn mouse_button_to_string(button: MouseButton) -> String {
    match button {
        MouseButton::Left => "LeftMouseButton",
        MouseButton::Right => "RightMouseButton",
        MouseButton::Middle => "MiddleMouseButton",
    }
    .to_string()
}

fn string_to_mouse_button(value: &str) -> Option<MouseButton> {
    match value {
        "LeftMouseButton" => Some(MouseButton::Left),
        "RightMouseButton" => Some(MouseButton::Right),
        "MiddleMouseButton" => Some(MouseButton::Middle),
        _ => None,
    }
}

/// Saves the current active bindings to JSON.
pub fn save(path: &Path) -> Result<(), String> {
    let current = config::config::get();

    let mut saved = SavedConfig::default();

    for (name, key) in current.key_bindings() {
        saved.keys.insert(name, scancode_to_name(key));
    }

    for (name, button) in current.mouse_bindings() {
        saved
            .mouse_buttons
            .insert(name, mouse_button_to_string(button));
    }

    saved.settings.buy_twice = crate::feat::logistics::is_buy_twice_enabled();

    let json = serde_json::to_string_pretty(&saved)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;

    fs::write(path, json).map_err(|e| format!("Failed to save config: {}", e))?;

    Ok(())
}

/// Loads saved bindings and overrides the active defaults.
pub fn load(path: &Path) -> Result<(), String> {
    if !path.exists() {
        println!("Config file not found. Creating with default bindings...");
        return save(path);
    }

    let contents = fs::read_to_string(path).map_err(|e| format!("Failed to read config: {}", e))?;

    let saved: SavedConfig =
        serde_json::from_str(&contents).map_err(|e| format!("Failed to parse config: {}", e))?;

    let mut updated = {
        let current = config::config::get();
        current.clone()
    };

    for (name, value) in saved.keys {
        if !updated.keys.contains_key(&name) {
            continue;
        }

        match named_key_to_scancode(&value) {
            Ok(key) => {
                updated.keys.insert(name, key);
            }
            Err(error) => {
                eprintln!("Ignoring invalid saved key '{}': {}", name, error);
            }
        }
    }

    for (name, value) in saved.mouse_buttons {
        if !updated.mouse_buttons.contains_key(&name) {
            continue;
        }

        match string_to_mouse_button(&value) {
            Some(button) => {
                updated.mouse_buttons.insert(name, button);
            }
            None => {
                eprintln!("Ignoring invalid saved mouse binding '{}'", name);
            }
        }
    }

    crate::feat::logistics::set_buy_twice(saved.settings.buy_twice);

    config::config::replace(updated)?;

    Ok(())
}
