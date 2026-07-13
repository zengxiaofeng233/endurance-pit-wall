<script setup lang="ts">
import * as echarts from 'echarts/core'
import { GridComponent, TooltipComponent } from 'echarts/components'
import { LineChart } from 'echarts/charts'
import { CanvasRenderer } from 'echarts/renderers'
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRaceStore } from '../stores/race'

echarts.use([GridComponent, TooltipComponent, LineChart, CanvasRenderer])
const host = ref<HTMLDivElement | null>(null)
const store = useRaceStore()
let chart: echarts.ECharts | undefined
let observer: ResizeObserver | undefined

function render(): void {
  const data = [...store.laps].reverse().filter((lap) => lap.fuelRemainingLiters !== null).slice(-12)
  chart?.setOption({
    animationDuration: 180,
    grid: { left: 36, right: 14, top: 16, bottom: 25 },
    tooltip: { trigger: 'axis', backgroundColor: '#151a1f', borderColor: '#303840', textStyle: { color: '#e8edf1' } },
    xAxis: { type: 'category', data: data.map((lap) => lap.logicalLap), axisLabel: { color: '#78838d', fontSize: 10 }, axisLine: { lineStyle: { color: '#293038' } }, axisTick: { show: false } },
    yAxis: { type: 'value', axisLabel: { color: '#78838d', fontSize: 10 }, splitLine: { lineStyle: { color: '#20262c' } } },
    series: [{ type: 'line', data: data.map((lap) => lap.fuelRemainingLiters), smooth: false, symbol: 'none', lineStyle: { color: '#35bad1', width: 2 }, areaStyle: { color: 'rgba(53,186,209,.08)' } }],
  })
}

onMounted(() => {
  if (!host.value) return
  chart = echarts.init(host.value)
  render()
  observer = new ResizeObserver(() => chart?.resize())
  observer.observe(host.value)
})
watch(() => store.laps, render, { deep: false })
onBeforeUnmount(() => { observer?.disconnect(); chart?.dispose() })
</script>

<template><div ref="host" class="fuel-chart" role="img" aria-label="剩余油量趋势" /></template>
