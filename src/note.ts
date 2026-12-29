// Draws one sticky note. Safe to call again whenever the data changes:
// anything being typed is left alone.
import { COLORS, type Note, type Op, type Task } from './types'

const TASK_UNDO_MS = 6000
const NOTE_UNDO_MS = 5000

export function toUnixSeconds(value: string, nowMs: number): number | null {
  const ms = new Date(value).getTime()
  return ms > nowMs ? Math.floor(ms / 1000) : null
}

interface View {
  note: Note
  send: (op: Op) => void
  timer?: ReturnType<typeof setTimeout>
  undo?: () => void
  /** Set while a note removal is waiting out its undo time. */
  cancelRemoval?: () => void
}

const views = new WeakMap<HTMLElement, View>()

const SKELETON = `
<article class="paper">
  <header class="glue" data-tauri-drag-region>
    <button data-palette aria-label="Change color" title="Change color"></button>
    <span class="grip" data-tauri-drag-region></span>
    <button data-enlarge aria-label="Enlarge" title="Enlarge">⤢</button>
    <button data-remove-note aria-label="Remove note" title="Remove note">×</button>
  </header>
  <div class="swatches" hidden>${COLORS.map((c) => `<button data-color="${c}" aria-label="${c}" title="${c}"></button>`).join('')}</div>
  <input class="title" data-title aria-label="Title" placeholder="Title" maxlength="80" />
  <ul class="tasks"></ul>
  <input class="new-task" data-new-task aria-label="New task" placeholder="Add a task" maxlength="500" />
  <div class="toast" role="status" hidden><span></span><button data-undo>Undo</button></div>
  <p class="save-error" role="alert" hidden></p>
</article>`

const ROW = `
<button data-toggle role="checkbox" aria-label="Done"></button>
<div class="text"><span data-task-text contenteditable="plaintext-only" spellcheck="false"></span><small></small></div>
<button data-remind aria-label="Set a reminder" title="Set a reminder">⏰</button>
<button data-delete-task aria-label="Delete task" title="Delete task">×</button>
<div class="reminder" hidden>
  <input type="datetime-local" aria-label="Reminder time" />
  <button data-set-reminder>Set</button>
  <button data-clear-reminder>Clear</button>
  <small></small>
</div>`

const find = <T extends HTMLElement = HTMLElement>(root: ParentNode, selector: string) =>
  root.querySelector<T>(selector)!

export function renderNote(root: HTMLElement, note: Note, send: (op: Op) => void): void {
  let view = views.get(root)
  if (!view) {
    view = { note, send }
    views.set(root, view)
    root.innerHTML = SKELETON
    listen(root, view)
  }
  view.note = note
  view.send = send

  const paper = find(root, '.paper')
  paper.dataset.color = note.color
  paper.style.setProperty('--tilt', `${(((Number(note.id) * 37) % 5) - 2) * 0.4}deg`)

  const title = find<HTMLInputElement>(root, '[data-title]')
  if (document.activeElement !== title) title.value = note.title

  renderTasks(find(root, '.tasks'), note.tasks)
}

function renderTasks(list: HTMLElement, tasks: Task[]) {
  const shown = tasks.filter((t) => t.deletedAt === null).sort((a, b) => Number(a.done) - Number(b.done))
  const rows = new Map([...list.children].map((li) => [(li as HTMLElement).dataset.id!, li as HTMLElement]))

  shown.forEach((task, index) => {
    let row = rows.get(task.id)
    if (!row) {
      row = document.createElement('li')
      row.dataset.id = task.id
      row.innerHTML = ROW
    }
    rows.delete(task.id)
    row.classList.toggle('done', task.done)
    row.classList.toggle('has-reminder', task.remindAt !== null)
    find(row, '[data-toggle]').setAttribute('aria-checked', String(task.done))
    const text = find(row, '[data-task-text]')
    if (document.activeElement !== text && text.textContent !== task.text) text.textContent = task.text
    find(row, '.text small').textContent =
      task.remindAt === null
        ? ''
        : new Date(task.remindAt * 1000).toLocaleString([], { weekday: 'short', hour: '2-digit', minute: '2-digit', day: 'numeric', month: 'short' })
    // Moving a row that is already in place would drop its focus.
    if (list.children[index] !== row) list.insertBefore(row, list.children[index] ?? null)
  })
  rows.forEach((row) => row.remove())
}

