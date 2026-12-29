use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Canary,
    Pink,
    Mint,
    Sky,
    Lavender,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub text: String,
    pub done: bool,
    pub remind_at: Option<i64>,
    pub reminded: bool,
    pub deleted_at: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub title: String,
    pub color: Color,
    pub x: i32,
    pub y: i32,
    pub tasks: Vec<Task>,
    pub deleted_at: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub autostart: bool,
    pub peek_shortcut: String,
    pub add_shortcut: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autostart: true,
            peek_shortcut: "Ctrl+Alt+Space".into(),
            add_shortcut: "Ctrl+Alt+N".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub version: u32,
    pub next_id: u64,
    pub notes_created: u64,
    pub notes: Vec<Note>,
    pub settings: Settings,
}

impl Default for State {
    fn default() -> Self {
        Self {
            version: VERSION,
            next_id: 0,
            notes_created: 0,
            notes: Vec::new(),
            settings: Settings::default(),
        }
    }
}
