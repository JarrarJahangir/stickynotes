import '@fontsource/patrick-hand'
import { closeWindow, getState, quickAdd } from './api'
import './paper.css'
import { pickNote, submitter } from './quickadd'

const LAST = 'quick-add-note'
const box = document.querySelector<HTMLInputElement>('[data-quick-text]')!
const choices = document.querySelector<HTMLElement>('.choices')!
let selected: string | null = null
const problem = document.querySelector<HTMLElement>('.save-error')!

const submit = submitter(
  quickAdd,
  (note) => {
    localStorage.setItem(LAST, note)
    void closeWindow()
  },
  (message) => {
    problem.textContent = `Not added: ${message}`
    problem.hidden = false
  },
)

function choose(id: string | null) {
  selected = id
  for (const chip of choices.children) {
    chip.setAttribute('aria-pressed', String((chip as HTMLElement).dataset.note === id))
  }
}

void getState().then(({ state }) => {
  const notes = state.notes.filter((n) => n.deletedAt === null)
  choices.replaceChildren(
    ...notes.map((note) => {
      const chip = document.createElement('button')
      chip.dataset.note = note.id
      chip.dataset.color = note.color
      chip.textContent = note.title || note.tasks.find((t) => t.deletedAt === null)?.text || 'Note'
      chip.addEventListener('click', () => {
        choose(note.id)
        box.focus()
      })
      return chip
    }),
  )
  choose(pickNote(notes, localStorage.getItem(LAST)))
})

box.addEventListener('keydown', (event) => {
  if (event.key === 'Enter' && !event.isComposing) void submit(selected, box.value)
})

document.addEventListener('keydown', (event) => {
  if (event.key === 'Escape') void closeWindow()
})
window.addEventListener('focus', () => box.focus())
box.focus()
