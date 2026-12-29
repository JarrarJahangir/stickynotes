# Sticky Notes for Windows Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Windows app where paper-like checklist notes live on the desktop, behind other windows.

**Architecture:** A pure Rust crate (`core`) owns the data, rules and saving. A Tauri shell (`src-tauri`) owns windows, tray, shortcuts and Windows-specific desktop behavior. The TypeScript pages only draw state and send operations.

**Tech Stack:** Tauri 2.13, Rust (1.92 or newer), `windows` crate 0.62, TypeScript, Vite, Vitest with jsdom.

**Spec:** `docs/design.md`

## Global Constraints

- Windows only. No accounts, sync or network calls; the font is bundled (`@fontsource/patrick-hand`).
- Colors: canary `#FFE66D`, pink `#FF9EBB`, mint `#A8E6B0`, sky `#9FD4FF`, lavender `#CDB8FF`; ink `#2B2A33`.
- Note text uses Patrick Hand; buttons and menus use Segoe UI.
- Shortcuts: `Ctrl+Alt+Space` (bring notes forward / send back), `Ctrl+Alt+N` (add a task); both changeable.
- Removed notes are restorable for 30 days. Start with Windows is on by default and can be switched off.
- Animations are off under `prefers-reduced-motion: reduce`.
- On Windows, never create a window inside a synchronous command or event handler (it deadlocks). Use `async` commands or spawn a thread.
- Task and title text is set with `textContent`, never `innerHTML`.
- All times are Unix seconds (`i64`). Positions are physical pixels.

## Review Focus

1. Data file cut off by a power failure: the backup loads and the damaged file is kept (Task 3).
2. A state update arrives while you are typing: the draft and cursor stay (Task 6).
3. A note was on a monitor that is now unplugged: it appears on a remaining one (Task 4).
4. PC asleep or off at reminder time: the reminder fires once, afterwards (Task 4).
5. A shortcut is taken by another program: the app still starts and says which (Task 8).

## Files

```
core/src/{lib,model,ops,store,schedule,place}.rs    data and rules, no Tauri
src-tauri/src/{main,app,windows,desktop,shortcuts,reminders}.rs
src-tauri/{tauri.conf.json,capabilities/default.json}
src/{api.ts,note.ts,stack.ts,quickadd.ts,paper.css}
{note,stack,quickadd}.html   Cargo.toml (workspace)   package.json
.github/workflows/windows.yml
```

---

### Task 1: Desktop behavior test (gate)

**Files:** Create `Cargo.toml`, `package.json`, `src-tauri/*`, `note.html`, `.github/workflows/windows.yml`, `.gitignore`

**Interfaces:**
- Produces: `desktop::keep_on_desktop(window: &tauri::WebviewWindow) -> tauri::Result<()>` and `desktop::set_peek(app: &tauri::AppHandle, on: bool)`. Both affect only windows whose label starts with `note-`.

- [ ] **Step 1:** `git init`, scaffold a Tauri 2 vanilla TypeScript project, icons via `npm run tauri icon icon.svg` (a yellow note). NSIS target, per-user install.
- [ ] **Step 2:** One note window `note-test`: 280×300, no decorations, transparent, no shadow, not minimizable, skip taskbar, always on bottom. It holds a drag strip, a text box, a "Bring forward / send back" button, and a switch for methods A and B.
- [ ] **Step 3:** In `desktop.rs`, both methods for surviving Win+D:
  - **A (owner):** `SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, FindWindowW("Progman"))`.
  - **B (watch):** `SetWinEventHook(EVENT_SYSTEM_FOREGROUND, …, WINEVENT_OUTOFCONTEXT)` on the main thread. Foreground class `Progman` or `WorkerW`: make notes topmost, without activating. Any other app: not topmost, then bottom. Ignore events from our own process and while peeking.
  - If a note window is destroyed without being asked (Explorer restart under A), recreate it after 2 s.
- [ ] **Step 4:** Type-check the Windows code here.
  Run: `rustup target add x86_64-pc-windows-gnu && apt-get install -y mingw-w64 && npm run build && cargo check --target x86_64-pc-windows-gnu -p sticky-notes`
  Expected: `Finished`
- [ ] **Step 5:** Workflow on `windows-latest`: `npm ci`, `npm run tauri build`, upload `target/release/bundle/nsis/*-setup.exe`. Commit, push to the user's private repository, confirm the run is green.
- [ ] **Step 6 (user, on the PC):** for A and for B, check: stays behind other windows when clicked; visible after Win+D; can click and type after Win+D; survives sleep and an Explorer restart; button brings it forward and back.

