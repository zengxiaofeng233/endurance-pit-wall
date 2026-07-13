<script setup lang="ts">
import { AgGridVue } from 'ag-grid-vue3'
import type { ColDef } from 'ag-grid-community'
import { useRaceStore } from '../stores/race'
import type { LapRow } from '../types'

const store = useRaceStore()
const formatLap = (ms: number | null): string => ms === null ? '—' : `${String(Math.floor(ms / 60_000))}:${((ms % 60_000) / 1_000).toFixed(3).padStart(6, '0')}`
const columns: ColDef<LapRow>[] = [
  { headerName: '逻辑总圈', field: 'logicalLap', pinned: 'left', width: 105 }, { headerName: 'Stint 圈', field: 'stintLap', width: 92 }, { headerName: '车手', field: 'driver', minWidth: 110 },
  { headerName: '圈速', field: 'lapTimeMs', minWidth: 110, valueFormatter: ({ value }) => formatLap(typeof value === 'number' ? value : null) },
  { headerName: '油耗', field: 'fuelUsedLiters', width: 95, valueFormatter: ({ value }) => typeof value === 'number' ? `${value.toFixed(2)} L` : '—' },
  { headerName: '剩余油量', field: 'fuelRemainingLiters', width: 112, valueFormatter: ({ value }) => typeof value === 'number' ? `${value.toFixed(2)} L` : '—' },
  { headerName: '圈次分类', field: 'classification', minWidth: 120 }, { headerName: '数据质量', field: 'dataQuality', minWidth: 108 },
]
</script>
<template><AgGridVue class="ag-theme-quartz pit-grid laps-grid" theme="legacy" :row-data="store.laps" :column-defs="columns" :default-col-def="{ resizable: true, suppressMovable: true }" :get-row-id="({ data }) => data.id" :row-height="40" :header-height="40" /></template>
