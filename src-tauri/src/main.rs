// No console window in the installed app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desktop;

use std::time::Duration;
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const TEST_NOTE: &str = "note-test";

fn open_test_note(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, TEST_NOTE, WebviewUrl::App("note.html".into()))
        .title("Sticky note")
        .inner_size(280.0, 300.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_bottom(true)
        .build()?;
    desktop::keep_on_desktop(&window)
}

#[tauri::command]
fn set_peek(app: AppHandle, on: bool) {
    desktop::set_peek(&app, on);
}

#[tauri::command]
fn get_method() -> u8 {
    desktop::method()
}

#[tauri::command]
fn set_method(app: AppHandle, method: u8) {
    desktop::set_method(&app, method);
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![set_peek, get_method, set_method, quit])
        .setup(|app| {
            desktop::watch_foreground(app.handle());
            open_test_note(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => api.prevent_close(),
            // Destroyed without being asked, e.g. Explorer restarted under method A.
            WindowEvent::Destroyed if window.label() == TEST_NOTE => {
                let app = window.app_handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(2));
                    while !desktop::shell_ready() {
                        std::thread::sleep(Duration::from_secs(1));
                    }
                    let _ = open_test_note(&app);
                });
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("could not start Sticky Notes")
        .run(|_, event| {
            // Losing the last window must not end the app; only Quit does.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}