**Gate:** keep the passing method, delete the other. If neither passes all five, stop and show the user the options.

### Task 2: Data model and operations

**Files:** Create `core/Cargo.toml` (package `notes-core`; `serde`, `serde_json`), `core/src/{lib,model,ops}.rs`. Tests in `ops.rs`.

**Interfaces:**
- Produces (serde camelCase; `Color` lowercase):
  - `State { version: u32, next_id: u64, notes_created: u64, notes: Vec<Note>, settings: Settings }`, `Default`, version 1
  - `Note { id: String, title: String, color: Color, x: i32, y: i32, tasks: Vec<Task>, deleted_at: Option<i64> }`
  - `Task { id: String, text: String, done: bool, remind_at: Option<i64>, reminded: bool, deleted_at: Option<i64> }`
  - `Settings { autostart: bool, peek_shortcut: String, add_shortcut: String }`
  - `Op` (tag `type`): `CreateNote{x,y}`, `SetTitle{note,title}`, `SetColor{note,color}`, `MoveNote{note,x,y}`, `DeleteNote{note}`, `RestoreNote{note}`, `AddTask{note,text}`, `EditTask{note,task,text}`, `ToggleTask{note,task}`, `DeleteTask{note,task}`, `RestoreTask{note,task}`, `SetReminder{note,task,at}`, `SetSettings{settings}`
  - `apply(state: &mut State, op: Op, now: i64) -> Result<Option<String>, OpError>`; `OpError::{NotFound, EmptyText}`; returns the new id for `CreateNote` and `AddTask`
  - `open_count(state: &State) -> usize`

- [ ] **Step 1: Failing tests**

```rust
fn note(s: &mut State) -> String { apply(s, Op::CreateNote { x: 0, y: 0 }, 100).unwrap().unwrap() }

#[test] fn colors_cycle_through_five() {
    let mut s = State::default();
    for _ in 0..6 { note(&mut s); }
    assert_eq!(s.notes[0].color, Color::Canary);
    assert_eq!(s.notes[4].color, Color::Lavender);
    assert_eq!(s.notes[5].color, Color::Canary);
}
#[test] fn blank_task_is_rejected() {
    let mut s = State::default(); let n = note(&mut s);
    assert_eq!(apply(&mut s, Op::AddTask { note: n, text: "   ".into() }, 100), Err(OpError::EmptyText));
}
#[test] fn deleted_task_is_not_counted_and_can_return() {
    let mut s = State::default(); let n = note(&mut s);
    let t = apply(&mut s, Op::AddTask { note: n.clone(), text: " call Ali ".into() }, 100).unwrap().unwrap();
    assert_eq!(s.notes[0].tasks[0].text, "call Ali");
    apply(&mut s, Op::DeleteTask { note: n.clone(), task: t.clone() }, 101).unwrap();
    assert_eq!(open_count(&s), 0);
    apply(&mut s, Op::RestoreTask { note: n, task: t }, 102).unwrap();
    assert_eq!(open_count(&s), 1);
}
```

- [ ] **Step 2:** Run `cargo test -p notes-core`. Expected: FAIL (does not compile).
- [ ] **Step 3:** Implement the types and `apply`. `SetReminder` resets `reminded`. Default settings are the Global Constraints values.
- [ ] **Step 4:** Run `cargo test -p notes-core`. Expected: PASS.
- [ ] **Step 5:** Commit `feat: add note model and operations`.

### Task 3: Saving and recovery

**Files:** Create `core/src/store.rs`

**Interfaces:**
- Produces: `save(path: &Path, state: &State) -> io::Result<()>`; `load(path: &Path, now: i64) -> Result<Loaded, LoadError>`; `Loaded { state: State, recovered: bool }`; `LoadError::{NewerVersion, Io(io::Error)}`

- [ ] **Step 1: Failing tests** (temp directory via the `tempfile` dev-dependency)

```rust
#[test] fn damaged_file_falls_back_to_backup_and_is_kept() {
    let d = tempfile::tempdir().unwrap(); let p = d.path().join("notes.json");
    let mut s = State::default(); s.next_id = 7;
    save(&p, &s).unwrap(); save(&p, &s).unwrap();
    std::fs::write(&p, "{\"vers").unwrap();
    let l = load(&p, 500).unwrap();
    assert!(l.recovered); assert_eq!(l.state.next_id, 7);
    assert!(d.path().join("notes.json.corrupt-500").exists());
}
#[test] fn missing_file_is_an_empty_start() {
    let d = tempfile::tempdir().unwrap();
    let l = load(&d.path().join("notes.json"), 0).unwrap();
    assert!(!l.recovered && l.state.notes.is_empty());
}
#[test] fn newer_version_is_refused_and_untouched() {
    let d = tempfile::tempdir().unwrap(); let p = d.path().join("notes.json");
    let mut s = State::default(); s.version = 2; save(&p, &s).unwrap();
    assert!(matches!(load(&p, 0), Err(LoadError::NewerVersion)));
    assert!(p.exists());
}
```

