import type { Note } from './types'

/** The note a quick task goes on: the one used last, else the first. */
export function pickNote(notes: Note[], remembered: string | null): string | null {
  const live = notes.filter((n) => n.deletedAt === null)
  return (live.find((n) => n.id === remembered) ?? live[0])?.id ?? null
}
