// @vitest-environment jsdom
import { beforeEach, expect, it } from 'vitest'
import { note, snapshot, task } from './fixtures'
import { renderStack } from './stack'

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
  expect(root.textContent).toContain('Ctrl+Alt+Space is used by another program')
  expect(root.textContent).toContain('backup')
})

it('does not overwrite a shortcut while you are typing it', () => {
  renderStack(root, snapshot([]))
  const box = root.querySelector<HTMLInputElement>('[data-peek-keys]')!
  box.focus()
  box.value = 'Ctrl+Sh'
  renderStack(root, snapshot([]))
  expect(box.value).toBe('Ctrl+Sh')
})
