use std::time::Duration;

use notes_core::schedule::{due_reminders, purge};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::{app, windows};

/// Checks every 20 seconds. A reminder missed while the PC was off fires on the first check.
pub fn start(handle: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(20));
        let (due, changed) = app::change(&handle, |state| {
            let due = due_reminders(state, app::now());
            let changed = purge(state, app::now()) || !due.is_empty();
            ((due, changed), changed)
        });
        for reminder in due {
            let title = if reminder.note_title.is_empty() { "Reminder" } else { &reminder.note_title };
            let _ = handle.notification().builder().title(title).body(&reminder.text).show();
        }
        // Also a convenient moment to notice an unplugged screen.
        windows::keep_reachable(&handle);
        if changed {
            app::publish(&handle);
        }
    });
}
