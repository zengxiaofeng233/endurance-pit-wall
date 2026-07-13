<script setup lang="ts">
import { AgGridVue } from 'ag-grid-vue3'
import type { CellClassParams, ColDef, GridApi, GridReadyEvent, ValueFormatterParams } from 'ag-grid-community'
import { onBeforeUnmount, watch } from 'vue'
import { useRaceStore } from '../stores/race'
import type { ScheduleRow } from '../types'
import { isEditableScheduleField } from '../scheduleColumns'

const store = useRaceStore()
let api: GridApi<ScheduleRow> | undefined
const formatTime = ({ value }: ValueFormatterParams<ScheduleRow, number | null>): string => typeof value === 'number' ? new Date(value).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }) : '—'
const timeColumn = (headerName: string, field: keyof ScheduleRow, kind: 'planned' | 'predicted' | 'actual'): ColDef<ScheduleRow> => ({ headerName, field, minWidth: 118, valueFormatter: formatTime, cellClass: `time-${kind}`, editable: isEditableScheduleField(field), headerClass: `header-${kind}` })
const columns: ColDef<ScheduleRow>[] = [
  { headerName: '棒次', field: 'stint', pinned: 'left', width: 74, lockPinned: true },
  { headerName: '车手', field: 'driver', pinned: 'left', minWidth: 110, lockPinned: true, editable: true, cellClass: 'editable-cell' },
  timeColumn('原计划开始', 'plannedStartUtcMs', 'planned'), timeColumn('当前预计开始', 'predictedStartUtcMs', 'predicted'), timeColumn('实际开始', 'actualStartUtcMs', 'actual'),
  { headerName: '计划圈数', field: 'plannedLaps', width: 94, editable: true, cellClass: 'editable-cell' },
  { headerName: '已完成', field: 'completedLaps', width: 90, cellClass: 'readonly-cell' },
  { headerName: '预计可跑', field: 'estimatedLapsRemaining', width: 96, cellClass: 'readonly-cell' },
  timeColumn('原计划结束', 'plannedEndUtcMs', 'planned'), timeColumn('当前预计结束', 'predictedEndUtcMs', 'predicted'),
  { headerName: '当前油量', field: 'fuelLiters', width: 100, valueFormatter: ({ value }) => typeof value === 'number' ? `${value.toFixed(1)} L` : '—', cellClass: 'readonly-cell' },
  { headerName: '策略', field: 'strategy', minWidth: 106, editable: true, cellClass: 'editable-cell' },
  { headerName: '状态', field: 'status', minWidth: 92, cellClass: ({ value }: CellClassParams<ScheduleRow>) => `status-cell status-${String(value)}` },
]
const defaultColDef: ColDef<ScheduleRow> = { sortable: false, resizable: true, suppressMovable: true }
function ready(event: GridReadyEvent<ScheduleRow>): void { api = event.api }
const stop = watch(() => store.schedule, (rows) => api?.applyTransaction({ update: rows }), { deep: false })
onBeforeUnmount(stop)
</script>

<template>
  <AgGridVue class="ag-theme-quartz pit-grid schedule-grid" theme="legacy" :row-data="store.schedule" :column-defs="columns" :default-col-def="defaultColDef" :get-row-id="({ data }) => data.id" :row-height="38" :header-height="40" dom-layout="normal" @grid-ready="ready" />
</template>
