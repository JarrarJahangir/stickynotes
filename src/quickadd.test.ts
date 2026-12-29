import { expect, it } from 'vitest'
import { note } from './fixtures'
import { pickNote, submitter } from './quickadd'

const notes = [note(), note({ id: '2' }), note({ id: '3', deletedAt: 1 })]

it('picks the note used last, if it is still there', () => {
  expect(pickNote(notes, '2')).toBe('2')
  expect(pickNote(notes, '3')).toBe('1')
  expect(pickNote(notes, null)).toBe('1')
  expect(pickNote([], '1')).toBeNull()
})

it('can try again after saving a quick task failed', async () => {
  const problems: string[] = []
  const saved: string[] = []
  let broken = true
  const submit = submitter(
    async (_note, text) => {
      if (broken) throw new Error('disk full')
      saved.push(text)
      return '1'
    },
    () => {},
    (problem) => problems.push(problem),
  )
  await submit(null, ' call ')
  broken = false
  await submit(null, ' call ')
  expect(problems).toEqual(['Error: disk full'])
  expect(saved).toEqual(['call'])
})
