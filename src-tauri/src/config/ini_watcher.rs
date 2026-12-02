use notify::{RecursiveMode, Watcher};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use crate::config::{
    config::refresh_defaults_from_game_config, game_config_parser::game_config_path,
};

static WATCHER_STARTED: AtomicBool = AtomicBool::new(false);

pub fn start(app: tauri::AppHandle) -> Result<(), String> {
    if WATCHER_STARTED.swap(true, Ordering::SeqCst) {
        return Ok(());
    }

    let path = match game_config_path() {
        Ok(path) => path,
        Err(error) => {
            WATCHER_STARTED.store(false, Ordering::SeqCst);
            return Err(error);
        }
    };
    let Some(parent) = path.parent().map(PathBuf::from) else {
        WATCHER_STARTED.store(false, Ordering::SeqCst);
        return Err("Wardogs config file has no parent directory".to_string());
    };
    let (sender, receiver) = mpsc::channel();
    let watched_path = path.clone();
    let mut watcher =
        match notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
            Ok(event)
                if event
                    .paths
                    .iter()
                    .any(|event_path| event_path == &watched_path) =>
            {
                let _ = sender.send(());
            }
            Ok(_) => {}
            Err(error) => eprintln!("Wardogs config watcher error: {}", error),
        }) {
            Ok(watcher) => watcher,
            Err(error) => {
                WATCHER_STARTED.store(false, Ordering::SeqCst);
                return Err(format!(
                    "Failed to create Wardogs config watcher: {}",
                    error
                ));
            }
        };

    if let Err(error) = watcher.watch(&parent, RecursiveMode::NonRecursive) {
        WATCHER_STARTED.store(false, Ordering::SeqCst);
        return Err(format!(
            "Failed to watch Wardogs config directory: {}",
            error
        ));
    }

    let thread_result = thread::Builder::new()
        .name("wardogs-config-watcher".into())
        .spawn(move || {
            let _watcher = watcher;
            while receiver.recv().is_ok() {
                thread::sleep(Duration::from_millis(250));
                while receiver.try_recv().is_ok() {}

                if let Err(error) = refresh_defaults_from_game_config(&app) {
                    eprintln!("Failed to refresh bindings from Wardogs config: {}", error);
                }
            }
        });

    if let Err(error) = thread_result {
        WATCHER_STARTED.store(false, Ordering::SeqCst);
        return Err(format!("Failed to start Wardogs config watcher: {}", error));
    }

    println!("Watching Wardogs config file: {:?}", path);
    Ok(())
}
