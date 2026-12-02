use crate::{
    config::game_config_parser::read_game_bindings,
    input::core::{
        key::{ScanCode, named_key_to_scancode},
        mouse::MouseButton,
    },
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{OnceLock, RwLock},
};
use tauri::Emitter;

#[derive(Clone, PartialEq, Eq)]
pub struct InputConfig {
    pub(crate) keys: HashMap<String, ScanCode>,
    pub(crate) mouse_buttons: HashMap<String, MouseButton>,
}

#[derive(serde::Serialize)]
struct KeybindsUpdated {
    keybinds: Vec<crate::commands::bindings::KeybindInfo>,
    defaults: Vec<crate::commands::bindings::KeybindInfo>,
}

static DEFAULTS: OnceLock<RwLock<InputConfig>> = OnceLock::new();
static CONFIG: OnceLock<RwLock<InputConfig>> = OnceLock::new();
static CONFIG_PATH: OnceLock<PathBuf> = OnceLock::new();

impl InputConfig {
    pub fn get(&self, name: &str) -> Option<ScanCode> {
        self.keys.get(name).copied()
    }

    pub fn get_mouse(&self, name: &str) -> Option<MouseButton> {
        self.mouse_buttons.get(name).copied()
    }

    pub fn key_bindings(&self) -> Vec<(String, ScanCode)> {
        self.keys
            .iter()
            .map(|(name, key)| (name.clone(), *key))
            .collect()
    }

    pub fn mouse_bindings(&self) -> Vec<(String, MouseButton)> {
        self.mouse_buttons
            .iter()
            .map(|(name, button)| (name.clone(), *button))
            .collect()
    }
}

/// Returns a read-only reference to the current keybinds.
pub fn get() -> std::sync::RwLockReadGuard<'static, InputConfig> {
    CONFIG
        .get()
        .expect("Input config not initialized")
        .read()
        .unwrap()
}

/// Replaces the current keybinds with the updated ones.
pub(crate) fn replace(updated: InputConfig) -> Result<(), String> {
    let mut current = CONFIG
        .get()
        .expect("Input config not initialized")
        .write()
        .unwrap();

    *current = updated;

    Ok(())
}

pub fn config_path() -> &'static std::path::Path {
    CONFIG_PATH.get().expect("Config path not initialized")
}

pub fn get_default_key_binding(name: &str) -> Option<ScanCode> {
    DEFAULTS.get()?.read().unwrap().keys.get(name).copied()
}

pub fn get_default_mouse_binding(name: &str) -> Option<MouseButton> {
    DEFAULTS
        .get()?
        .read()
        .unwrap()
        .mouse_buttons
        .get(name)
        .copied()
}

pub fn get_default() -> std::sync::RwLockReadGuard<'static, InputConfig> {
    DEFAULTS
        .get()
        .expect("Input defaults not initialized")
        .read()
        .unwrap()
}

/// Sets a keyboard binding and saves the updated config to disk.
pub fn set_key_binding(name: &str, key: ScanCode) -> Result<(), String> {
    {
        let mut config = CONFIG
            .get()
            .expect("Input config not initialized")
            .write()
            .unwrap();

        let binding = config
            .keys
            .get_mut(name)
            .ok_or_else(|| format!("Unknown keyboard binding: {}", name))?;

        *binding = key;
    }

    crate::config::persistence::save(config_path())
}

/// Swaps two keyboard bindings and saves the updated config to disk. Used by the Logistics feature.
pub fn swap_key_bindings(first: &str, second: &str) -> Result<(), String> {
    if first == second {
        return Ok(());
    }

    {
        let mut config = CONFIG
            .get()
            .expect("Input config not initialized")
            .write()
            .unwrap();

        let first_key = *config
            .keys
            .get(first)
            .ok_or_else(|| format!("Unknown keyboard binding: {}", first))?;
        let second_key = *config
            .keys
            .get(second)
            .ok_or_else(|| format!("Unknown keyboard binding: {}", second))?;

        config.keys.insert(first.to_string(), second_key);
        config.keys.insert(second.to_string(), first_key);
    }

    crate::config::persistence::save(config_path())
}

/// Sets the mouse button binding for building.
pub fn set_mouse_binding(name: &str, button: MouseButton) -> Result<(), String> {
    {
        let mut config = CONFIG
            .get()
            .expect("Input config not initialized")
            .write()
            .unwrap();

        let binding = config
            .mouse_buttons
            .get_mut(name)
            .ok_or_else(|| format!("Unknown mouse binding: {}", name))?;

        *binding = button;
    }

    crate::config::persistence::save(config_path())
}

fn resolve_mouse_binding(
    bindings: &HashMap<String, String>,
    name: &str,
    default: MouseButton,
) -> Result<MouseButton, String> {
    match bindings.get(name).map(String::as_str) {
        Some("LeftMouseButton") => Ok(MouseButton::Left),
        Some("RightMouseButton") => Ok(MouseButton::Right),
        Some("MiddleMouseButton") => Ok(MouseButton::Middle),
        Some(key) => Err(format!("Unsupported mouse binding: {}", key)),
        None => Ok(default),
    }
}

