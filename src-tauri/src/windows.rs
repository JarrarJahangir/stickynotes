//! Opening, placing and tracking the app's windows.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::Duration;

use notes_core::model::Note;
use notes_core::ops::Op;
use notes_core::place::{rescue, Rect};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::{app, desktop};

/// Held from "is this window open?" until it is, so that two threads cannot both
/// create it. Never take it on the main thread: creating a window needs that thread.
static CREATING: Mutex<()> = Mutex::new(());

const NOTE: (f64, f64) = (280.0, 300.0);
const LARGE: (f64, f64) = (440.0, 520.0);

pub struct Views {
    enlarged: Mutex<HashSet<String>>,
    /// Where each note window was last put or saved, to tell real moves apart.
    placed: Mutex<HashMap<String, (i32, i32)>>,
    moves: Sender<(String, i32, i32)>,
}

fn label(note: &str) -> String {
    format!("note-{note}")
}

fn screens(app: &AppHandle) -> Vec<Rect> {
    let primary = app.primary_monitor().ok().flatten();
    let others = app.available_monitors().unwrap_or_default();
    primary
        .into_iter()
        .chain(others)
        .map(|m| Rect {
            x: m.position().x,
            y: m.position().y,
            w: m.size().width,
            h: m.size().height,
        })
        .collect()
}

fn scale(app: &AppHandle) -> f64 {
    app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor())
}

/// Makes the note windows match the notes. Creates windows, see `app::apply`.
pub fn sync(app: &AppHandle) {
    let _guard = CREATING.lock().unwrap();
    let notes: Vec<Note> = app::state(app)
        .notes
        .into_iter()
        .filter(|n| n.deleted_at.is_none())
        .collect();
    let open = app.webview_windows();
    let size = (scale(app) * NOTE.0, scale(app) * NOTE.1);
    let rects: Vec<Rect> = notes
        .iter()
        .map(|n| Rect { x: n.x, y: n.y, w: size.0 as u32, h: size.1 as u32 })
        .collect();
    // Worked out for all notes together, so that rescued ones do not overlap.
    for (note, moved) in notes.iter().zip(rescue(&rects, &screens(app))) {
        if !open.contains_key(&label(&note.id)) {
            let _ = open_note(app, note, moved.unwrap_or((note.x, note.y)));
        }
    }
    for (name, window) in open {
        if name.starts_with("note-") && !notes.iter().any(|n| label(&n.id) == name) {
            let _ = window.destroy();
        }
    }
}

fn open_note(app: &AppHandle, note: &Note, (x, y): (i32, i32)) -> tauri::Result<()> {
    let name = label(&note.id);
    let window = WebviewWindowBuilder::new(app, &name, WebviewUrl::App("note.html".into()))
        .title("Sticky note")
        .inner_size(NOTE.0, NOTE.1)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_bottom(true)
        .focused(false)
        .visible(false)
        .build()?;
    app.state::<Views>().placed.lock().unwrap().insert(name, (x, y));
    window.set_position(PhysicalPosition::new(x, y))?;
    // Showing a window activates it; hand the keyboard straight back.
    let front = desktop::foreground();
    window.show()?;
    desktop::keep_on_desktop(&window)?;
    // Queued behind the show, which has not necessarily happened yet.
    app.run_on_main_thread(move || desktop::give_back(front))
}

