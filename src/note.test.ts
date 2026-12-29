// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { note, task } from './fixtures'
import { renderNote, toUnixSeconds } from './note'
import type { Op } from './types'

let root: HTMLElement
let sent: Op[]
const send = (op: Op) => void sent.push(op)
const $ = <T extends HTMLElement = HTMLElement>(s: string) => root.querySelector<T>(s)!
const texts = () => [...root.querySelectorAll('[data-task-text]')].map((e) => e.textContent)
const enter = (el: HTMLElement) =>
  el.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))

beforeEach(() => {
  document.body.innerHTML = '<div id="root"></div>'
  root = document.querySelector('#root')!
  sent = []
})
afterEach(() => vi.useRealTimers())

describe('renderNote', () => {
  it('keeps the draft and cursor when new state arrives', () => {
    renderNote(root, note(), send)
    const box = $<HTMLInputElement>('[data-new-task]')
    box.focus()
    box.value = 'half typ'
    box.setSelectionRange(4, 4)
    renderNote(root, note({ title: 'Changed', tasks: [task('1', 'a')] }), send)
    expect(document.activeElement).toBe(box)
    expect(box.value).toBe('half typ')
    expect(box.selectionStart).toBe(4)
  })

  it('shows markup as plain text and puts done tasks last', () => {
    renderNote(root, note({ tasks: [task('1', '<b>x</b>', true), task('2', 'open')] }), send)
    expect(texts()).toEqual(['open', '<b>x</b>'])
  })

  it('adds a task on Enter and clears the box', () => {
    renderNote(root, note(), send)
    const box = $<HTMLInputElement>('[data-new-task]')
    box.value = 'call the bank'
    enter(box)
    expect(sent).toEqual([{ type: 'addTask', note: '1', text: 'call the bank' }])
    expect(box.value).toBe('')
  })

  it('ticks a task', () => {
    renderNote(root, note({ tasks: [task('7', 'a')] }), send)
    $('[data-toggle]').click()
    expect(sent).toEqual([{ type: 'toggleTask', note: '1', task: '7' }])
  })

  it('offers undo after deleting a task', () => {
    renderNote(root, note({ tasks: [task('7', 'a')] }), send)
    $('[data-delete-task]').click()
    $('[data-undo]').click()
    expect(sent).toEqual([
      { type: 'deleteTask', note: '1', task: '7' },
      { type: 'restoreTask', note: '1', task: '7' },
    ])
  })

  it('hides deleted tasks', () => {
    renderNote(root, note({ tasks: [{ ...task('1', 'gone'), deletedAt: 5 }] }), send)
    expect(texts()).toEqual([])
  })

  it('removes the note only after the undo time has passed', () => {
    vi.useFakeTimers()
    renderNote(root, note(), send)
    $('[data-remove-note]').click()
    $('[data-undo]').click()
    vi.advanceTimersByTime(10_000)
    expect(sent).toEqual([])
    $('[data-remove-note]').click()
    vi.advanceTimersByTime(5_000)
    expect(sent).toEqual([{ type: 'deleteNote', note: '1' }])
  })

  it('cancels a pending note removal, visibly, when a task is deleted meanwhile', () => {
    vi.useFakeTimers()
    renderNote(root, note({ tasks: [task('7', 'a')] }), send)
    $('[data-remove-note]').click()
    $('[data-delete-task]').click()
    vi.advanceTimersByTime(20_000)
    expect(sent).toEqual([{ type: 'deleteTask', note: '1', task: '7' }])
    expect($('.paper').classList.contains('removing')).toBe(false)
  })

  it('does not send an emptied task, and restores its text', () => {
    renderNote(root, note({ tasks: [task('7', 'keep me')] }), send)
    const text = $('[data-task-text]')
    text.textContent = '   '
    text.dispatchEvent(new FocusEvent('focusout', { bubbles: true }))
    expect(sent).toEqual([])
    expect(text.textContent).toBe('keep me')
  })
})

describe('toUnixSeconds', () => {
  const now = new Date('2030-06-01T12:00').getTime()
  it('converts a future local time', () => {
    expect(toUnixSeconds('2030-06-01T13:00', now)).toBe(now / 1000 + 3600)
  })
  it('rejects the past and nonsense', () => {
    expect(toUnixSeconds('2000-01-01T10:00', now)).toBeNull()
    expect(toUnixSeconds('', now)).toBeNull()
  })
})
