#[macro_use]
pub mod logging;

pub mod commands;
pub mod config;
pub mod feat;
pub mod input;
pub mod wardogs;

use std::sync::Mutex;
use tauri::webview::PageLoadEvent;
use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_log::{Target, TargetKind};
use tauri_plugin_opener::OpenerExt;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct OverlaySnapshot {
    status: wardogs::status::OverlayStatus,
    keybinds: Vec<commands::bindings::KeybindInfo>,
    focused: bool,
}

struct InputHookThread(Mutex<Option<std::thread::JoinHandle<()>>>);

impl InputHookThread {
    fn stop(&self) {
        for (feature, result) in [
            ("Forward", feat::forward::deactivate()),
            ("Bob", feat::bob::deactivate()),
            ("Deposit", feat::deposit::deactivate()),
        ] {
            if let Err(error) = result {
                eprintln!(
                    "Failed to deactivate {} during shutdown: {}",
                    feature, error
                );
            }
        }

        match input::platform::windows::request_kb_mouse_hook_stop() {
            Ok(()) => {
                if let Some(thread) = self.0.lock().unwrap().take() {
                    if thread.join().is_err() {
                        eprintln!("Keyboard hook thread panicked during shutdown");
                    }
                }
            }
            Err(error) => eprintln!("Failed to stop keyboard hook: {}", error),
        }
    }
}

fn emit_keybinds(app: &tauri::AppHandle) -> Result<(), String> {
    emit_keybinds_and_return(app).map(|_| ())
}

fn emit_keybinds_and_return(
    app: &tauri::AppHandle,
) -> Result<Vec<commands::bindings::KeybindInfo>, String> {
    let keybinds = commands::bindings::get_keybinds_data();
    app.emit_to("overlay", "overlay-hotkeys", &keybinds)
        .map_err(|error| error.to_string())?;
    Ok(keybinds)
}

#[tauri::command]
fn get_keybinds() -> Vec<commands::bindings::KeybindInfo> {
    commands::bindings::get_keybinds_data()
}

#[tauri::command]
fn get_default_keybinds() -> Vec<commands::bindings::KeybindInfo> {
    commands::bindings::get_default_keybinds_data()
}

#[tauri::command]
fn set_heli_binding(app: tauri::AppHandle, name: String, key: String) -> Result<(), String> {
    commands::bindings::set_heli_binding(&name, &key)?;
    emit_keybinds(&app)
}

#[tauri::command]
fn set_ground_binding(app: tauri::AppHandle, name: String, key: String) -> Result<(), String> {
    commands::bindings::set_ground_binding(&name, &key)?;
    emit_keybinds(&app)
}

#[tauri::command]
fn set_forward_modifier(app: tauri::AppHandle, key: String) -> Result<(), String> {
    commands::bindings::set_forward_modifier(&key)?;
    emit_keybinds(&app)
}

#[tauri::command]
fn set_bob_modifier(app: tauri::AppHandle, key: String) -> Result<(), String> {
    commands::bindings::set_bob_modifier(&key)?;
    emit_keybinds(&app)
}

#[tauri::command]
fn set_deposit_binding(app: tauri::AppHandle, key: String) -> Result<(), String> {
    commands::bindings::set_deposit_binding(&key)?;
    emit_keybinds(&app)
}

#[tauri::command]
fn set_logi_binding(
    app: tauri::AppHandle,
    name: String,
    key: String,
) -> Result<Vec<commands::bindings::KeybindInfo>, String> {
    commands::bindings::set_logi_binding(&name, &key)?;
    emit_keybinds_and_return(&app)
}

#[tauri::command]
fn get_buy_twice() -> bool {
    crate::feat::logistics::is_buy_twice_enabled()
}

#[tauri::command]
fn toggle_buy_twice() -> Result<bool, String> {
    crate::feat::logistics::toggle_buy_twice()
}

#[tauri::command]
fn set_primary_use_binding(app: tauri::AppHandle, button: String) -> Result<(), String> {
    commands::bindings::set_primary_use_binding(&button)?;
    emit_keybinds(&app)
}

#[tauri::command]
fn reset_binding(
    app: tauri::AppHandle,
    name: String,
) -> Result<Vec<commands::bindings::KeybindInfo>, String> {
    commands::bindings::reset_binding(&name)?;
    emit_keybinds_and_return(&app)
}

#[tauri::command]
fn set_input_capture(active: bool) {
    input::platform::windows::set_capture_mode(active);
}