/// Moves notes whose screen has gone. The saved position is kept, so that a note
/// returns to its screen at the next start if the screen is back.
pub fn keep_reachable(app: &AppHandle) {
    let views = app.state::<Views>();
    let mut notes: Vec<(String, WebviewWindow)> = app
        .webview_windows()
        .into_iter()
        .filter(|(name, _)| name.starts_with("note-"))
        .filter(|(name, _)| !views.enlarged.lock().unwrap().contains(name))
        .collect();
    notes.sort_by(|a, b| a.0.cmp(&b.0));
    let rects: Vec<Rect> = notes
        .iter()
        .map(|(_, window)| {
            let at = window.outer_position().unwrap_or_default();
            let size = window.outer_size().unwrap_or_default();
            Rect { x: at.x, y: at.y, w: size.width, h: size.height }
        })
        .collect();
    for ((name, window), moved) in notes.iter().zip(rescue(&rects, &screens(app))) {
        if let Some((x, y)) = moved {
            views.placed.lock().unwrap().insert(name.clone(), (x, y));
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
    }
}

/// Shows a note above everything until it loses focus.
pub fn lift(app: &AppHandle, note: &str) {
    if let Some(window) = app.get_webview_window(&label(note)) {
        desktop::raise(&window);
        let _ = window.set_focus();
    }
}

/// A screen position for a new note, next to the stack.
pub fn new_note_position(app: &AppHandle) -> (i32, i32) {
    let scale = scale(app);
    let step = app::state(app).notes.iter().filter(|n| n.deleted_at.is_none()).count() % 6;
    let step = (step as f64 * 28.0 * scale) as i32;
    let width = ((NOTE.0 + 16.0) * scale) as i32;
    // A minimized window reports a position far off screen.
    let stack = app.get_webview_window("stack").filter(|w| !w.is_minimized().unwrap_or(false));
    let anchor = stack.and_then(|w| {
        Some((w.outer_position().ok()?, w.outer_size().ok()?))
    });
    let (x, y) = match anchor {
        Some((at, _)) if at.x >= width => (at.x - width, at.y),
        Some((at, size)) => (at.x + size.width as i32 + 16, at.y),
        None => screens(app).first().map_or((80, 80), |s| (s.x + 80, s.y + 80)),
    };
    (x + step, y + step)
}

pub fn set_enlarged(app: &AppHandle, window: &WebviewWindow, on: bool) -> tauri::Result<()> {
    if !on {
        shrink(app, window);
        return Ok(());
    }
    // A drag may not be saved yet, and moves are not saved while enlarged.
    let at = window.outer_position()?;
    let views = app.state::<Views>();
    let previous = views.placed.lock().unwrap().insert(window.label().into(), (at.x, at.y));
    views.enlarged.lock().unwrap().insert(window.label().into());
    if previous != Some((at.x, at.y)) {
        if let Some(note) = window.label().strip_prefix("note-") {
            let _ = app::apply(app, Op::MoveNote { note: note.into(), x: at.x, y: at.y });
        }
    }
    window.set_size(LogicalSize::new(LARGE.0, LARGE.1))?;
    // Keep the larger note inside the screen it is on.
    if let Some(screen) = window.current_monitor()? {
        let at = window.outer_position()?;
        let fit = |v: i32, start: i32, length: u32, size: f64| {
            let end = start + length as i32 - (size * screen.scale_factor()) as i32;
            v.min(end).max(start)
        };
        window.set_position(PhysicalPosition::new(
            fit(at.x, screen.position().x, screen.size().width, LARGE.0),
            fit(at.y, screen.position().y, screen.size().height, LARGE.1),
        ))?;
    }
    desktop::raise(window);
    window.set_focus()
}

/// Back to normal size and behind other windows.
fn shrink(app: &AppHandle, window: &WebviewWindow) {
    let views = app.state::<Views>();
    let was_large = views.enlarged.lock().unwrap().remove(window.label());
    if was_large {
        let _ = window.set_size(LogicalSize::new(NOTE.0, NOTE.1));
        if let Some(&(x, y)) = views.placed.lock().unwrap().get(window.label()) {
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
        let _ = app.emit_to(window.label(), "settle", ());
    }
    if !desktop::peeking() {
        desktop::lower(window);
    }
}

pub fn lost_focus(app: AppHandle, window_label: String) {
    std::thread::spawn(move || {
        // WebView2 reports brief focus changes of its own, so look again shortly.
        std::thread::sleep(Duration::from_millis(150));
        let Some(window) = app.get_webview_window(&window_label) else { return };
        if desktop::has_focus(&window) {
            return;
        }
        if window_label == "quickadd" {
            let _ = window.close();
        } else {
            shrink(&app, &window);
        }
    });
}

pub fn moved(app: &AppHandle, window_label: &str, x: i32, y: i32) {
    let _ = app.state::<Views>().moves.send((window_label.into(), x, y));
}

pub fn forget(app: &AppHandle, window_label: &str) {
    let views = app.state::<Views>();
    views.enlarged.lock().unwrap().remove(window_label);
    views.placed.lock().unwrap().remove(window_label);
}

/// Saves a note's position once it has stopped moving.
fn save_moves(app: AppHandle, moves: Receiver<(String, i32, i32)>) {
    while let Ok((name, x, y)) = moves.recv() {
        let mut latest = HashMap::from([(name, (x, y))]);
        while let Ok((name, x, y)) = moves.recv_timeout(Duration::from_millis(400)) {
            latest.insert(name, (x, y));
        }
        for (name, (x, y)) in latest {
            let views = app.state::<Views>();
            // Windows reports -32000 for hidden windows.
            if x <= -32000 || views.enlarged.lock().unwrap().contains(&name) {
                continue;
            }
            let previous = views.placed.lock().unwrap().insert(name.clone(), (x, y));
            if previous != Some((x, y)) {
                if let Some(note) = name.strip_prefix("note-") {
                    let _ = app::apply(&app, Op::MoveNote { note: note.into(), x, y });
                }
            }
        }
    }
}

pub fn init(app: &AppHandle) {
    let (moves, received) = channel();
    app.manage(Views { enlarged: Default::default(), placed: Default::default(), moves });
    let app = app.clone();
    std::thread::spawn(move || save_moves(app, received));
}

pub fn open_stack(app: &AppHandle) -> tauri::Result<()> {
    let _guard = CREATING.lock().unwrap();
    if let Some(window) = app.get_webview_window("stack") {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(app, "stack", WebviewUrl::App("stack.html".into()))
        .title("Sticky Notes")
        .inner_size(320.0, 480.0)
        .resizable(false)
        .maximizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .center()
        .build()?;
    Ok(())
}

pub fn open_quick_add(app: &AppHandle) -> tauri::Result<()> {
    let _guard = CREATING.lock().unwrap();
    if let Some(window) = app.get_webview_window("quickadd") {
        return window.set_focus();
    }
    let window = WebviewWindowBuilder::new(app, "quickadd", WebviewUrl::App("quickadd.html".into()))
        .title("Add a task")
        .inner_size(360.0, 220.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .center()
        .build()?;
    window.set_focus()
}
