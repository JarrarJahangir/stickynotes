//! Keeps note windows on the desktop, including after Win+D.
//!
//! The desktop (Program Manager) owns each note window, so "show desktop" leaves
//! it visible. Tauri's always-on-bottom keeps it behind other windows; that flag
//! has to be cleared before a window can be raised.

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use tauri::{AppHandle, Manager, WebviewWindow};
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetForegroundWindow, GetWindow, GetWindowThreadProcessId, IsWindow,
    SetForegroundWindow, SetWindowLongPtrW, GWLP_HWNDPARENT, GW_OWNER,
};

static PEEKING: AtomicBool = AtomicBool::new(false);
/// The window that had the keyboard before the notes were brought forward.
static BEFORE_PEEK: AtomicIsize = AtomicIsize::new(0);

/// The window now in use.
pub fn foreground() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

fn ours(window: isize) -> bool {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(HWND(window as *mut _), Some(&mut process)) };
    process == std::process::id()
}

/// Returns the keyboard to `window` if one of this app's windows took it.
pub fn give_back(window: isize) {
    let handle = HWND(window as *mut _);
    if window != 0 && ours(foreground()) && unsafe { IsWindow(Some(handle)) }.as_bool() {
        let _ = unsafe { SetForegroundWindow(handle) };
    }
}

fn program_manager() -> Option<HWND> {
    unsafe { FindWindowW(w!("Progman"), None) }.ok()
}

/// False while Explorer is restarting.
pub fn shell_ready() -> bool {
    program_manager().is_some()
}

pub fn keep_on_desktop(window: &WebviewWindow) -> tauri::Result<()> {
    let owner = program_manager().map_or(0, |h| h.0 as isize);
    unsafe { SetWindowLongPtrW(window.hwnd()?, GWLP_HWNDPARENT, owner) };
    lower(window);
    Ok(())
}

pub fn raise(window: &WebviewWindow) {
    let _ = window.set_always_on_bottom(false);
    let _ = window.set_always_on_top(true);
}

pub fn lower(window: &WebviewWindow) {
    let _ = window.set_always_on_top(false);
    // Off then on, so that the window is moved even if the flag was already set.
    let _ = window.set_always_on_bottom(false);
    let _ = window.set_always_on_bottom(true);
}

/// Whether the window, or a popup it owns, is the one in use.
pub fn has_focus(window: &WebviewWindow) -> bool {
    let Ok(own) = window.hwnd() else { return false };
    let front = unsafe { GetForegroundWindow() };
    front == own || unsafe { GetWindow(front, GW_OWNER) }.is_ok_and(|owner| owner == own)
}

pub fn peeking() -> bool {
    PEEKING.load(Ordering::SeqCst)
}

/// Brings every note to the front, or sends them all back.
pub fn set_peek(app: &AppHandle, on: bool) {
    let was = PEEKING.swap(on, Ordering::SeqCst);
    if on && !was {
        let front = foreground();
        BEFORE_PEEK.store(if ours(front) { 0 } else { front }, Ordering::SeqCst);
    }
    let notes: Vec<WebviewWindow> = app
        .webview_windows()
        .into_iter()
        .filter(|(label, _)| label.starts_with("note-"))
        .map(|(_, window)| window)
        .collect();
    for window in &notes {
        if on {
            raise(window);
        } else {
            lower(window);
        }
    }
    if on {
        // One note takes the keyboard, so that Esc works.
        if let Some(window) = notes.first() {
            let _ = window.set_focus();
        }
    } else if was {
        give_back(BEFORE_PEEK.swap(0, Ordering::SeqCst));
    }
}
