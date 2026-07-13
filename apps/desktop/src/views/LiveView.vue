<script setup lang="ts">
import StatusBar from '../components/StatusBar.vue'
import MetricStrip from '../components/MetricStrip.vue'
import MockControls from '../components/MockControls.vue'
import ScheduleGrid from '../components/ScheduleGrid.vue'
import FuelChart from '../components/FuelChart.vue'
import LapsGrid from '../components/LapsGrid.vue'
</script>

<template>
  <div class="page live-page">
    <StatusBar />
    <MetricStrip />
    <MockControls />
    <section class="section schedule-section"><div class="section-title"><div><h1>排班控制台</h1><p>原计划 / 当前预测 / 实际结果</p></div><span>24H · GT3</span></div><ScheduleGrid /></section>
    <div class="lower-grid">
      <section class="section chart-section"><div class="section-title"><div><h2>油量趋势</h2><p>最近 12 圈 · L</p></div></div><FuelChart /></section>
      <section class="section recent-laps"><div class="section-title"><div><h2>最近圈次</h2><p>即时完成圈事件</p></div><button type="button">查看全部</button></div><LapsGrid /></section>
    </div>
  </div>
</template>
