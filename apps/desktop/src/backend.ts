import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { LapRow, LiveSnapshot, MockAction } from './types'

function isTauri(): boolean { return '__TAURI_INTERNALS__' in window }

export async function loadLiveSnapshot(): Promise<LiveSnapshot | null> {
  if (!isTauri()) return null
  return invoke<LiveSnapshot>('get_live_snapshot')
}

export async function loadLaps(): Promise<LapRow[] | null> {
  if (!isTauri()) return null
  return invoke<LapRow[]>('get_laps')
}

export async function sendMockAction(action: MockAction, speed?: 1 | 5 | 20): Promise<LiveSnapshot | null> {
  if (!isTauri()) return null
  return invoke<LiveSnapshot>('mock_control', { action, speed })
}

export async function subscribeLiveSnapshots(callback: (snapshot: LiveSnapshot) => void): Promise<UnlistenFn | null> {
  if (!isTauri()) return null
  return listen<LiveSnapshot>('telemetry://snapshot', (event) => { callback(event.payload) })
}