#[tauri::command]
fn show_main_window(app: tauri::AppHandle) -> Result<(), String> {
    let main_window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window is not configured".to_string())?;

    main_window.center().map_err(|error| error.to_string())?;

    main_window
        .set_focusable(true)
        .map_err(|error| error.to_string())?;

    main_window.show().map_err(|error| error.to_string())?;

    if !wardogs::wardogs::is_wardogs_running() {
        return Ok(());
    }

    // Minimize before changing focusability or showing.
    main_window.minimize().map_err(|error| error.to_string())?;

    // if let Err(error) = wardogs::wardogs::focus_wardogs() {
    //     eprintln!("Failed to focus Wardogs during startup: {}", error);
    // }

    // main_window
    //     .set_focusable(false)
    //     .map_err(|error| error.to_string())?;

    // main_window
    //     .set_focusable(true)
    //     .map_err(|error| error.to_string())?;

    Ok(())
}

#[tauri::command]
fn set_overlay_expanded(app: tauri::AppHandle, expanded: bool) -> Result<(), String> {
    let overlay = app
        .get_webview_window("overlay")
        .ok_or_else(|| "Overlay window is not configured".to_string())?;
    let height = if expanded { 196.0 } else { 176.0 };

    overlay
        .set_size(tauri::LogicalSize::new(360.0, height))
        .map_err(|error| error.to_string())?;

    position_overlay(&app, &overlay)
}

#[tauri::command]
fn get_overlay_snapshot() -> OverlaySnapshot {
    OverlaySnapshot {
        status: wardogs::status::get_status(),
        keybinds: commands::bindings::get_keybinds_data(),
        focused: wardogs::focus::is_game_focused(),
    }
}

fn position_overlay(app: &tauri::AppHandle, overlay: &tauri::WebviewWindow) -> Result<(), String> {
    let monitor = overlay
        .current_monitor()
        .map_err(|error| error.to_string())?
        .or(app.primary_monitor().map_err(|error| error.to_string())?);

    if let Some(monitor) = monitor {
        let monitor_position = monitor.position();
        let monitor_size = monitor.size();
        let window_size = overlay.outer_size().map_err(|error| error.to_string())?;
        let margin_x = (monitor_size.width as f64 * 0.005).round() as i32;
        let margin_y = (monitor_size.height as f64 * 0.09).round() as i32;
        let x =
            monitor_position.x + monitor_size.width as i32 - window_size.width as i32 - margin_x;
        let y = monitor_position.y + margin_y;

        overlay
            .set_position(tauri::PhysicalPosition::new(x, y))
            .map_err(|error| error.to_string())?;
    }

    Ok(())
}

fn external_navigation_plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::<R>::new("external-navigation")
        .on_navigation(|webview, url| {
            let is_internal_host = matches!(
                url.host_str(),
                Some("localhost") | Some("127.0.0.1") | Some("tauri.localhost") | Some("::1")
            );

            let is_internal = url.scheme() == "tauri" || is_internal_host;

            if is_internal {
                return true;
            }

            let is_external_link = matches!(url.scheme(), "http" | "https" | "mailto" | "tel");

            if is_external_link {
                log::info!("opening external link in system browser: {}", url);
                let _ = webview.opener().open_url(url.as_str(), None::<&str>);
                return false;
            }

            true
        })
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                    Target::new(TargetKind::Webview),
                ])
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(external_navigation_plugin())
        .invoke_handler(tauri::generate_handler![
            get_keybinds,
            get_default_keybinds,
            set_heli_binding,
            set_ground_binding,
            set_forward_modifier,
            set_bob_modifier,
            set_deposit_binding,
            set_logi_binding,
            set_primary_use_binding,
            set_input_capture,
            show_main_window,
            toggle_buy_twice,
            get_buy_twice,
            set_overlay_expanded,
            get_overlay_snapshot,
            reset_binding
        ])
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                log::info!("{} webview finished loading", webview.label());
            }
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }

            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let app = window.app_handle();

                if let Some(hook_thread) = app.try_state::<InputHookThread>() {
                    hook_thread.stop();
                } else {
                    eprintln!("Input hook thread state unavailable during shutdown");
                }

                app.exit(0);
            }
        })
        .setup(|app| {
            wardogs::status::init(app.handle().clone()).map_err(std::io::Error::other)?;
            if let Err(error) = config::ini_watcher::start(app.handle().clone()) {
                eprintln!("Wardogs config watcher unavailable: {}", error);
            }

            let overlay = app
                .get_webview_window("overlay")
                .ok_or_else(|| std::io::Error::other("Overlay window is not configured"))?;
            overlay.set_ignore_cursor_events(true)?;

            position_overlay(app.handle(), &overlay).map_err(std::io::Error::other)?;

            let hook_thread =
                input::platform::windows::spawn_kb_mouse_hook().map_err(std::io::Error::other)?;
            app.manage(InputHookThread(Mutex::new(Some(hook_thread))));

            if wardogs::wardogs::is_wardogs_running() {
                let main_window = app
                    .get_webview_window("main")
                    .ok_or_else(|| std::io::Error::other("Main window is not configured"))?;
                main_window
                    .set_focusable(false)
                    .map_err(std::io::Error::other)?;
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
