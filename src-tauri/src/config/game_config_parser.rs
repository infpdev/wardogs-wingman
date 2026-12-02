use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const SECTION: &str = "[/Script/BHEnhancedInput.BHEnhancedInputPlayerBinds]";

const ACTIONS: &[(&str, &str)] = &[
    (
        "Input.NamedActions.Vehicle.Collective.Raise",
        "collective_raise",
    ),
    (
        "Input.NamedActions.Vehicle.Collective.Lower",
        "collective_lower",
    ),
    ("Input.NamedActions.Vehicle.Throttle", "throttle"),
    ("Input.NamedActions.Vehicle.Brake", "brake"),
    ("Input.NamedActions.Player.Interact", "interact"),
    ("Input.NamedActions.Vehicle.OpenGarageVendor", "open_garage"),
    ("Input.NamedActions.HoldableItem.PrimaryUse", "primary_use"),
];

/// Reads the Wardogs keybindings from the GameUserSettings.ini file.
pub fn game_config_path() -> Result<PathBuf, String> {
    let local_appdata =
        std::env::var("LOCALAPPDATA").map_err(|_| "Could not locate LOCALAPPDATA".to_string())?;

    Ok(PathBuf::from(local_appdata)
        .join("Wardogs")
        .join("Saved")
        .join("Config")
        .join("WindowsClient")
        .join("GameUserSettings.ini"))
}

/// Reads the Wardogs keybindings from the GameUserSettings.ini file.
pub fn read_game_bindings() -> Result<HashMap<String, String>, String> {
    let path = game_config_path()?;
    let contents =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read Wardogs config: {}", e))?;

    parse_custom_bindings(&contents)
}

/// Parses the Wardogs keybindings from the GameUserSettings.ini file.
fn parse_custom_bindings(contents: &str) -> Result<HashMap<String, String>, String> {
    let section_start = contents
        .find(SECTION)
        .ok_or("Could not find Wardogs keybinding section")?;

    let section = &contents[section_start + SECTION.len()..];

    let section = section
        .split_once('[')
        .map(|(before, _)| before)
        .unwrap_or(section);

    let (_, bindings) = section
        .split_once("CustomKeybindings=")
        .ok_or("CustomKeybindings not found")?;

    let mut result = HashMap::new();

    // Find the opening parenthesis of the binding list.
    let list_start = bindings.find('(').ok_or("Empty CustomKeybindings list")?;

    let mut depth = 0;
    let mut entry_start = None;

    for (index, character) in bindings[list_start..].char_indices() {
        let absolute_index = list_start + index;

        match character {
            '(' => {
                depth += 1;

                // Each binding entry begins at depth 2.
                if depth == 2 {
                    entry_start = Some(absolute_index);
                }
            }

            ')' => {
                if depth == 2 {
                    if let Some(start) = entry_start {
                        let entry = &bindings[start..absolute_index + 1];

                        let tag = entry
                            .split_once("TagName=\"")
                            .and_then(|(_, value)| value.split_once('"'))
                            .map(|(tag, _)| tag);

                        if let Some(tag) = tag {
                            if let Some((_, name)) =
                                ACTIONS.iter().find(|(action, _)| *action == tag)
                            {
                                if let Some((_, primary)) = entry.split_once("PrimaryKey=(Key=") {
                                    let key_end = primary
                                        .find(|c: char| c == ',' || c == ')')
                                        .unwrap_or(primary.len());

                                    let key = primary[..key_end].trim();

                                    if !key.is_empty() {
                                        println!("[BINDING] {} = {}", name, key);
                                        result.insert((*name).to_string(), key.to_string());
                                    }
                                } else {
                                    println!("[DEFAULT] {} has no custom primary key", name);
                                }
                            }
                        }

                        entry_start = None;
                    }
                }

                depth -= 1;

                if depth == 0 {
                    break;
                }
            }

            _ => {}
        }
    }

    Ok(result)
}
