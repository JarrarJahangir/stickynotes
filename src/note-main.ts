import '@fontsource/patrick-hand'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { apply, getState, onState, setEnlarged, setPeek } from './api'
import { renderNote, tapTogglesSize } from './note'
import './paper.css'
import type { Op, Snapshot } from './types'

const current = getCurrentWindow()
const id = current.label.slice('note-'.length)
const root = document.querySelector<HTMLElement>('#root')!
let enlarged = false
let peeking = false
let first = true

const showError = (message: string) => {
  const box = root.querySelector<HTMLElement>('.save-error')
  if (!box) return
  box.textContent = message
  box.hidden = !message
}
const send = (op: Op) => void apply(op).catch((error) => showError(String(error)))

function draw(snapshot: Snapshot) {
  peeking = snapshot.peeking
  const note = snapshot.state.notes.find((n) => n.id === id)
  if (!note) return
  renderNote(root, note, send)
  showError(snapshot.saveError ? `Not saved: ${snapshot.saveError}` : '')
  // A note just peeled from the stack is ready to type in.
  if (first && document.hasFocus()) root.querySelector<HTMLInputElement>('[data-new-task]')!.focus()
  first = false
}

async function resize(on: boolean) {
  // Going back sends the note behind other windows; typing must not follow it.
  if (!on) (document.activeElement as HTMLElement | null)?.blur()
  enlarged = on
  document.body.classList.toggle('enlarged', on)
  await setEnlarged(on)
}

// A text selection that ends on the paper is not a tap on it.
let pressedOnPaper = false
root.addEventListener('pointerdown', (event) => {
  pressedOnPaper = tapTogglesSize(event.target as Element)
})

root.addEventListener('click', (event) => {
  const target = event.target as Element
  const tapped = pressedOnPaper && tapTogglesSize(target)
  if (target.closest('[data-enlarge]') || tapped) void resize(!enlarged)
})

root.addEventListener('pointerdown', (event) => {
  if ((event.target as Element).matches('.glue, .grip')) document.body.classList.add('dragging')
})
// Windows takes over the pointer during a drag, so also watch for it coming back.
for (const type of ['pointerup', 'pointermove', 'pointerleave']) {
  document.documentElement.addEventListener(type, (event) => {
    if (type === 'pointerup' || (event as PointerEvent).buttons === 0) document.body.classList.remove('dragging')
  })
}

document.addEventListener('keydown', (event) => {
  if (event.key !== 'Escape') return
  ;(document.activeElement as HTMLElement | null)?.blur()
  if (enlarged) void resize(false)
  else if (peeking) void setPeek(false)
})

// Sent when the note has gone back to its normal size on its own.
void current.listen('settle', () => {
  enlarged = false
  document.body.classList.remove('enlarged')
})
void onState(draw).then(() => getState()).then(draw)
