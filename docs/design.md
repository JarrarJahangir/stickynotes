# Sticky Notes for Windows: design (awaiting your approval)

## Why
You work on many things at once and some get forgotten. This app keeps each set of tasks visible on the Windows desktop, as paper-like sticky notes you can't lose.

**It succeeds if** you can capture a task in a few seconds and see what is left with one shortcut, without the notes getting in the way of work.

## What you get in version 1

**The stack**
- Opening the app shows a stack of notes. Clicking it peels off a new note.
- It shows how many tasks are left across all notes.
- Closing it leaves your notes on the desktop. The app stays in the system tray, where you can reopen the stack or quit.

**Each note**
- A title and a checklist: add, edit, tick off and delete tasks.
- Drag it by the glue strip to place it anywhere.
- Five colors: canary `#FFE66D`, pink `#FF9EBB`, mint `#A8E6B0`, sky `#9FD4FF`, lavender `#CDB8FF`. Text is dark ink `#2B2A33`.
- Clicking the note's paper enlarges it for reading and editing. Clicking it again, or Esc, returns it.
- Finished tasks move to the bottom.

**Staying on the desktop**
- Notes sit behind your other windows.
- `Ctrl+Alt+Space` brings all notes to the front. Press it again, or Esc, to send them back.
- `Ctrl+Alt+N` adds a task from any app. You pick the note it goes on.
- Both shortcuts can be changed if another program already uses them.

**Extras**
- Starts with Windows (can be switched off).
- An optional reminder per task, set as seconds, minutes or hours from now, shown as a Windows notification.
- Undo after deleting a task or note. Removed notes can be restored from the stack for 30 days.

**Look and feel**
- Real-paper details: glue strip, curled corner, soft shadow, a slight tilt.
- A note lifts while you drag it. Ticking a task draws a pen line through it.
- Handwritten-style text (Patrick Hand) on notes, the normal Windows font for buttons and menus.
- Motion is reduced if Windows animation effects are off.

## Not in version 1
Phone or Mac versions, accounts, cloud sync, sharing, images or rich text on notes.

**It would be a failure if** notes cover your work uninvited, lose a task, move on their own, or slow the PC down.

## Ways of building it

| Option | Good | Trade-off |
|---|---|---|
| **Tauri (chosen)** | Small and light, full control of the look | Some Rust code, and Windows-specific work for the desktop behavior |
| Electron | Simplest to write | Much heavier for an app that runs all day |
| Native Windows (WPF) | Most direct control over desktop behavior | Much more work to get this look |

Tauri is my recommendation. You chose how notes behave; say if you want a different option here.

## How it works
- **Interface:** HTML, CSS and TypeScript, one window per note plus the stack.
- **Saving:** every change is written at once to a file on your PC, with a backup copy. Nothing is sent online.
- **Screens:** if a monitor is unplugged, its notes move to one you still have.

## The risk, and what gets tested first
Tauri can keep a window behind others, but I found no confirmation that such a window stays visible through **Win+D** (show desktop) on current Windows 11. Attaching it fully to the wallpaper is no answer, because [that blocks clicking and typing](https://docs.rs/crate/tauri-plugin-desktop-underlay/0.2.1/source/FAQ.md). [Windows hides normal windows on Win+D](https://devblogs.microsoft.com/oldnewthing/20241021-00/?p=110393), so this needs Windows-specific code.

So the first thing built is a one-note test for your PC:

1. The note stays behind other windows, even when clicked.
2. It stays visible after Win+D.
3. You can still click and type in it.
4. It survives sleep and an Explorer restart.
5. The shortcut brings it forward and back.

If any of these can't be made to work, I'll show you the alternatives before going further.

## Getting it onto your PC
I work on a Linux machine, so the Windows installer has to be built elsewhere. A GitHub repository (yours is `stickynotes`, public by your choice) builds it automatically, and you download the installer from there. Windows may warn that the app is from an unknown publisher, because it won't be code-signed.

## Build order
1. Desktop behavior test
2. Notes, checklists and saving
3. The stack, colors and animation
4. Shortcuts, reminders, startup and undo
5. Installer
