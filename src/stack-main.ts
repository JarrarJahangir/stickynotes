import '@fontsource/patrick-hand'
import { apply, closeWindow, getState, minimizeWindow, onState, pauseShortcuts, peelNote } from './api'
import './paper.css'
import { recordShortcuts, renderStack } from './stack'
import type { Settings, Snapshot } from './types'

const root = document.querySelector<HTMLElement>('#root')!
let settings: Settings

function draw(snapshot: Snapshot) {
  settings = snapshot.state.settings
  renderStack(root, snapshot)
}

const save = (change: Partial<Settings>) => void apply({ type: 'setSettings', settings: { ...settings, ...change } })

recordShortcuts(root, {
  current: () => settings,
  pause: pauseShortcuts,
  save: (next) => apply({ type: 'setSettings', settings: next }),
})

root.addEventListener('click', (event) => {
  const button = (event.target as Element).closest('button')
  if (!button) return
  if (button.hasAttribute('data-close')) void closeWindow()
  else if (button.hasAttribute('data-minimize')) void minimizeWindow()
  else if (button.dataset.restore) void apply({ type: 'restoreNote', note: button.dataset.restore })
  else if (button.hasAttribute('data-peel') && !button.classList.contains('peeling')) {
    button.classList.add('peeling')
    const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches
    setTimeout(() => void peelNote().finally(() => button.classList.remove('peeling')), still ? 0 : 320)
  }
})

root.addEventListener('change', (event) => {
  const target = event.target as HTMLInputElement
  if (target.matches('[data-autostart]')) save({ autostart: target.checked })
})

void onState(draw).then(() => getState()).then(draw)
