/// Whether to open the stack at start. Starting with Windows stays quiet unless
/// there is something to report, which only the stack shows.
pub fn show_stack(with_windows: bool, recovered: bool, failed_shortcuts: &[String]) -> bool {
    !with_windows || recovered || !failed_shortcuts.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_by_hand_shows_the_stack() {
        assert!(show_stack(false, false, &[]));
    }

    #[test]
    fn starting_with_windows_is_quiet_when_all_is_well() {
        assert!(!show_stack(true, false, &[]));
    }

    #[test]
    fn starting_with_windows_still_reports_problems() {
        assert!(show_stack(true, true, &[]));
        assert!(show_stack(true, false, &["Ctrl+Alt+Space".to_string()]));
    }
}
