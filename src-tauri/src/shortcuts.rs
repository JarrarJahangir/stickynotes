use std::sync::Mutex;

use notes_core::shortcuts::{register, Shortcut};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::{app, desktop, windows};

/// Keeps two registrations from interleaving.
static REGISTERING: Mutex<()> = Mutex::new(());

/// Switches the shortcuts off while new keys are being recorded.
pub fn pause(handle: &AppHandle) {
    let _guard = REGISTERING.lock().unwrap();
    let _ = handle.global_shortcut().unregister_all();
}

/// (Re)registers the shortcuts from the settings.
pub fn apply(handle: &AppHandle) {
    let _guard = REGISTERING.lock().unwrap();
    let shortcuts = handle.global_shortcut();
    let _ = shortcuts.unregister_all();
    let settings = app::state(handle).settings;
    let failed = register(&settings, |action, keys| {
        shortcuts
            .on_shortcut(keys, move |handle, _, event| {
                if event.state() != ShortcutState::Pressed {
                    return;
                }
                let handle = handle.clone();
                // Off the handler thread: opening a window there would deadlock.
                std::thread::spawn(move || match action {
                    Shortcut::Peek => app::set_peek(&handle, !desktop::peeking()),
                    Shortcut::Add => {
                        let _ = windows::open_quick_add(&handle);
                    }
                });
            })
            .map_err(|e| e.to_string())
    });
    *handle.state::<app::Shared>().shortcut_errors.lock().unwrap() = failed;
}
