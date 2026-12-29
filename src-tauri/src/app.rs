//! The one copy of the notes, and everything that changes it.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use notes_core::model::State;
use notes_core::ops::{self, Op};
use notes_core::store;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::{desktop, shortcuts, windows};

pub struct Shared {
    data: Mutex<State>,
    path: PathBuf,
    recovered: bool,
    save_error: Mutex<Option<String>>,
    pub shortcut_errors: Mutex<Vec<String>>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    state: State,
    peeking: bool,
    shortcut_errors: Vec<String>,
    recovered: bool,
    save_error: Option<String>,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Loads the notes from disk. An error here must stop the app, not overwrite the file.
pub fn load(path: PathBuf) -> Result<Shared, store::LoadError> {
    let mut loaded = store::load(&path, now())?;
    notes_core::schedule::purge(&mut loaded.state, now());
    Ok(Shared {
        data: Mutex::new(loaded.state),
        path,
        recovered: loaded.recovered,
        save_error: Mutex::new(None),
        shortcut_errors: Mutex::new(Vec::new()),
    })
}

impl Shared {
    /// The notes file was damaged when the app started.
    pub fn recovered(&self) -> bool {
        self.recovered
    }
}

pub fn state(app: &AppHandle) -> State {
    app.state::<Shared>().data.lock().unwrap().clone()
}

pub fn snapshot(app: &AppHandle) -> Snapshot {
    let shared = app.state::<Shared>();
    let shortcut_errors = shared.shortcut_errors.lock().unwrap().clone();
    let save_error = shared.save_error.lock().unwrap().clone();
    Snapshot {
        state: state(app),
        peeking: desktop::peeking(),
        shortcut_errors,
        recovered: shared.recovered,
        save_error,
    }
}

pub fn publish(app: &AppHandle) {
    let _ = app.emit("state", snapshot(app));
}

/// Runs `change` on the notes and writes them to disk if it reports a change.
pub fn change<T>(app: &AppHandle, change: impl FnOnce(&mut State) -> (T, bool)) -> T {
    let shared = app.state::<Shared>();
    let mut data = shared.data.lock().unwrap();
    let (result, changed) = change(&mut data);
    if changed {
        // Written while the lock is held, so that saves cannot overtake each other.
        let error = store::save(&shared.path, &data).err().map(|e| e.to_string());
        *shared.save_error.lock().unwrap() = error;
    }
    result
}

/// Creates or removes windows as needed, so never call this from a synchronous
/// command or an event handler.
pub fn apply(app: &AppHandle, op: Op) -> Result<Option<String>, String> {
    let new_settings = matches!(op, Op::SetSettings { .. });
    let id = change(app, |state| {
        let result = ops::apply(state, op, now());
        let ok = result.is_ok();
        (result, ok)
    })
    .map_err(|e| e.to_string())?;

    if new_settings {
        shortcuts::apply(app);
        apply_autostart(app);
    }
    publish(app);
    windows::sync(app);
    Ok(id)
}

/// Adds a task from the quick add window, making a note for it if need be.
pub fn quick_add(app: &AppHandle, note: Option<String>, text: &str) -> Result<String, String> {
    let at = windows::new_note_position(app);
    let id = change(app, |state| {
        let result = ops::quick_add(state, note.as_deref(), text, at, now());
        let ok = result.is_ok();
        (result, ok)
    })
    .map_err(|e| e.to_string())?;
    publish(app);
    windows::sync(app);
    Ok(id)
}

pub fn apply_autostart(app: &AppHandle) {
    // A development build must not register itself to start with Windows.
    if cfg!(debug_assertions) {
        return;
    }
    let launcher = app.autolaunch();
    let wanted = state(app).settings.autostart;
    if wanted {
        // Also refreshes the path after a reinstall.
        let _ = launcher.enable();
    } else if launcher.is_enabled().unwrap_or(false) {
        let _ = launcher.disable();
    }
}

pub fn set_peek(app: &AppHandle, on: bool) {
    desktop::set_peek(app, on);
    publish(app);
}
