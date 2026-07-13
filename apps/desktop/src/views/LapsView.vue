<script setup lang="ts">
import StatusBar from '../components/StatusBar.vue'
import LapsGrid from '../components/LapsGrid.vue'
import { useRaceStore } from '../stores/race'
const store = useRaceStore()
</script>
<template><div class="page"><StatusBar /><div class="page-heading"><div><span>LAPS / SESSION</span><h1>逐圈记录</h1></div><strong>{{ store.laps.length }} LAPS</strong></div><section class="section full-grid"><LapsGrid /></section></div></template>
