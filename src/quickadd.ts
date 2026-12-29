import type { Note } from './types'

/** The note a quick task goes on: the one used last, else the first. */
export function pickNote(notes: Note[], remembered: string | null): string | null {
  const live = notes.filter((n) => n.deletedAt === null)
  return (live.find((n) => n.id === remembered) ?? live[0])?.id ?? null
}

/**
 * Saves one quick task at a time. A failure is reported and can be retried.
 */
export function submitter(
  save: (note: string | null, text: string) => Promise<string>,
  done: (note: string) => void,
  fail: (problem: string) => void,
) {
  let saving = false
  return async (note: string | null, value: string) => {
    const text = value.trim()
    if (!text || saving) return
    saving = true
    try {
      done(await save(note, text))
    } catch (error) {
      fail(String(error))
    } finally {
      saving = false
    }
  }
}
