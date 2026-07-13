import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { useRaceStore } from '../src/stores/race'

describe('race store', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('keeps planned predicted and actual times separate', () => {
    const row = useRaceStore().schedule[0]
    expect(row).toBeDefined()
    expect(row?.plannedStartUtcMs).not.toBe(row?.actualStartUtcMs)
    expect(row?.predictedStartUtcMs).not.toBeNull()
  })

  it('represents waiting connected and disconnected states', () => {
    const store = useRaceStore()
    expect(store.snapshot.connectionState).toBe('waiting_for_game')
    store.mockAction('reconnect')
    expect(store.snapshot.connectionState).toBe('mock')
    store.mockAction('disconnect')
    expect(store.snapshot.connectionState).toBe('disconnected')
  })

  it('flags stale telemetry', () => {
    const store = useRaceStore()
    store.applySnapshot({ ...store.snapshot, lastUpdatedUtcMs: Date.now() - 3_000 })
    expect(store.isStale).toBe(true)
  })

  it('supports all requested mock speeds', () => {
    const store = useRaceStore()
    for (const speed of [1, 5, 20] as const) { store.setSpeed(speed); expect(store.snapshot.speed).toBe(speed) }
  })

  it('renders a completed mock lap without resetting total on source switch', () => {
    const store = useRaceStore()
    store.mockAction('complete_lap')
    const total = store.snapshot.logicalLap
    expect(store.laps[0]?.logicalLap).toBe(total)
    store.mockAction('switch_source')
    expect(store.snapshot.logicalLap).toBe(total)
  })
})
