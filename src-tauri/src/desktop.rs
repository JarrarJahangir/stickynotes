//! Keeps note windows on the desktop, including after Win+D.
//!
//! Test build: both candidate methods are here so they can be compared on a PC.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::OnceLock;

use notes_core::foreground::{on_foreground, Action};
use tauri::{AppHandle, Manager, WebviewWindow};
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClassNameW, GetWindowThreadProcessId, SetWindowLongPtrW,
    EVENT_SYSTEM_FOREGROUND, GWLP_HWNDPARENT, WINEVENT_OUTOFCONTEXT,
};

/// Method A: the desktop owns the note window.
pub const OWNER: u8 = 0;
/// Method B: watch for the desktop coming forward and raise the notes.
pub const WATCH: u8 = 1;

static METHOD: AtomicU8 = AtomicU8::new(OWNER);
static PEEKING: AtomicBool = AtomicBool::new(false);
static APP: OnceLock<AppHandle> = OnceLock::new();

fn notes(app: &AppHandle) -> impl Iterator<Item = WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .filter(|(label, _)| label.starts_with("note-"))
        .map(|(_, window)| window)
}

fn raise(window: &WebviewWindow) {
    let _ = window.set_always_on_bottom(false);
    let _ = window.set_always_on_top(true);
}

fn lower(window: &WebviewWindow) {
    let _ = window.set_always_on_top(false);
    // Off then on, so that the window is moved even if the flag was already set.
    let _ = window.set_always_on_bottom(false);
    let _ = window.set_always_on_bottom(true);
}

fn program_manager() -> Option<HWND> {
    unsafe { FindWindowW(w!("Progman"), None) }.ok()
}

/// False while Explorer is restarting.
pub fn shell_ready() -> bool {
    program_manager().is_some()
}

pub fn keep_on_desktop(window: &WebviewWindow) -> tauri::Result<()> {
    let owner = match METHOD.load(Ordering::SeqCst) {
        OWNER => program_manager().map_or(0, |h| h.0 as isize),
        _ => 0,
    };
    unsafe { SetWindowLongPtrW(window.hwnd()?, GWLP_HWNDPARENT, owner) };
    lower(window);
    Ok(())
}

pub fn set_peek(app: &AppHandle, on: bool) {
    PEEKING.store(on, Ordering::SeqCst);
    for window in notes(app) {
        if on {
            raise(&window);
            let _ = window.set_focus();
        } else {
            lower(&window);
        }
    }
}

pub fn method() -> u8 {
    METHOD.load(Ordering::SeqCst)
}

pub fn set_method(app: &AppHandle, method: u8) {
    METHOD.store(method, Ordering::SeqCst);
    for window in notes(app) {
        let _ = keep_on_desktop(&window);
    }
}

/// Must run on the main thread: the callback needs its message loop.
pub fn watch_foreground(app: &AppHandle) {
    if APP.set(app.clone()).is_ok() {
        unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground_changed),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
        }
    }
}

unsafe extern "system" fn foreground_changed(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    if METHOD.load(Ordering::SeqCst) != WATCH {
        return;
    }
    let Some(app) = APP.get() else { return };

    let mut buffer = [0u16; 64];
    let length = unsafe { GetClassNameW(hwnd, &mut buffer) }.max(0) as usize;
    let class = String::from_utf16_lossy(&buffer[..length]);
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut process)) };

    let own = process == std::process::id();
    match on_foreground(&class, own, PEEKING.load(Ordering::SeqCst)) {
        Action::Raise => notes(app).for_each(|w| raise(&w)),
        Action::Lower => notes(app).for_each(|w| lower(&w)),
        Action::Ignore => {}
    }
}
