export type Color = 'canary' | 'pink' | 'mint' | 'sky' | 'lavender'
export const COLORS: Color[] = ['canary', 'pink', 'mint', 'sky', 'lavender']

export interface Task {
  id: string
  text: string
  done: boolean
  remindAt: number | null
  reminded: boolean
  deletedAt: number | null
}

export interface Note {
  id: string
  title: string
  color: Color
  x: number
  y: number
  tasks: Task[]
  deletedAt: number | null
}

export interface Settings {
  autostart: boolean
  peekShortcut: string
  addShortcut: string
}

export interface Snapshot {
  state: { notes: Note[]; settings: Settings }
  peeking: boolean
  shortcutErrors: string[]
  recovered: boolean
  saveError: string | null
}

export type Op =
  | { type: 'setTitle'; note: string; title: string }
  | { type: 'setColor'; note: string; color: Color }
  | { type: 'deleteNote'; note: string }
  | { type: 'restoreNote'; note: string }
  | { type: 'addTask'; note: string; text: string }
  | { type: 'editTask'; note: string; task: string; text: string }
  | { type: 'toggleTask'; note: string; task: string }
  | { type: 'deleteTask'; note: string; task: string }
  | { type: 'restoreTask'; note: string; task: string }
  | { type: 'setReminder'; note: string; task: string; at: number | null }
  | { type: 'setSettings'; settings: Settings }
