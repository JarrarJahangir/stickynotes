// No console window in the installed app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod desktop;
mod reminders;
mod shortcuts;
mod windows;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use notes_core::ops::Op;
use notes_core::startup::show_stack as show_stack_at_start;
use notes_core::store::LoadError;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, WebviewWindow, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

#[tauri::command]
fn get_state(app: AppHandle) -> app::Snapshot {
    app::snapshot(&app)
}

// The commands that can open or close windows are async: see `app::apply`.
#[tauri::command]
async fn apply_op(app: AppHandle, op: Op) -> Result<Option<String>, String> {
    let restored = match &op {
        Op::RestoreNote { note } => Some(note.clone()),
        _ => None,
    };
    let id = app::apply(&app, op)?;
    if let Some(note) = restored {
        windows::lift(&app, &note);
    }
    Ok(id)
}

#[tauri::command]
async fn peel_note(app: AppHandle) -> Result<String, String> {
    let (x, y) = windows::new_note_position(&app);
    let id = app::apply(&app, Op::CreateNote { x, y })?.ok_or("The note was not created.")?;
    windows::lift(&app, &id);
    Ok(id)
}

#[tauri::command]
async fn quick_add(app: AppHandle, note: Option<String>, text: String) -> Result<String, String> {
    // Shown, so that it is clear which note a brand new task went to.
    let existed = app::state(&app).notes.len();
    let id = app::quick_add(&app, note, &text)?;
    if app::state(&app).notes.len() > existed {
        windows::lift(&app, &id);
    }
    Ok(id)
}

#[tauri::command]
async fn set_enlarged(app: AppHandle, window: WebviewWindow, enlarged: bool) -> Result<(), String> {
    windows::set_enlarged(&app, &window, enlarged).map_err(|e| e.to_string())
}

#[tauri::command]
async fn pause_shortcuts(app: AppHandle, paused: bool) {
    if paused {
        shortcuts::pause(&app);
    } else {
        shortcuts::apply(&app);
        app::publish(&app);
    }
}

#[tauri::command]
fn set_peek(app: AppHandle, on: bool) {
    app::set_peek(&app, on);
}

#[tauri::command]
fn minimize_window(window: WebviewWindow) {
    let _ = window.minimize();
}

#[tauri::command]
fn close_window(window: WebviewWindow) {
    let _ = window.close();
}

fn show_stack(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _ = windows::open_stack(&app);
    });
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show stack", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Sticky Notes")
        .menu(&Menu::with_items(app, &[&show, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_stack(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_stack(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Stops the app with an explanation, leaving the data file as it is.
fn refuse_to_start(message: &str) -> ! {
    use ::windows::core::{w, HSTRING};
    use ::windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    unsafe {
        MessageBoxW(None, &HSTRING::from(message), w!("Sticky Notes"), MB_OK | MB_ICONERROR);
    }
    std::process::exit(1)
}

/// One pass reopens every note, however many were destroyed together.
static REOPENING: AtomicBool = AtomicBool::new(false);

fn reopen_notes_later(app: AppHandle) {
    if REOPENING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(2));
        while !desktop::shell_ready() {
            std::thread::sleep(Duration::from_secs(1));
        }
        // Cleared first: a note destroyed during the pass gets another one.
        REOPENING.store(false, Ordering::SeqCst);
        windows::sync(&app);
    });
}

fn window_event(window: &tauri::Window, event: &WindowEvent) {
    let app = window.app_handle();
    let label = window.label();
    let is_note = label.starts_with("note-");
    match event {
        // Alt+F4 must not remove a note from the desktop.
        WindowEvent::CloseRequested { api, .. } if is_note => api.prevent_close(),
        WindowEvent::Moved(at) if is_note => windows::moved(app, label, at.x, at.y),
        WindowEvent::Focused(false) if is_note || label == "quickadd" => {
            windows::lost_focus(app.clone(), label.into());
        }
        // Closed in the middle of recording a shortcut: switch them back on.
        WindowEvent::Destroyed if label == "stack" => {
            let app = app.clone();
            std::thread::spawn(move || shortcuts::apply(&app));
        }
        WindowEvent::Destroyed if is_note => {
            windows::forget(app, label);
            // Reopens a note that is still wanted, e.g. after Explorer restarted.
            reopen_notes_later(app.clone());
        }
        _ => {}
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_stack(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--autostart"])))
        .invoke_handler(tauri::generate_handler![
            get_state, apply_op, peel_note, quick_add, set_enlarged, set_peek, pause_shortcuts, minimize_window, close_window
        ])
        .setup(|app| {
            let handle = app.handle();
            let folder = app.path().app_data_dir()?;
            std::fs::create_dir_all(&folder)?;
            let file = folder.join("notes.json");
            match app::load(file.clone()) {
                Ok(shared) => app.manage(shared),
                Err(LoadError::NewerVersion) => refuse_to_start(
                    "Your notes were saved by a newer version of Sticky Notes. Install that version again.",
                ),
                Err(LoadError::Io(error)) => refuse_to_start(&format!(
                    "Your notes could not be read from {}: {error}",
                    file.display()
                )),
            };
            windows::init(handle);
            tray(handle)?;
            shortcuts::apply(handle);
            app::apply_autostart(handle);
            reminders::start(handle.clone());
            let shared = handle.state::<app::Shared>();
            let stack = show_stack_at_start(
                std::env::args().any(|a| a == "--autostart"),
                shared.recovered(),
                &shared.shortcut_errors.lock().unwrap(),
            );
            // Off the main thread: it must not wait for the window creation lock.
            let handle = handle.clone();
            std::thread::spawn(move || {
                windows::sync(&handle);
                if stack {
                    let _ = windows::open_stack(&handle);
                }
            });
            Ok(())
        })
        .on_window_event(window_event)
        .build(tauri::generate_context!())
        .expect("could not start Sticky Notes")
        .run(|_, event| {
            // Closing the last window must not end the app; only Quit does.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}
