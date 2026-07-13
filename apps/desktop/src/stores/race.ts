import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { initialLaps, initialSchedule, initialSnapshot } from '../mockData'
import type { LapRow, LiveSnapshot, Locale, MockAction, ScheduleRow } from '../types'
import { loadLaps, loadLiveSnapshot, sendMockAction, subscribeLiveSnapshots } from '../backend'

export const useRaceStore = defineStore('race', () => {
  const locale = ref<Locale>('zh-CN')
  const activePage = ref('LIVE')
  const snapshot = ref<LiveSnapshot>({ ...initialSnapshot })
  const schedule = ref<ScheduleRow[]>(initialSchedule.map((row) => ({ ...row })))
  const laps = ref<LapRow[]>(initialLaps.map((row) => ({ ...row })))
  const dataAgeMs = computed(() => Math.max(0, Date.now() - snapshot.value.lastUpdatedUtcMs))
  const isStale = computed(() => snapshot.value.connectionState === 'stale' || dataAgeMs.value > 2_000)

  function applySnapshot(next: LiveSnapshot): void { snapshot.value = next }
  async function initializeBackend(): Promise<void> {
    const [backendSnapshot, persistedLaps] = await Promise.all([loadLiveSnapshot(), loadLaps()])
    if (backendSnapshot) applySnapshot(backendSnapshot)
    if (persistedLaps?.length) laps.value = persistedLaps
    await subscribeLiveSnapshots(applySnapshot)
  }
  function setLocale(next: Locale): void { locale.value = next }
  function setPage(page: string): void { activePage.value = page }
  function setSpeed(speed: 1 | 5 | 20): void {
    snapshot.value = { ...snapshot.value, speed }
    void sendMockAction('set_speed', speed).then((backendSnapshot) => { if (backendSnapshot) applySnapshot(backendSnapshot) })
  }

  function mockAction(action: MockAction): void {
    const now = Date.now()
    if (action === 'pause') snapshot.value = { ...snapshot.value, paused: true }
    if (action === 'resume') snapshot.value = { ...snapshot.value, paused: false }
    if (action === 'disconnect') snapshot.value = { ...snapshot.value, connectionState: 'disconnected', lastUpdatedUtcMs: now }
    if (action === 'reconnect') snapshot.value = { ...snapshot.value, connectionState: 'mock', mode: 'mock', lastUpdatedUtcMs: now }
    if (action === 'enter_pits') snapshot.value = { ...snapshot.value, lastUpdatedUtcMs: now, dataQuality: 'degraded' }
    if (action === 'switch_source') snapshot.value = { ...snapshot.value, telemetrySource: `Mock / driver-pc-${String(Math.floor(Math.random() * 90 + 10))}`, mode: 'mock', connectionState: 'mock', lastUpdatedUtcMs: now }
    if (action === 'complete_lap') completeMockLap(now)
    void sendMockAction(action).then((backendSnapshot) => { if (backendSnapshot) applySnapshot(backendSnapshot) })
  }

  function completeMockLap(now: number): void {
    const logicalLap = snapshot.value.logicalLap + 1
    const fuelBefore = snapshot.value.fuelLiters ?? 110
    const fuelRemaining = Math.max(0, fuelBefore - 2.6)
    const lap: LapRow = { id: `mock-${String(logicalLap)}`, logicalLap, stintLap: (logicalLap - 81), driver: snapshot.value.driver, lapTimeMs: 138_000 + ((logicalLap % 7) * 170), fuelUsedLiters: 2.6, fuelRemainingLiters: fuelRemaining, classification: 'normal', dataQuality: 'good' }
    laps.value = [lap, ...laps.value.filter((row) => row.logicalLap !== logicalLap)]
    snapshot.value = { ...snapshot.value, mode: 'mock', connectionState: 'mock', logicalLap, fuelLiters: fuelRemaining, estimatedLapsRemaining: Math.floor(fuelRemaining / 2.6), lastUpdatedUtcMs: now }
    schedule.value = schedule.value.map((row) => row.status === 'driving' ? { ...row, completedLaps: row.completedLaps + 1, fuelLiters: fuelRemaining, estimatedLapsRemaining: Math.floor(fuelRemaining / 2.6) } : row)
  }

  return { locale, activePage, snapshot, schedule, laps, dataAgeMs, isStale, applySnapshot, initializeBackend, setLocale, setPage, setSpeed, mockAction }
})