function toast(root: HTMLElement, view: View, message: string, ms: number, undo: () => void, then?: () => void) {
  clearTimeout(view.timer)
  // Only one undo is offered at a time, so never leave a removal half done.
  view.cancelRemoval?.()
  view.cancelRemoval = undefined
  const box = find(root, '.toast')
  find(box, 'span').textContent = message
  box.hidden = false
  view.undo = undo
  view.timer = setTimeout(() => {
    box.hidden = true
    view.undo = undefined
    then?.()
  }, ms)
}

function listen(root: HTMLElement, view: View) {
  const taskOf = (element: Element) => {
    const id = element.closest<HTMLElement>('li')!.dataset.id!
    return view.note.tasks.find((t) => t.id === id)!
  }

  root.addEventListener('click', (event) => {
    const button = (event.target as Element).closest('button')
    if (!button) return
    const note = view.note.id
    const has = (name: string) => button.hasAttribute(name)

    if (has('data-toggle')) view.send({ type: 'toggleTask', note, task: taskOf(button).id })
    else if (has('data-delete-task')) {
      const task = taskOf(button).id
      view.send({ type: 'deleteTask', note, task })
      toast(root, view, 'Task deleted', TASK_UNDO_MS, () => view.send({ type: 'restoreTask', note, task }))
    } else if (has('data-remove-note')) {
      find(root, '.paper').classList.add('removing')
      const cancel = () => find(root, '.paper').classList.remove('removing')
      toast(root, view, 'Removing this note', NOTE_UNDO_MS, cancel, () => {
        view.cancelRemoval = undefined
        view.send({ type: 'deleteNote', note })
      })
      view.cancelRemoval = cancel
    } else if (has('data-undo')) {
      clearTimeout(view.timer)
      find(root, '.toast').hidden = true
      view.undo?.()
      view.undo = undefined
      view.cancelRemoval = undefined
    } else if (has('data-palette')) {
      const swatches = find(root, '.swatches')
      swatches.hidden = !swatches.hidden
    } else if (button.dataset.color) {
      view.send({ type: 'setColor', note, color: button.dataset.color as Note['color'] })
      find(root, '.swatches').hidden = true
    } else if (has('data-remind')) {
      const panel = find(button.closest('li')!, '.reminder')
      panel.hidden = !panel.hidden
      find(panel, 'small').textContent = ''
    } else if (has('data-set-reminder') || has('data-clear-reminder')) {
      const panel = button.closest<HTMLElement>('.reminder')!
      const at = has('data-clear-reminder') ? null : toUnixSeconds(find<HTMLInputElement>(panel, 'input').value, Date.now())
      if (at === null && has('data-set-reminder')) {
        find(panel, 'small').textContent = 'Pick a time in the future.'
        return
      }
      view.send({ type: 'setReminder', note, task: taskOf(button).id, at })
      panel.hidden = true
    }
  })

  root.addEventListener('keydown', (event) => {
    const target = event.target as HTMLElement
    if (event.isComposing) return
    if (target.matches('[data-new-task]') && event.key === 'Enter') {
      const box = target as HTMLInputElement
      const text = box.value.trim()
      if (!text) return
      view.send({ type: 'addTask', note: view.note.id, text })
      box.value = ''
    } else if (target.matches('[data-title], [data-task-text]') && event.key === 'Enter') {
      event.preventDefault()
      target.blur()
    }
  })

  root.addEventListener('change', (event) => {
    const target = event.target as HTMLInputElement
    if (target.matches('[data-title]')) view.send({ type: 'setTitle', note: view.note.id, title: target.value })
  })

  root.addEventListener('focusout', (event) => {
    const target = event.target as HTMLElement
    if (!target.matches('[data-task-text]')) return
    const task = taskOf(target)
    const text = (target.textContent ?? '').trim()
    if (!text) target.textContent = task.text
    else if (text !== task.text) view.send({ type: 'editTask', note: view.note.id, task: task.id, text })
  })
}
