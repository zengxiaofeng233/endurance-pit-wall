import type { LapRow, LiveSnapshot, ScheduleRow } from './types'

const start = Date.UTC(2026, 6, 13, 10, 0, 0)
export const initialSnapshot: LiveSnapshot = {
  connectionState: 'waiting_for_game', telemetrySource: 'AC / acpmf', car: 'GT3 #27', track: 'Spa-Francorchamps', driver: '林伟', logicalLap: 83, stint: 4,
  fuelLiters: 57.2, estimatedLapsRemaining: 20, lastUpdatedUtcMs: Date.now(), dataQuality: 'good', mode: 'ac', paused: false, speed: 1,
}

export const initialSchedule: ScheduleRow[] = [
  { id: 's1', stint: 1, driver: '林伟', plannedStartUtcMs: start, predictedStartUtcMs: start, actualStartUtcMs: start + 8_000, plannedLaps: 27, completedLaps: 27, estimatedLapsRemaining: 0, plannedEndUtcMs: start + 3_726_000, predictedEndUtcMs: start + 3_740_000, fuelLiters: 0, strategy: 'base', status: 'completed' },
  { id: 's2', stint: 2, driver: 'Alex Chen', plannedStartUtcMs: start + 3_726_000, predictedStartUtcMs: start + 3_740_000, actualStartUtcMs: start + 3_755_000, plannedLaps: 27, completedLaps: 27, estimatedLapsRemaining: 0, plannedEndUtcMs: start + 7_452_000, predictedEndUtcMs: start + 7_480_000, fuelLiters: 0, strategy: 'base', status: 'completed' },
  { id: 's3', stint: 3, driver: '王怡', plannedStartUtcMs: start + 7_452_000, predictedStartUtcMs: start + 7_480_000, actualStartUtcMs: start + 7_495_000, plannedLaps: 27, completedLaps: 27, estimatedLapsRemaining: 0, plannedEndUtcMs: start + 11_178_000, predictedEndUtcMs: start + 11_230_000, fuelLiters: 0, strategy: 'fuel_save', status: 'completed' },
  { id: 's4', stint: 4, driver: '林伟', plannedStartUtcMs: start + 11_178_000, predictedStartUtcMs: start + 11_230_000, actualStartUtcMs: start + 11_242_000, plannedLaps: 27, completedLaps: 2, estimatedLapsRemaining: 20, plannedEndUtcMs: start + 14_904_000, predictedEndUtcMs: start + 14_980_000, fuelLiters: 57.2, strategy: 'base', status: 'driving' },
  { id: 's5', stint: 5, driver: 'Alex Chen', plannedStartUtcMs: start + 14_904_000, predictedStartUtcMs: start + 14_980_000, actualStartUtcMs: null, plannedLaps: 27, completedLaps: 0, estimatedLapsRemaining: null, plannedEndUtcMs: start + 18_630_000, predictedEndUtcMs: start + 18_706_000, fuelLiters: null, strategy: 'base', status: 'ready' },
  { id: 's6', stint: 6, driver: '王怡', plannedStartUtcMs: start + 18_630_000, predictedStartUtcMs: start + 18_706_000, actualStartUtcMs: null, plannedLaps: 27, completedLaps: 0, estimatedLapsRemaining: null, plannedEndUtcMs: start + 22_356_000, predictedEndUtcMs: start + 22_450_000, fuelLiters: null, strategy: 'extend', status: 'risk' },
]

export const initialLaps: LapRow[] = [
  { id: 'l83', logicalLap: 83, stintLap: 2, driver: '林伟', lapTimeMs: 138_412, fuelUsedLiters: 2.61, fuelRemainingLiters: 57.2, classification: 'normal', dataQuality: 'good' },
  { id: 'l82', logicalLap: 82, stintLap: 1, driver: '林伟', lapTimeMs: 144_982, fuelUsedLiters: 2.75, fuelRemainingLiters: 59.81, classification: 'out_lap', dataQuality: 'good' },
  { id: 'l81', logicalLap: 81, stintLap: 27, driver: '王怡', lapTimeMs: 159_203, fuelUsedLiters: 2.32, fuelRemainingLiters: 3.01, classification: 'in_lap', dataQuality: 'degraded' },
  { id: 'l80', logicalLap: 80, stintLap: 26, driver: '王怡', lapTimeMs: null, fuelUsedLiters: null, fuelRemainingLiters: 5.33, classification: 'data_gap', dataQuality: 'bad' },
]
