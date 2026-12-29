// Test data.
import type { Note, Snapshot, Task } from './types'

export const task = (id: string, text: string, done = false): Task => ({
  id, text, done, remindAt: null, reminded: false, deletedAt: null,
})

export const note = (over: Partial<Note> = {}): Note => ({
  id: '1', title: 'Work', color: 'canary', x: 0, y: 0, tasks: [], deletedAt: null, ...over,
})

export const snapshot = (notes: Note[]): Snapshot => ({
  state: { notes, settings: { autostart: true, peekShortcut: 'Ctrl+Alt+Space', addShortcut: 'Ctrl+Alt+N' } },
  peeking: false, shortcutErrors: [], recovered: false, saveError: null,
})
