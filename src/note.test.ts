// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { note, task } from './fixtures'
import { remindAt, renderNote, tapTogglesSize } from './note'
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

describe('reminders', () => {
  const now = 1_000_000_000_000

  it('counts from now in seconds, minutes or hours', () => {
    expect(remindAt('30', 'sec', now)).toBe(now / 1000 + 30)
    expect(remindAt('5', 'min', now)).toBe(now / 1000 + 300)
    expect(remindAt('2', 'hr', now)).toBe(now / 1000 + 7200)
  })

  it('never fires early when set part way through a second', () => {
    expect(remindAt('10', 'sec', now + 400)).toBe(now / 1000 + 11)
  })

  it('rejects nothing, zero, negatives and fractions', () => {
    for (const bad of ['', '0', '-5', '1.5', 'x']) expect(remindAt(bad, 'min', now)).toBeNull()
  })

  const openPicker = (over: Partial<ReturnType<typeof task>> = {}) => {
    vi.useFakeTimers()
    vi.setSystemTime(now)
    renderNote(root, note({ tasks: [{ ...task('7', 'a'), ...over }] }), send)
    $('[data-remind]').click()
  }
  const reminderIn = (seconds: number) => ({ type: 'setReminder', note: '1', task: '7', at: now / 1000 + seconds })
  const amount = () => $<HTMLInputElement>('[data-amount]')

  it('sets a quick time with one tap', () => {
    openPicker()
    $('[data-quick="30 sec"]').click()
    expect(sent).toEqual([reminderIn(30)])
    expect($('.reminder').hidden).toBe(true)
  })

  it('sets a chosen number and unit, showing it on the button first', () => {
    openPicker()
    expect($('[data-set]').textContent).toBe('Remind me in 10 min')
    $('[data-unit="hr"]').click()
    $('[data-step="1"]').click()
    expect($('[data-unit="hr"]').getAttribute('aria-pressed')).toBe('true')
    expect($('[data-unit="min"]').getAttribute('aria-pressed')).toBe('false')
    expect($('[data-set]').textContent).toBe('Remind me in 11 hr')
    expect(sent).toEqual([])
    $('[data-set]').click()
    expect(sent).toEqual([reminderIn(11 * 3600)])
  })

  it('keeps the stepper between 1 and 999', () => {
    openPicker()
    amount().value = '1'
    $('[data-step="-1"]').click()
    expect(amount().value).toBe('1')
    amount().value = '999'
    $('[data-step="1"]').click()
    expect(amount().value).toBe('999')
  })

  it('sets the typed time on Enter, and asks for a number if there is none', () => {
    openPicker()
    amount().value = ''
    enter(amount())
    expect(sent).toEqual([])
    expect($('.reminder').textContent).toContain('Type a number first.')
    amount().value = '2'
    enter(amount())
    expect(sent).toEqual([reminderIn(120)])
  })

  it('offers to clear only a reminder that exists', () => {
    openPicker()
    expect($('[data-clear-reminder]').hidden).toBe(true)
    renderNote(root, note({ tasks: [{ ...task('7', 'a'), remindAt: now / 1000 + 60 }] }), send)
    expect($('[data-clear-reminder]').hidden).toBe(false)
  })

  it('opens the picker again from the countdown', () => {
    openPicker({ remindAt: now / 1000 + 60 })
    $('[data-remind]').click()
    $('button.when').click()
    expect($('.reminder').hidden).toBe(false)
  })

  it('counts down on the note, then says the time is up', () => {
    vi.useFakeTimers()
    vi.setSystemTime(now)
    renderNote(root, note({ tasks: [{ ...task('7', 'a'), remindAt: now / 1000 + 3725 }] }), send)
    const when = () => $('.when').textContent
    expect(when()).toBe('in 1 h 2 min')
    vi.advanceTimersByTime(3_600_000)
    expect(when()).toBe('in 2 min 5 s')
    vi.advanceTimersByTime(120_000)
    expect(when()).toBe('in 5 s')
    vi.advanceTimersByTime(5_000)
    expect(when()).toBe('time’s up')
  })
})

describe('tapping the note', () => {
  beforeEach(() => renderNote(root, note({ tasks: [task('7', 'a')] }), send))

  it('changes its size on any bare part of the paper', () => {
    for (const s of ['.paper', '.tasks', '.tasks li', '.text']) expect(tapTogglesSize($(s))).toBe(true)
  })

  it('does not change its size on anything with its own job', () => {
    const controls = ['.glue', '.grip', '[data-toggle]', '[data-task-text]', '[data-title]', '[data-new-task]', '.reminder', '.swatches', '.toast']
    for (const s of controls) expect(tapTogglesSize($(s)), s).toBe(false)
  })
})
