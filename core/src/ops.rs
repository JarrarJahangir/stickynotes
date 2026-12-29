//! Every change the pages can ask for.

use crate::model::{Color, Note, Settings, State, Task};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Op {
    CreateNote { x: i32, y: i32 },
    SetTitle { note: String, title: String },
    SetColor { note: String, color: Color },
    MoveNote { note: String, x: i32, y: i32 },
    DeleteNote { note: String },
    RestoreNote { note: String },
    AddTask { note: String, text: String },
    EditTask { note: String, task: String, text: String },
    ToggleTask { note: String, task: String },
    DeleteTask { note: String, task: String },
    RestoreTask { note: String, task: String },
    SetReminder { note: String, task: String, at: Option<i64> },
    SetSettings { settings: Settings },
}

#[derive(Debug, PartialEq, Eq)]
pub enum OpError {
    NotFound,
    EmptyText,
}

impl std::fmt::Display for OpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            OpError::NotFound => "That note or task no longer exists.",
            OpError::EmptyText => "A task needs some text.",
        })
    }
}

const COLORS: [Color; 5] = [Color::Canary, Color::Pink, Color::Mint, Color::Sky, Color::Lavender];

fn new_id(state: &mut State) -> String {
    state.next_id += 1;
    state.next_id.to_string()
}

fn note_mut<'a>(state: &'a mut State, id: &str) -> Result<&'a mut Note, OpError> {
    state.notes.iter_mut().find(|n| n.id == id).ok_or(OpError::NotFound)
}

fn task_mut<'a>(state: &'a mut State, note: &str, id: &str) -> Result<&'a mut Task, OpError> {
    note_mut(state, note)?.tasks.iter_mut().find(|t| t.id == id).ok_or(OpError::NotFound)
}

fn required(text: &str) -> Result<String, OpError> {
    match text.trim() {
        "" => Err(OpError::EmptyText),
        t => Ok(t.to_string()),
    }
}

/// Applies `op`, returning the id of a newly created note or task.
pub fn apply(state: &mut State, op: Op, now: i64) -> Result<Option<String>, OpError> {
    match op {
        Op::CreateNote { x, y } => {
            let color = COLORS[(state.notes_created % COLORS.len() as u64) as usize];
            state.notes_created += 1;
            let id = new_id(state);
            state.notes.push(Note {
                id: id.clone(),
                title: String::new(),
                color,
                x,
                y,
                tasks: Vec::new(),
                deleted_at: None,
            });
            return Ok(Some(id));
        }
        Op::SetTitle { note, title } => note_mut(state, &note)?.title = title.trim().to_string(),
        Op::SetColor { note, color } => note_mut(state, &note)?.color = color,
        Op::MoveNote { note, x, y } => {
            let n = note_mut(state, &note)?;
            (n.x, n.y) = (x, y);
        }
        Op::DeleteNote { note } => note_mut(state, &note)?.deleted_at = Some(now),
        Op::RestoreNote { note } => note_mut(state, &note)?.deleted_at = None,
        Op::AddTask { note, text } => {
            let text = required(&text)?;
            note_mut(state, &note)?;
            let id = new_id(state);
            note_mut(state, &note)?.tasks.push(Task {
                id: id.clone(),
                text,
                done: false,
                remind_at: None,
                reminded: false,
                deleted_at: None,
            });
            return Ok(Some(id));
        }
        Op::EditTask { note, task, text } => {
            let text = required(&text)?;
            task_mut(state, &note, &task)?.text = text;
        }
        Op::ToggleTask { note, task } => {
            let t = task_mut(state, &note, &task)?;
            t.done = !t.done;
        }
        Op::DeleteTask { note, task } => task_mut(state, &note, &task)?.deleted_at = Some(now),
        Op::RestoreTask { note, task } => task_mut(state, &note, &task)?.deleted_at = None,
        Op::SetReminder { note, task, at } => {
            let t = task_mut(state, &note, &task)?;
            t.remind_at = at;
            t.reminded = false;
        }
        Op::SetSettings { settings } => state.settings = settings,
    }
    Ok(None)
}

