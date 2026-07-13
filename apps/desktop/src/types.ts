export type Locale = 'zh-CN' | 'zh-TW' | 'en'
export type ConnectionState = 'waiting_for_game' | 'connecting' | 'live' | 'mock' | 'disconnected' | 'stale' | 'incomplete_frame' | 'incompatible_version'
export type DataQuality = 'good' | 'degraded' | 'bad' | 'unavailable'
export type StrategyMode = 'base' | 'extend' | 'short' | 'fuel_save' | 'box_now' | 'driver_change' | 'repair'
export type ScheduleStatus = 'completed' | 'driving' | 'ready' | 'risk' | 'exception' | 'planned'
export type LapClassification = 'normal' | 'first_lap' | 'out_lap' | 'in_lap' | 'yellow_flag' | 'pit_lane' | 'invalid' | 'incident' | 'data_gap' | 'manual_excluded'

export interface LiveSnapshot {
  connectionState: ConnectionState
  telemetrySource: string
  car: string
  track: string
  driver: string
  logicalLap: number
  stint: number
  fuelLiters: number | null
  estimatedLapsRemaining: number | null
  lastUpdatedUtcMs: number
  dataQuality: DataQuality
  mode: 'ac' | 'mock'
  paused: boolean
  speed: 1 | 5 | 20
}

export interface ScheduleRow {
  id: string
  stint: number
  driver: string
  plannedStartUtcMs: number
  predictedStartUtcMs: number | null
  actualStartUtcMs: number | null
  plannedLaps: number
  completedLaps: number
  estimatedLapsRemaining: number | null
  plannedEndUtcMs: number
  predictedEndUtcMs: number | null
  fuelLiters: number | null
  strategy: StrategyMode
  status: ScheduleStatus
}

export interface LapRow {
  id: string
  logicalLap: number
  stintLap: number
  driver: string
  lapTimeMs: number | null
  fuelUsedLiters: number | null
  fuelRemainingLiters: number | null
  classification: LapClassification
  dataQuality: DataQuality
}

export type MockAction = 'pause' | 'resume' | 'disconnect' | 'reconnect' | 'complete_lap' | 'enter_pits' | 'switch_source' | 'set_speed'