// Resolves a keyboard binding from the given config or returns the default.
fn resolve_binding(
    bindings: &HashMap<String, String>,
    name: &str,
    default: ScanCode,
) -> Result<ScanCode, String> {
    match bindings.get(name) {
        Some(key) => named_key_to_scancode(key)
            .map_err(|e| format!("Invalid Wardogs binding '{}': {}", name, e)),
        None => Ok(default),
    }
}

// Builds the built-in defaults independently of the game's optional config file.
fn build_defaults() -> Result<InputConfig, String> {
    build_defaults_from_game_bindings(&HashMap::new())
}

fn build_defaults_from_game_bindings(
    game_bindings: &HashMap<String, String>,
) -> Result<InputConfig, String> {
    let w = ScanCode {
        code: 0x11,
        extended: false,
    };
    let s = ScanCode {
        code: 0x1F,
        extended: false,
    };
    let f = ScanCode {
        code: 0x21,
        extended: false,
    };
    let b = ScanCode {
        code: 0x30,
        extended: false,
    };

    let left_shift = ScanCode {
        code: 0x2A,
        extended: false,
    };
    let left_ctrl = ScanCode {
        code: 0x1D,
        extended: false,
    };
    let left_alt = ScanCode {
        code: 0x38,
        extended: false,
    };

    let mut keys = HashMap::new();

    // Ground vehicle controls.
    let throttle = resolve_binding(&game_bindings, "throttle", w)?;
    let brake = resolve_binding(&game_bindings, "brake", s)?;

    // Helicopter collective controls.
    let collective_raise = resolve_binding(&game_bindings, "collective_raise", left_shift)?;
    let collective_lower = resolve_binding(&game_bindings, "collective_lower", left_ctrl)?;

    keys.insert("collective_raise".into(), collective_raise);
    keys.insert("forward_cancel_1".into(), collective_lower);

    // Player interaction and logistics menu.
    let deposit = resolve_binding(&game_bindings, "interact", f)?;
    let logi_menu = resolve_binding(&game_bindings, "open_garage", b)?;

    keys.insert("deposit".into(), deposit);
    keys.insert("logi_menu".into(), logi_menu);

    // Forward holder controls.
    keys.insert("forward".into(), throttle);
    keys.insert("forward_cancel_2".into(), brake);
    keys.insert("forward_modifier".into(), left_alt);

    // Bob modifier.
    keys.insert("bob_modifier".into(), named_key_to_scancode("LALT")?);

    // logistics hotkeys.
    keys.insert("logi_build".into(), named_key_to_scancode("F9")?);
    keys.insert("logi_ammo".into(), named_key_to_scancode("F10")?);
    keys.insert("logi_fuel".into(), named_key_to_scancode("F11")?);
    keys.insert("logi_mech".into(), named_key_to_scancode("F12")?);

    let mut mouse_buttons = HashMap::new();

    let primary_use = resolve_mouse_binding(&game_bindings, "primary_use", MouseButton::Left)?;

    mouse_buttons.insert("primary_use".into(), primary_use);

    Ok(InputConfig {
        keys,
        mouse_buttons,
    })
}

