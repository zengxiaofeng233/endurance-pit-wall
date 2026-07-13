<script setup lang="ts">
import { useRaceStore } from '../stores/race'
const store = useRaceStore()
</script>

<template>
  <section class="metric-strip" aria-label="实时比赛指标">
    <div><small>当前车手</small><strong>{{ store.snapshot.driver }}</strong></div>
    <div><small>逻辑总圈</small><strong class="live-value">{{ store.snapshot.logicalLap }}</strong></div>
    <div><small>当前 STINT</small><strong>{{ String(store.snapshot.stint).padStart(2, '0') }}</strong></div>
    <div><small>当前油量</small><strong class="tabular">{{ store.snapshot.fuelLiters?.toFixed(1) ?? '—' }} <em>L</em></strong></div>
    <div><small>预计可跑</small><strong class="tabular">{{ store.snapshot.estimatedLapsRemaining ?? '—' }} <em>LAPS</em></strong></div>
    <div><small>数据质量</small><strong :class="`quality-${store.snapshot.dataQuality}`">{{ store.snapshot.dataQuality.toUpperCase() }}</strong></div>
  </section>
</template>