- [ ] **Step 2:** Run `cargo test -p notes-core store`. Expected: FAIL.
- [ ] **Step 3:** `save`: copy a parseable current file to `notes.json.bak`, write `notes.json.tmp`, `sync_all`, rename over.
- [ ] **Step 4:** Run the same command. Expected: PASS.
- [ ] **Step 5:** Commit `feat: save notes safely`.

### Task 4: Reminders, cleanup and screen placement

**Files:** Create `core/src/{schedule,place}.rs`

**Interfaces:**
- Produces: `due_reminders(state: &mut State, now: i64) -> Vec<Due>` with `Due { note_title: String, text: String }`; `purge(state: &mut State, now: i64)`; `Rect { x: i32, y: i32, w: u32, h: u32 }`; `place(note: Rect, screens: &[Rect]) -> (i32, i32)` (first screen is primary)

- [ ] **Step 1: Failing tests**

```rust
#[test] fn missed_reminder_fires_exactly_once() {
    let mut s = state_with_task_reminding_at(1_000);
    assert_eq!(due_reminders(&mut s, 90_000).len(), 1);
    assert_eq!(due_reminders(&mut s, 90_020).len(), 0);
}
#[test] fn done_task_does_not_remind() {
    let mut s = state_with_task_reminding_at(1_000);
    s.notes[0].tasks[0].done = true;
    assert!(due_reminders(&mut s, 2_000).is_empty());
}
#[test] fn removed_note_is_purged_after_30_days() {
    let mut s = state_with_note_deleted_at(0);
    purge(&mut s, 30 * 86_400 - 1); assert_eq!(s.notes.len(), 1);
    purge(&mut s, 30 * 86_400); assert_eq!(s.notes.len(), 0);
}
#[test] fn note_on_missing_screen_moves_to_primary() {
    let screens = [Rect { x: 0, y: 0, w: 1920, h: 1080 }];
    assert_eq!(place(Rect { x: 2500, y: 100, w: 280, h: 300 }, &screens), (40, 40));
    assert_eq!(place(Rect { x: 100, y: 100, w: 280, h: 300 }, &screens), (100, 100));
}
```

- [ ] **Step 2:** Run `cargo test -p notes-core`. Expected: FAIL.
- [ ] **Step 3:** Implement, with the two state helpers in the test module. A note counts as visible when at least 40×40 px of its top edge is on a screen.
- [ ] **Step 4:** Run `cargo test -p notes-core`. Expected: PASS.
- [ ] **Step 5:** Commit `feat: add reminders, cleanup and placement`.

### Task 5: App shell

**Files:** Create `src-tauri/src/{app,windows}.rs`, `src/api.ts`; modify `main.rs`, `capabilities/default.json`

**Interfaces:**
- Consumes: Tasks 1–4.
- Produces:
  - Commands: `get_state() -> Snapshot`, async `apply_op(op) -> Result<Option<String>, String>`, async `peel_note() -> Result<String, String>`, async `set_enlarged(note: String, enlarged: bool)`, `set_peek(on: bool)`
  - `Snapshot { state: State, peeking: bool, shortcutErrors: string[], recovered: boolean }`; event `state` carries a `Snapshot`
  - `api.ts`: typed `getState`, `apply`, `peelNote`, `setEnlarged`, `setPeek`, `onState`

- [ ] **Step 1:** Every operation: apply, save to `%APPDATA%`, emit `state`, then open or close `note-<id>` windows to match.
- [ ] **Step 2:** Startup: load, purge, open notes at `place(...)`. Tray menu: Show stack, Quit. `tauri-plugin-single-instance`: opening again shows the stack. With `--autostart`, no stack.
- [ ] **Step 3:** Save a moved note 400 ms after the last move, never while enlarged (440×520; normal 280×300). Alt+F4 on a note does nothing.
- [ ] **Step 4:** Run the Task 1 Step 4 command. Expected: `Finished`.
- [ ] **Step 5:** Commit `feat: connect notes to windows and storage`.

### Task 6: The note

**Files:** Create `src/{note.ts,paper.css,note.test.ts}`; modify `note.html`

