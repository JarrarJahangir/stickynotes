//! Reminders that have come due, and clearing out old removed items.

use crate::model::State;

const KEEP_REMOVED_SECONDS: i64 = 30 * 86_400;

#[derive(Debug, PartialEq)]
pub struct Due {
    pub note_title: String,
    pub text: String,
}

/// Returns the reminders to show now and marks them as shown.
pub fn due_reminders(state: &mut State, now: i64) -> Vec<Due> {
    let mut due = Vec::new();
    for note in state.notes.iter_mut().filter(|n| n.deleted_at.is_none()) {
        for task in &mut note.tasks {
            let waiting = !task.done && !task.reminded && task.deleted_at.is_none();
            if waiting && task.remind_at.is_some_and(|at| at <= now) {
                task.reminded = true;
                due.push(Due { note_title: note.title.clone(), text: task.text.clone() });
            }
        }
    }
    due
}

/// Drops what was removed 30 days ago or more. True if anything was dropped.
pub fn purge(state: &mut State, now: i64) -> bool {
    let keep = |deleted: Option<i64>| deleted.is_none_or(|at| now - at < KEEP_REMOVED_SECONDS);
    let count = |s: &State| s.notes.len() + s.notes.iter().map(|n| n.tasks.len()).sum::<usize>();
    let before = count(state);
    state.notes.retain(|n| keep(n.deleted_at));
    for note in &mut state.notes {
        note.tasks.retain(|t| keep(t.deleted_at));
    }
    count(state) != before
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::State;
    use crate::ops::{apply, Op};

    fn state_with_reminder(at: i64) -> State {
        let mut s = State::default();
        let n = apply(&mut s, Op::CreateNote { x: 0, y: 0 }, 0).unwrap().unwrap();
        let t = apply(&mut s, Op::AddTask { note: n.clone(), text: "call".into() }, 0).unwrap().unwrap();
        apply(&mut s, Op::SetReminder { note: n, task: t, at: Some(at) }, 0).unwrap();
        s
    }

    #[test]
    fn missed_reminder_fires_exactly_once() {
        let mut s = state_with_reminder(1_000);
        assert_eq!(due_reminders(&mut s, 999).len(), 0);
        assert_eq!(due_reminders(&mut s, 90_000).len(), 1);
        assert_eq!(due_reminders(&mut s, 90_020).len(), 0);
    }

    #[test]
    fn done_task_does_not_remind() {
        let mut s = state_with_reminder(1_000);
        s.notes[0].tasks[0].done = true;
        assert!(due_reminders(&mut s, 2_000).is_empty());
    }

    #[test]
    fn removed_note_does_not_remind() {
        let mut s = state_with_reminder(1_000);
        s.notes[0].deleted_at = Some(1);
        assert!(due_reminders(&mut s, 2_000).is_empty());
    }

    #[test]
    fn removed_note_is_purged_after_30_days() {
        let mut s = state_with_reminder(1_000);
        s.notes[0].deleted_at = Some(0);
        assert!(!purge(&mut s, 30 * 86_400 - 1));
        assert_eq!(s.notes.len(), 1);
        assert!(purge(&mut s, 30 * 86_400));
        assert_eq!(s.notes.len(), 0);
    }

    #[test]
    fn removed_task_is_purged_after_30_days() {
        let mut s = state_with_reminder(1_000);
        s.notes[0].tasks[0].deleted_at = Some(0);
        assert!(purge(&mut s, 30 * 86_400));
        assert!(s.notes[0].tasks.is_empty());
    }
}
