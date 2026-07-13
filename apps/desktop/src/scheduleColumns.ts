import type { ScheduleRow } from './types'

const editableFields = new Set<keyof ScheduleRow>(['driver', 'plannedStartUtcMs', 'plannedEndUtcMs', 'plannedLaps', 'strategy'])

export function isEditableScheduleField(field: keyof ScheduleRow): boolean {
  return editableFields.has(field)
}