/// Tasks still to do, across all notes that are not removed.
pub fn open_count(state: &State) -> usize {
    state
        .notes
        .iter()
        .filter(|n| n.deleted_at.is_none())
        .flat_map(|n| &n.tasks)
        .filter(|t| !t.done && t.deleted_at.is_none())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Color, Settings, State};

    fn note(s: &mut State) -> String {
        apply(s, Op::CreateNote { x: 0, y: 0 }, 100).unwrap().unwrap()
    }

    fn task(s: &mut State, n: &str, text: &str) -> String {
        apply(s, Op::AddTask { note: n.into(), text: text.into() }, 100).unwrap().unwrap()
    }

    #[test]
    fn colors_cycle_through_five() {
        let mut s = State::default();
        for _ in 0..6 {
            note(&mut s);
        }
        assert_eq!(s.notes[0].color, Color::Canary);
        assert_eq!(s.notes[4].color, Color::Lavender);
        assert_eq!(s.notes[5].color, Color::Canary);
    }

    #[test]
    fn blank_task_is_rejected() {
        let mut s = State::default();
        let n = note(&mut s);
        let op = Op::AddTask { note: n, text: "   ".into() };
        assert_eq!(apply(&mut s, op, 100), Err(OpError::EmptyText));
    }

    #[test]
    fn editing_to_blank_keeps_the_old_text() {
        let mut s = State::default();
        let n = note(&mut s);
        let t = task(&mut s, &n, "buy milk");
        let op = Op::EditTask { note: n, task: t, text: " ".into() };
        assert_eq!(apply(&mut s, op, 100), Err(OpError::EmptyText));
        assert_eq!(s.notes[0].tasks[0].text, "buy milk");
    }

    #[test]
    fn deleted_task_is_not_counted_and_can_return() {
        let mut s = State::default();
        let n = note(&mut s);
        let t = task(&mut s, &n, " send invoice ");
        assert_eq!(s.notes[0].tasks[0].text, "send invoice");
        apply(&mut s, Op::DeleteTask { note: n.clone(), task: t.clone() }, 101).unwrap();
        assert_eq!(open_count(&s), 0);
        apply(&mut s, Op::RestoreTask { note: n, task: t }, 102).unwrap();
        assert_eq!(open_count(&s), 1);
    }

    #[test]
    fn removed_note_is_not_counted_and_can_return() {
        let mut s = State::default();
        let n = note(&mut s);
        task(&mut s, &n, "a");
        apply(&mut s, Op::DeleteNote { note: n.clone() }, 500).unwrap();
        assert_eq!(s.notes[0].deleted_at, Some(500));
        assert_eq!(open_count(&s), 0);
        apply(&mut s, Op::RestoreNote { note: n }, 501).unwrap();
        assert_eq!(open_count(&s), 1);
    }

    #[test]
    fn a_new_reminder_time_fires_again() {
        let mut s = State::default();
        let n = note(&mut s);
        let t = task(&mut s, &n, "a");
        s.notes[0].tasks[0].reminded = true;
        apply(&mut s, Op::SetReminder { note: n, task: t, at: Some(900) }, 100).unwrap();
        assert_eq!(s.notes[0].tasks[0].remind_at, Some(900));
        assert!(!s.notes[0].tasks[0].reminded);
    }

    #[test]
    fn unknown_note_is_an_error() {
        let mut s = State::default();
        let op = Op::DeleteNote { note: "99".into() };
        assert_eq!(apply(&mut s, op, 1), Err(OpError::NotFound));
    }

    #[test]
    fn default_settings_match_the_design() {
        let d = Settings::default();
        assert!(d.autostart);
        assert_eq!(d.peek_shortcut, "Ctrl+Alt+Space");
        assert_eq!(d.add_shortcut, "Ctrl+Alt+N");
    }

    #[test]
    fn operations_arrive_from_the_page_in_camel_case() {
        let op: Op = serde_json::from_str(r#"{"type":"addTask","note":"1","text":"x"}"#).unwrap();
        assert!(matches!(op, Op::AddTask { .. }));
        let op: Op = serde_json::from_str(
            r#"{"type":"setSettings","settings":{"autostart":false,"peekShortcut":"a","addShortcut":"b"}}"#,
        )
        .unwrap();
        assert!(matches!(op, Op::SetSettings { .. }));
    }
}
