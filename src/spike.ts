import { invoke } from '@tauri-apps/api/core'
import './spike.css'

const peek = document.querySelector<HTMLButtonElement>('#peek')!
let forward = false

function setForward(on: boolean) {
  forward = on
  peek.textContent = on ? 'Send back' : 'Bring forward'
  void invoke('set_peek', { on })
}

peek.addEventListener('click', () => setForward(!forward))
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && forward) setForward(false)
})
document.querySelector('#quit')!.addEventListener('click', () => void invoke('quit'))

const radios = document.querySelectorAll<HTMLInputElement>('input[name=method]')
void invoke<number>('get_method').then((method) => {
  radios[method].checked = true
})
radios.forEach((radio) =>
  radio.addEventListener('change', () => void invoke('set_method', { method: Number(radio.value) })),
)
