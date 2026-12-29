// Draws the stack window: the pad to peel from, removed notes and settings.
import type { Note, Snapshot } from './types'

const SKELETON = `
<main class="panel">
  <header data-tauri-drag-region>
    <h1 data-tauri-drag-region>Sticky Notes</h1>
    <button data-close aria-label="Close">×</button>
  </header>
  <button class="pad" data-peel aria-label="Take a new note">
    <i></i><i></i>
    <span class="sheet"><b>New note</b><small data-count></small></span>
  </button>
  <p class="notice" role="alert" hidden></p>
  <section class="removed" hidden>
    <h2>Removed notes</h2>
    <ul></ul>
  </section>
  <details class="settings">
    <summary>Settings</summary>
    <label class="check"><input type="checkbox" data-autostart /> Start with Windows</label>
    <label>Bring notes forward <input data-peek-keys spellcheck="false" /></label>
    <label>Add a task <input data-add-keys spellcheck="false" /></label>
    <button data-save-keys>Save shortcuts</button>
  </details>
</main>`

const noteName = (note: Note) =>
  note.title || note.tasks.find((t) => t.deletedAt === null)?.text || 'Empty note'

export function renderStack(root: HTMLElement, snapshot: Snapshot): void {
  if (!root.querySelector('.panel')) root.innerHTML = SKELETON
  const find = <T extends HTMLElement = HTMLElement>(s: string) => root.querySelector<T>(s)!
  const { notes, settings } = snapshot.state

  const left = notes
    .filter((n) => n.deletedAt === null)
    .flatMap((n) => n.tasks)
    .filter((t) => !t.done && t.deletedAt === null).length
  find('[data-count]').textContent = `${left} left`

  const problems = [
    ...snapshot.shortcutErrors.map((keys) => `${keys} is used by another program. Choose another in Settings.`),
    ...(snapshot.recovered ? ['The notes file was damaged. It has been kept, and the latest backup was loaded if there was one.'] : []),
    ...(snapshot.saveError ? [`Your last change was not saved: ${snapshot.saveError}`] : []),
  ]
  const notice = find('.notice')
  notice.textContent = problems.join(' ')
  notice.hidden = problems.length === 0

  const removed = notes.filter((n) => n.deletedAt !== null).sort((a, b) => b.deletedAt! - a.deletedAt!)
  find('.removed').hidden = removed.length === 0
  find('.removed ul').replaceChildren(
    ...removed.map((note) => {
      const row = document.createElement('li')
      row.dataset.color = note.color
      const name = document.createElement('span')
      name.textContent = noteName(note)
      const restore = document.createElement('button')
      restore.dataset.restore = note.id
      restore.textContent = 'Restore'
      row.append(name, restore)
      return row
    }),
  )

  find<HTMLInputElement>('[data-autostart]').checked = settings.autostart
  for (const [selector, value] of [['[data-peek-keys]', settings.peekShortcut], ['[data-add-keys]', settings.addShortcut]]) {
    const box = find<HTMLInputElement>(selector)
    if (document.activeElement !== box) box.value = value
  }
}
