//! What a note window does when Windows moves focus to another window.

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Raise,
    Lower,
    Ignore,
}

/// `class` is the window class of the window that just came to the foreground.
pub fn on_foreground(class: &str, own_process: bool, peeking: bool) -> Action {
    if own_process || peeking {
        return Action::Ignore;
    }
    match class {
        "Progman" | "WorkerW" => Action::Raise,
        "" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" => Action::Ignore,
        _ => Action::Lower,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showing_the_desktop_raises_notes() {
        assert_eq!(on_foreground("Progman", false, false), Action::Raise);
        assert_eq!(on_foreground("WorkerW", false, false), Action::Raise);
    }

    #[test]
    fn switching_to_an_app_lowers_notes() {
        assert_eq!(on_foreground("Chrome_WidgetWin_1", false, false), Action::Lower);
    }

    #[test]
    fn clicking_a_note_does_not_hide_it() {
        assert_eq!(on_foreground("Tauri Window", true, false), Action::Ignore);
    }

    #[test]
    fn nothing_moves_while_notes_are_brought_forward() {
        assert_eq!(on_foreground("Chrome_WidgetWin_1", false, true), Action::Ignore);
    }

    #[test]
    fn using_the_taskbar_leaves_notes_where_they_are() {
        assert_eq!(on_foreground("Shell_TrayWnd", false, false), Action::Ignore);
        assert_eq!(on_foreground("Shell_SecondaryTrayWnd", false, false), Action::Ignore);
    }
}