**Interfaces:**
- Consumes: `api.ts`.
- Produces: `renderNote(root: HTMLElement, note: Note, send: (op: Op) => void): void`, safe to call repeatedly; `toUnixSeconds(value: string, nowMs: number): number | null`

- [ ] **Step 1: Failing tests**

```ts
it('keeps the draft and cursor when state arrives', () => {
  renderNote(root, note, send)
  const box = root.querySelector<HTMLInputElement>('[data-new-task]')!
  box.focus(); box.value = 'half typ'; box.setSelectionRange(4, 4)
  renderNote(root, { ...note, title: 'Changed' }, send)
  expect(document.activeElement).toBe(box)
  expect(box.value).toBe('half typ')
  expect(box.selectionStart).toBe(4)
})
it('shows markup as plain text and puts done tasks last', () => {
  renderNote(root, { ...note, tasks: [task('1', '<b>x</b>', true), task('2', 'open', false)] }, send)
  const rows = [...root.querySelectorAll('[data-task-text]')].map(e => e.textContent)
  expect(rows).toEqual(['open', '<b>x</b>'])
})
it('rejects a reminder time in the past', () => {
  expect(toUnixSeconds('2000-01-01T10:00', Date.now())).toBeNull()
})
```

- [ ] **Step 2:** Run `npx vitest run`. Expected: FAIL.
- [ ] **Step 3:** Update rows by task id. Add, edit, tick, delete with Undo, reminder picker, color menu, delete note. Glue strip has `data-tauri-drag-region`. Paper click enlarges; Esc returns.
- [ ] **Step 4:** Style: glue strip, curled corner, soft shadow, tilt of ±1° from the note id, lift while dragged, pen-line strike; long text wraps and the list scrolls.
- [ ] **Step 5:** Run `npx vitest run` (PASS), screenshot a note with mocked `api.ts` in Chromium and inspect it. Commit `feat: add the sticky note`.

### Task 7: The stack

**Files:** Create `stack.html`, `src/{stack.ts,stack.test.ts}`

**Interfaces:**
- Consumes: `api.ts`, `paper.css`.
- Produces: `renderStack(root: HTMLElement, snap: Snapshot): void`

- [ ] **Step 1: Failing test:** with two open tasks and one removed note, the root contains `2 left` and one `[data-restore]` button.
- [ ] **Step 2:** Run `npx vitest run stack`. Expected: FAIL.
- [ ] **Step 3:** Layered paper stack; click peels (animation, then `peelNote()`). Removed-notes list, settings (start with Windows, both shortcuts, shortcut errors), and a notice when `recovered`.
- [ ] **Step 4:** Run `npx vitest run` (PASS), screenshot and inspect.
- [ ] **Step 5:** Commit `feat: add the note stack`.

### Task 8: Shortcuts, quick add, startup, notifications

**Files:** Create `src-tauri/src/{shortcuts,reminders}.rs`, `quickadd.html`, `src/quickadd.ts`; modify `app.rs`

**Interfaces:**
- Consumes: Tasks 4–5.
- Produces: `shortcuts::register(settings, register_one: impl FnMut(&str) -> Result<(), String>) -> Vec<String>` (the shortcuts that failed)

- [ ] **Step 1: Failing test** (in `shortcuts.rs`, run by the Windows workflow via `cargo test -p sticky-notes`)

```rust
#[test] fn a_taken_shortcut_does_not_stop_the_other() {
    let failed = register(&Settings::default(), |k| if k == "Ctrl+Alt+Space" { Err("taken".into()) } else { Ok(()) });
    assert_eq!(failed, vec!["Ctrl+Alt+Space".to_string()]);
}
```

- [ ] **Step 2:** Add the test step to the workflow, push. Expected: FAIL.
- [ ] **Step 3:** Implement with `tauri-plugin-global-shortcut`. Peek toggles; Esc also ends it. Quick add: text box and note picker (creates a note if there is none); Enter saves, Esc or focus loss closes.
- [ ] **Step 4:** `tauri-plugin-autostart` follows the setting. A thread checks `due_reminders` every 20 s, saves, and notifies with `tauri-plugin-notification`.
- [ ] **Step 5:** Push; workflow green. Commit `feat: add shortcuts, startup and reminders`.

### Task 9: Release check

- [ ] **Step 1:** Run `cargo test -p notes-core && npx vitest run`. Expected: PASS. Workflow green with the installer attached.
- [ ] **Step 2:** Write `README.md`: install (including the unknown-publisher warning), shortcuts, where the data file is.
- [ ] **Step 3 (user, on the PC):** install; peel two notes; add, tick, delete and undo; set a reminder two minutes ahead; use both shortcuts; restart the PC and confirm notes return to their places.
