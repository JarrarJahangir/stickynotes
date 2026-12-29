import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type { Op, Snapshot } from './types'

export const getState = () => invoke<Snapshot>('get_state')
export const apply = (op: Op) => invoke<string | null>('apply_op', { op })
export const peelNote = () => invoke<string>('peel_note')
export const quickAdd = (note: string | null, text: string) => invoke<string>('quick_add', { note, text })
export const setEnlarged = (enlarged: boolean) => invoke<void>('set_enlarged', { enlarged })
export const setPeek = (on: boolean) => invoke<void>('set_peek', { on })
export const pauseShortcuts = (paused: boolean) => invoke<void>('pause_shortcuts', { paused })
export const minimizeWindow = () => invoke<void>('minimize_window')
export const closeWindow = () => invoke<void>('close_window')
export const onState = (handler: (snapshot: Snapshot) => void) =>
  listen<Snapshot>('state', (event) => handler(event.payload))
