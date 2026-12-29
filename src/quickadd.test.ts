import { expect, it } from 'vitest'
import { note } from './fixtures'
import { pickNote } from './quickadd'

const notes = [note(), note({ id: '2' }), note({ id: '3', deletedAt: 1 })]

it('picks the note used last, if it is still there', () => {
  expect(pickNote(notes, '2')).toBe('2')
  expect(pickNote(notes, '3')).toBe('1')
  expect(pickNote(notes, null)).toBe('1')
  expect(pickNote([], '1')).toBeNull()
})
