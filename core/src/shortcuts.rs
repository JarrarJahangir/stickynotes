//! Registering the two global shortcuts.

use crate::model::Settings;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shortcut {
    /// Bring the notes forward, or send them back.
    Peek,
    /// Add a task.
    Add,
}

/// Tries both shortcuts and returns the key combinations that could not be taken.
pub fn register(
    settings: &Settings,
    mut register_one: impl FnMut(Shortcut, &str) -> Result<(), String>,
) -> Vec<String> {
    [(Shortcut::Peek, &settings.peek_shortcut), (Shortcut::Add, &settings.add_shortcut)]
        .into_iter()
        .filter(|(action, keys)| register_one(*action, keys).is_err())
        .map(|(_, keys)| keys.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Settings;

    #[test]
    fn a_taken_shortcut_does_not_stop_the_other() {
        let mut tried = Vec::new();
        let failed = register(&Settings::default(), |action, keys| {
            tried.push(action);
            if keys == "Ctrl+Alt+Space" {
                Err("taken".into())
            } else {
                Ok(())
            }
        });
        assert_eq!(failed, vec!["Ctrl+Alt+Space".to_string()]);
        assert_eq!(tried, vec![Shortcut::Peek, Shortcut::Add]);
    }
}
