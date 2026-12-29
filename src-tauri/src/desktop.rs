//! Keeps note windows on the desktop, including after Win+D.
//!
//! The desktop (Program Manager) owns each note window, so "show desktop" leaves
//! it visible. Tauri's always-on-bottom keeps it behind other windows; that flag
//! has to be cleared before a window can be raised.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, WebviewWindow};
use windows::core::w;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetForegroundWindow, GetWindow, SetWindowLongPtrW, GWLP_HWNDPARENT, GW_OWNER,
};

static PEEKING: AtomicBool = AtomicBool::new(false);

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
    PEEKING.store(on, Ordering::SeqCst);
    for (label, window) in app.webview_windows() {
        if !label.starts_with("note-") {
            continue;
        }
        if on {
            raise(&window);
            let _ = window.set_focus();
        } else {
            lower(&window);
        }
    }
}