pub(super) fn refresh_defaults_from_game_config(app: &tauri::AppHandle) -> Result<(), String> {
    let old_defaults = get_default().clone();
    let game_bindings = read_game_bindings()?;
    let new_defaults = build_defaults_from_game_bindings(&game_bindings)?;
    let mut defaults = DEFAULTS
        .get()
        .expect("Input defaults not initialized")
        .write()
        .unwrap();
    let mut current = CONFIG
        .get()
        .expect("Input config not initialized")
        .write()
        .unwrap();
    let (updated, rebinds) =
        migrate_default_aligned_bindings(&old_defaults, &current, &new_defaults);

    let defaults_changed = *defaults != new_defaults;
    let active_config_changed = *current != updated;
    *defaults = new_defaults;
    *current = updated;
    drop(current);
    drop(defaults);

    if !defaults_changed {
        return Ok(());
    }

    let mut errors = Vec::new();
    if active_config_changed {
        if let Err(error) = crate::config::persistence::save(config_path()) {
            errors.push(format!("Failed to save updated bindings: {}", error));
        }
        if rebinds.heli {
            if let Err(error) = crate::feat::forward::rebind_heli() {
                errors.push(format!("Failed to rebind helicopter controls: {}", error));
            }
        }
        if rebinds.ground {
            if let Err(error) = crate::feat::forward::rebind_ground() {
                errors.push(format!("Failed to rebind ground controls: {}", error));
            }
        }
        if rebinds.deposit {
            if let Err(error) = crate::feat::deposit::rebind() {
                errors.push(format!("Failed to rebind deposit control: {}", error));
            }
        }
    }

    let keybinds = crate::commands::bindings::get_keybinds_data();
    if active_config_changed {
        if let Err(error) = app.emit_to("overlay", "overlay-hotkeys", &keybinds) {
            errors.push(format!("Failed to update overlay keybinds: {}", error));
        }
    }

    let update = KeybindsUpdated {
        keybinds,
        defaults: crate::commands::bindings::get_default_keybinds_data(),
    };
    if let Err(error) = app.emit("keybinds-updated", &update) {
        errors.push(format!(
            "Failed to notify the UI of updated keybinds: {}",
            error
        ));
    }

    if errors.is_empty() {
        println!("Updated bindings to match changed Wardogs defaults.");
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

#[derive(Default)]
struct FeatureRebinds {
    heli: bool,
    ground: bool,
    deposit: bool,
}

fn migrate_default_aligned_bindings(
    old_defaults: &InputConfig,
    current: &InputConfig,
    new_defaults: &InputConfig,
) -> (InputConfig, FeatureRebinds) {
    let mut updated = current.clone();
    let mut rebinds = FeatureRebinds::default();

    for (name, new_key) in &new_defaults.keys {
        let Some(old_key) = old_defaults.keys.get(name) else {
            continue;
        };
        if current.keys.get(name) != Some(old_key) || updated.keys.get(name) == Some(new_key) {
            continue;
        }

        updated.keys.insert(name.clone(), *new_key);
        match name.as_str() {
            "collective_raise" | "forward_cancel_1" => rebinds.heli = true,
            "forward" | "forward_cancel_2" => rebinds.ground = true,
            "forward_modifier" => {
                rebinds.heli = true;
                rebinds.ground = true;
            }
            "deposit" => rebinds.deposit = true,
            _ => {}
        }
    }

    for (name, new_button) in &new_defaults.mouse_buttons {
        let Some(old_button) = old_defaults.mouse_buttons.get(name) else {
            continue;
        };
        if current.mouse_buttons.get(name) == Some(old_button) {
            updated.mouse_buttons.insert(name.clone(), *new_button);
        }
    }

    (updated, rebinds)
}

// Initializes defaults and active bindings.
pub fn init(path: &std::path::Path) -> Result<(), String> {
    let defaults = match read_game_bindings()
        .and_then(|game_bindings| build_defaults_from_game_bindings(&game_bindings))
    {
        Ok(defaults) => defaults,
        Err(error) => {
            eprintln!(
                "Could not load Wardogs bindings; using built-in defaults: {}",
                error
            );
            build_defaults()?
        }
    };

    DEFAULTS
        .set(RwLock::new(defaults.clone()))
        .map_err(|_| "Input defaults already initialized".to_string())?;

    CONFIG
        .set(RwLock::new(defaults))
        .map_err(|_| "Input config already initialized".to_string())?;

    CONFIG_PATH
        .set(path.to_path_buf())
        .map_err(|_| "Config path already initialized".to_string())?;

    crate::config::persistence::load(path)?;

    print_bindings();

    Ok(())
}

pub fn print_bindings() {
    let config = get();

    println!("\n========== INPUT CONFIG ==========");

    for (name, scancode) in &config.keys {
        println!(
            "{:<20} | {}",
            name,
            crate::input::core::key::scancode_to_name(*scancode)
        );
    }

    for (name, button) in &config.mouse_buttons {
        println!("{:<20} | {:?}", name, button);
    }

    println!("==================================\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(forward: u32, deposit: u32, primary_use: MouseButton) -> InputConfig {
        InputConfig {
            keys: HashMap::from([
                (
                    "forward".to_string(),
                    ScanCode {
                        code: forward,
                        extended: false,
                    },
                ),
                (
                    "deposit".to_string(),
                    ScanCode {
                        code: deposit,
                        extended: false,
                    },
                ),
            ]),
            mouse_buttons: HashMap::from([("primary_use".to_string(), primary_use)]),
        }
    }

    #[test]
    fn updates_only_bindings_still_matching_old_defaults() {
        let old_defaults = config(0x11, 0x21, MouseButton::Left);
        let current = config(0x11, 0x30, MouseButton::Left);
        let new_defaults = config(0x20, 0x22, MouseButton::Right);

        let (updated, rebinds) =
            migrate_default_aligned_bindings(&old_defaults, &current, &new_defaults);

        assert_eq!(updated.get("forward").unwrap().code, 0x20);
        assert_eq!(updated.get("deposit").unwrap().code, 0x30);
        assert_eq!(updated.get_mouse("primary_use"), Some(MouseButton::Right));
        assert!(rebinds.ground);
        assert!(!rebinds.deposit);
    }

    #[test]
    fn built_in_defaults_do_not_require_game_bindings() {
        let defaults = build_defaults().unwrap();

        assert_eq!(
            defaults.get("forward"),
            Some(ScanCode {
                code: 0x11,
                extended: false
            })
        );
        assert_eq!(
            defaults.get("forward_cancel_2"),
            Some(ScanCode {
                code: 0x1F,
                extended: false
            })
        );
        assert_eq!(defaults.get_mouse("primary_use"), Some(MouseButton::Left));
    }
}
