use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::Serialize;
use std::{
    ffi::c_void,
    sync::{Mutex, OnceLock},
};
use tauri::{AppHandle, Emitter, Manager};

static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();
static STATUS: OnceLock<Mutex<OverlayStatus>> = OnceLock::new();

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStatus {
    pub forward: bool,
    pub forward_key: Option<String>,
    pub deposit: bool,
    pub bob: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusUpdate {
    pub feature: String,
    pub active: bool,
    pub key: Option<String>,
}

impl Default for OverlayStatus {
    fn default() -> Self {
        Self {
            forward: false,
            forward_key: None,
            deposit: false,
            bob: false,
        }
    }
}

pub fn init(app: AppHandle) -> Result<(), String> {
    STATUS.get_or_init(|| Mutex::new(OverlayStatus::default()));

    APP_HANDLE
        .set(app)
        .map_err(|_| "Overlay status already initialized".to_string())?;

    Ok(())
}

/// Returns the current overlay status, including the state of each feature and the forward key if active.
pub fn get_status() -> OverlayStatus {
    STATUS
        .get_or_init(|| Mutex::new(OverlayStatus::default()))
        .lock()
        .unwrap()
        .clone()
}

/// Updates the status of a specific overlay feature and emits an event to the frontend if the status changed.
pub fn set_status(feature: &str, active: bool, key: Option<String>) -> Result<(), String> {
    let mut status = STATUS
        .get_or_init(|| Mutex::new(OverlayStatus::default()))
        .lock()
        .unwrap();

    let changed = match feature {
        "forward" => {
            let forward_key = if active { key.clone() } else { None };
            if status.forward == active && status.forward_key == forward_key {
                false
            } else {
                status.forward = active;
                status.forward_key = forward_key;
                true
            }
        }
        "deposit" => {
            if status.deposit == active {
                false
            } else {
                status.deposit = active;
                true
            }
        }
        "bob" => {
            if status.bob == active {
                false
            } else {
                status.bob = active;
                true
            }
        }
        _ => return Err(format!("Unknown overlay feature: {}", feature)),
    };

    if !changed {
        return Ok(());
    }

    let update = StatusUpdate {
        feature: feature.to_string(),
        active,
        key: if feature == "forward" && active {
            key
        } else {
            None
        },
    };

    drop(status);

    let Some(app_handle) = APP_HANDLE.get() else {
        return Ok(());
    };

    app_handle
        .emit_to("overlay", "overlay-status", update)
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// Updates the game focus state and emits an event to the frontend if the focus changed.
pub fn set_game_focus(focused: bool) -> Result<(), String> {
    let Some(app_handle) = APP_HANDLE.get() else {
        return Ok(());
    };

    app_handle
        .emit_to("overlay", "game-focus-changed", focused)
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// Returns true if Wingman is currently focused.
pub fn is_own_window(hwnd: *mut c_void) -> bool {
    let Some(app_handle) = APP_HANDLE.get() else {
        return false;
    };

    let Some(window) = app_handle.get_webview_window("main") else {
        return false;
    };

    let Ok(handle) = window.window_handle() else {
        return false;
    };

    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => handle.hwnd.get() == hwnd as isize,
        _ => false,
    }
}
