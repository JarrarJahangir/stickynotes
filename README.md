# Sticky Notes for Windows

Paper-like checklist notes that live on your desktop, behind your other windows.

## Install
1. Open the repository's **Actions** tab, pick the newest green "Windows installer" run and download `sticky-notes-installer`.
2. Unzip it and run the setup file. It is not code-signed, so Windows may warn you: **More info**, then **Run anyway**.

Windows has its own "Sticky Notes" app. This one has the same name.

## Use
- **New note:** click the stack. The note comes forward; drag it by the top strip to where you want it. It drops to the desktop when you click elsewhere.
- **Tasks:** type and press Enter. Click a task's text to edit it, the box to tick it, ⏰ for a reminder (tap a quick time, or choose a number and sec, min or hr; the task counts down), × to delete (with Undo).
- **Read a note larger:** tap its bare paper or ⤢. Tap again, or press Esc, to return it.
- **Remove a note:** ×. You can restore it from the stack for 30 days.
- **`Ctrl+Alt+Space`:** bring all notes forward, and send them back.
- **`Ctrl+Alt+N`:** add a task from any app.
- **Tray icon:** open the stack, or quit.

"Start with Windows" and the shortcuts are under Settings in the stack window. To change a shortcut, click it and press the new keys (with Ctrl or Alt).

## Your data
Notes are saved in `%APPDATA%\com.stickynotes.desktop\notes.json`, with a backup copy `notes.json.bak`. Nothing is sent online.

## Development
`npm ci`, then `npm test` and `cargo test -p notes-core`. `npm run tauri dev` runs it on Windows.
