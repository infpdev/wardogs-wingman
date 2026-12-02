use crate::input::core::{
    event::{KeyEvent, KeyState},
    key::ScanCode,
};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

pub type KeyCallback = fn(KeyEvent);

#[derive(Clone, Copy)]
pub struct RegisteredHandler {
    pub callback: KeyCallback,
    pub block: bool,
}

struct Registry {
    keys: HashMap<ScanCode, Vec<RegisteredHandler>>,
    combos: HashMap<Vec<ScanCode>, KeyCallback>,
    pressed: HashSet<ScanCode>,
}

/// Global registry for key and combo handlers.
static KEY_REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();

/// Returns a reference to the global key registry, initializing it if necessary.
fn registry() -> &'static Mutex<Registry> {
    KEY_REGISTRY.get_or_init(|| {
        Mutex::new(Registry {
            keys: HashMap::new(),
            combos: HashMap::new(),
            pressed: HashSet::new(),
        })
    })
}

// Keep combo ordering consistent, regardless of registration order.
fn normalize_combo(mut combo: Vec<ScanCode>) -> Vec<ScanCode> {
    combo.sort_by_key(|key| (key.code, key.extended));
    combo.dedup();
    combo
}

/// Register a callback for an individual scan code.
pub fn register_scancode_handler(scancode: ScanCode, callback: KeyCallback, block: bool) {
    let mut bindings = registry().lock().unwrap();

    bindings
        .keys
        .entry(scancode)
        .or_default()
        .push(RegisteredHandler { callback, block });
}

/// Unregister a callback for an individual scan code.
pub fn unregister_scancode_callback(callback: KeyCallback) {
    let mut bindings = registry().lock().unwrap();

    bindings.keys.retain(|_, handlers| {
        handlers.retain(|handler| !std::ptr::fn_addr_eq(handler.callback, callback));
        !handlers.is_empty()
    });
}

/// Unregister a callback for a key combination.
pub fn unregister_combo_callback(callback: KeyCallback) {
    let mut bindings = registry().lock().unwrap();

    bindings
        .combos
        .retain(|_, registered_callback| !std::ptr::fn_addr_eq(*registered_callback, callback));
}

/// Register a callback for a key combination.
pub fn register_combo_handler(combo: Vec<ScanCode>, callback: KeyCallback) {
    let combo = normalize_combo(combo);

    if combo.is_empty() {
        return;
    }

    let mut bindings = registry().lock().unwrap();
    bindings.combos.insert(combo, callback);
}

/// Clear the set of currently pressed keys. Useful to prevent stuck keys, when ALT+TABbing out of the game.
pub fn clear_pressed_keys() {
    registry().lock().unwrap().pressed.clear();
}

/// Dispatch keyboard events to registered callbacks.
pub fn dispatch_key_event(event: KeyEvent) -> bool {
    let (callbacks, should_block) = {
        let mut bindings = registry().lock().unwrap();

        match event.state {
            KeyState::Pressed => {
                // Ignore repeated key-down events.
                if !bindings.pressed.insert(event.scancode) {
                    return false;
                }

                let mut callbacks = Vec::new();

                // Combo handlers first.
                for (combo, callback) in &bindings.combos {
                    if combo.iter().all(|key| bindings.pressed.contains(key)) {
                        callbacks.push(*callback);
                    }
                }

                // Individual key handlers afterwards.
                if let Some(handlers) = bindings.keys.get(&event.scancode) {
                    callbacks.extend(handlers.iter().map(|handler| handler.callback));
                }

                let should_block = bindings
                    .keys
                    .get(&event.scancode)
                    .map(|handlers| handlers.iter().any(|handler| handler.block))
                    .unwrap_or(false);

                (callbacks, should_block)
            }

            KeyState::Released => {
                bindings.pressed.remove(&event.scancode);

                // Notify individual key handlers about key-up too.
                let handlers = bindings
                    .keys
                    .get(&event.scancode)
                    .cloned()
                    .unwrap_or_default();

                let should_block = handlers.iter().any(|handler| handler.block);

                let callbacks = handlers.iter().map(|handler| handler.callback).collect();

                (callbacks, should_block)
            }
        }
    };

    // Execute callbacks after releasing the mutex.
    for callback in callbacks {
        callback(event);
    }

    should_block
}
