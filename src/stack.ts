// Draws the stack window: the pad to peel from, removed notes and settings.
import type { Note, Settings, Snapshot } from './types'

const SKELETON = `
<main class="panel">
  <header data-tauri-drag-region>
    <h1 data-tauri-drag-region>Sticky Notes</h1>
    <button data-minimize aria-label="Minimize" title="Minimize">–</button>
    <button data-close aria-label="Close" title="Close">×</button>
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
    <div class="shortcut"><span>Bring notes forward</span><button class="recorder" data-record="peekShortcut"></button></div>
    <div class="shortcut"><span>Add a task</span><button class="recorder" data-record="addShortcut"></button></div>
    <p class="hint" role="status"></p>
  </details>
</main>`

const HINT = 'Click a shortcut, then press the new keys.'

type Field = 'peekShortcut' | 'addShortcut'

function drawKeys(button: HTMLElement, keys: string) {
  if (!keys) button.textContent = 'Click to set'
  else {
    button.replaceChildren(
      ...keys.split('+').map((key) => Object.assign(document.createElement('kbd'), { textContent: key })),
    )
  }
}

const KEY_NAMES =
  /^(F([1-9]|1\d|2[0-4])|Space|Enter|Tab|Home|End|PageUp|PageDown|Insert|Delete|Arrow(Up|Down|Left|Right)|Minus|Equal|Comma|Period|Slash|Semicolon|Quote|BracketLeft|BracketRight|Backslash|Backquote|Numpad\d)$/

/** The shortcut for a key press, or null if it cannot be a global shortcut. */
export function shortcutFrom(event: Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'shiftKey'>): string | null {
  const key = /^(?:Key|Digit)(\w)$/.exec(event.code)?.[1] ?? (KEY_NAMES.test(event.code) ? event.code : null)
  // Without Ctrl or Alt the key would stop working everywhere else.
  if (!key || !(event.ctrlKey || event.altKey)) return null
  return [event.ctrlKey && 'Ctrl', event.altKey && 'Alt', event.shiftKey && 'Shift', key].filter(Boolean).join('+')
}

/** Lets a shortcut button capture the next key combination pressed on it. */
export function recordShortcuts(
  root: HTMLElement,
  io: {
    current: () => Settings
    /** Switches the global shortcuts off and on, so that pressing one records it. */
    pause: (paused: boolean) => Promise<unknown>
    save: (settings: Settings) => Promise<unknown>
  },
): void {
  let recording: HTMLElement | null = null
  const hint = (text: string) => (root.querySelector('.hint')!.textContent = text)

  async function finish(keys?: string) {
    const button = recording
    if (!button) return
    recording = null
    delete button.dataset.recording
    const field = button.dataset.record as Field
    drawKeys(button, keys ?? io.current()[field])
    hint(HINT)
    try {
      if (keys) await io.save({ ...io.current(), [field]: keys })
    } finally {
      await io.pause(false)
    }
  }

  root.addEventListener('click', (event) => {
    const button = (event.target as Element).closest<HTMLElement>('[data-record]')
    if (!button || button === recording) return
    void finish()
    recording = button
    button.dataset.recording = ''
    button.textContent = 'Press the new keys…'
    hint('Press Esc to cancel.')
    void io.pause(true)
  })

  root.addEventListener('keydown', (event) => {
    if (!recording || event.target !== recording) return
    event.preventDefault()
    if (event.code === 'Escape') return void finish()
    if (/^(Control|Alt|Shift|Meta)/.test(event.code)) return
    const keys = shortcutFrom(event)
    const other: Field = recording.dataset.record === 'peekShortcut' ? 'addShortcut' : 'peekShortcut'
    if (!keys) hint('Hold Ctrl or Alt together with a key.')
    else if (keys === io.current()[other]) hint('Those keys are already used for the other shortcut.')
    else void finish(keys)
  })

  // Space presses a button when released, which would start recording again.
  root.addEventListener('keyup', (event) => {
    if ((event.target as Element).closest('[data-record]')) event.preventDefault()
  })

  root.addEventListener('focusout', (event) => {
    if (event.target === recording) void finish()
  })
}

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
    ...snapshot.shortcutErrors.map((keys) =>
      keys
        ? `${keys} could not be set. Another program may be using it; choose other keys in Settings.`
        : 'A shortcut is not set. Choose its keys in Settings.',
    ),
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
  for (const button of root.querySelectorAll<HTMLElement>('[data-record]')) {
    if (button.dataset.recording === undefined) drawKeys(button, settings[button.dataset.record as Field])
  }
  const hint = find('.hint')
  if (!hint.textContent) hint.textContent = HINT
}
