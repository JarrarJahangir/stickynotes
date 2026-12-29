// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from 'vitest'
import { note, snapshot, task } from './fixtures'
import { recordShortcuts, renderStack, shortcutFrom } from './stack'
import type { Settings } from './types'

let root: HTMLElement
beforeEach(() => {
  document.body.innerHTML = '<div id="root"></div>'
  root = document.querySelector('#root')!
})

it('counts open tasks and lists removed notes', () => {
  renderStack(root, snapshot([
    note({ tasks: [task('1', 'a'), task('2', 'b'), task('3', 'c', true)] }),
    note({ id: '2', title: 'Old', deletedAt: 10, tasks: [task('4', 'd')] }),
  ]))
  expect(root.textContent).toContain('2 left')
  expect(root.querySelectorAll('[data-restore]')).toHaveLength(1)
})

it('says which shortcut is taken and that notes were recovered', () => {
  renderStack(root, { ...snapshot([]), shortcutErrors: ['Ctrl+Alt+Space'], recovered: true })
  expect(root.textContent).toContain('Ctrl+Alt+Space could not be set')
  expect(root.textContent).toContain('backup')
})

const key = (code: string, mods: Partial<KeyboardEventInit> = {}) =>
  new KeyboardEvent('keydown', { code, key: code, bubbles: true, cancelable: true, ...mods })

describe('shortcutFrom', () => {
  const from = (code: string, mods: object = { ctrlKey: true, altKey: true }) =>
    shortcutFrom({ code, ctrlKey: false, altKey: false, shiftKey: false, ...mods })

  it('writes the keys the way the app expects them', () => {
    expect(from('Space')).toBe('Ctrl+Alt+Space')
    expect(from('KeyN')).toBe('Ctrl+Alt+N')
    expect(from('Digit3', { ctrlKey: true, shiftKey: true })).toBe('Ctrl+Shift+3')
    expect(from('F5', { altKey: true })).toBe('Alt+F5')
    expect(from('ArrowUp')).toBe('Ctrl+Alt+ArrowUp')
  })

  it('refuses keys that would be taken from every other program', () => {
    expect(from('KeyN', {})).toBeNull()
    expect(from('KeyN', { shiftKey: true })).toBeNull()
    expect(from('ControlLeft')).toBeNull()
  })
})

describe('recording a shortcut', () => {
  let calls: string[]
  let settings: Settings
  const button = () => root.querySelector<HTMLButtonElement>('[data-record="peekShortcut"]')!

  beforeEach(() => {
    calls = []
    settings = snapshot([]).state.settings
    renderStack(root, snapshot([]))
    recordShortcuts(root, {
      current: () => settings,
      pause: async (on) => void calls.push(on ? 'pause' : 'resume'),
      save: async (next) => {
        settings = next
        calls.push(`save ${next.peekShortcut}`)
      },
    })
  })
  const settle = () => new Promise((done) => setTimeout(done))

  it('shows each shortcut as keys', () => {
    expect([...button().querySelectorAll('kbd')].map((k) => k.textContent)).toEqual(['Ctrl', 'Alt', 'Space'])
  })

  it('saves the keys you press, with the old shortcuts switched off meanwhile', async () => {
    button().click()
    expect(button().textContent).toContain('Press the new keys')
    button().dispatchEvent(key('KeyM', { ctrlKey: true, shiftKey: true }))
    await settle()
    expect(calls).toEqual(['pause', 'save Ctrl+Shift+M', 'resume'])
    expect(button().textContent).toBe('CtrlShiftM')
  })

  it('cancels on Escape and keeps the old shortcut', async () => {
    button().click()
    button().dispatchEvent(key('Escape'))
    await settle()
    expect(calls).toEqual(['pause', 'resume'])
    expect(button().textContent).toBe('CtrlAltSpace')
  })

  it('cancels when you click somewhere else', async () => {
    button().click()
    button().dispatchEvent(new FocusEvent('focusout', { bubbles: true }))
    await settle()
    expect(calls).toEqual(['pause', 'resume'])
  })

  it('says why keys cannot be used and keeps listening', async () => {
    button().click()
    button().dispatchEvent(key('KeyM'))
    expect(root.textContent).toContain('Hold Ctrl or Alt')
    button().dispatchEvent(key('KeyN', { ctrlKey: true, altKey: true }))
    expect(root.textContent).toContain('already used')
    await settle()
    expect(calls).toEqual(['pause'])
  })

  it('is not interrupted by new data arriving', () => {
    button().click()
    renderStack(root, snapshot([]))
    expect(button().textContent).toContain('Press the new keys')
  })

  it('offers to set a shortcut that is empty', () => {
    const empty = snapshot([])
    empty.state.settings.peekShortcut = ''
    renderStack(root, empty)
    expect(button().textContent).toBe('Click to set')
  })
})

it('has a minimize button as well as a close button', () => {
  renderStack(root, snapshot([]))
  expect(root.querySelector('header [data-minimize]')?.getAttribute('aria-label')).toBe('Minimize')
  expect(root.querySelector('header [data-close]')).not.toBeNull()
})
