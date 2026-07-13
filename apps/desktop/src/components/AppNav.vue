<script setup lang="ts">
import { useRaceStore } from '../stores/race'

const store = useRaceStore()
const items = ['LIVE', 'PLAN', 'LAPS', 'STINTS', 'DRIVERS', 'NETWORK', 'SETTINGS'] as const
</script>

<template>
  <aside class="sidebar">
    <div class="brand">
      <span class="brand-mark">EP</span>
      <div><strong>Endurance</strong><small>PIT WALL</small></div>
    </div>
    <nav aria-label="Primary">
      <button v-for="item in items" :key="item" :class="['nav-item', { active: store.activePage === item }]" type="button" @click="store.setPage(item)">
        <span class="nav-index">{{ String(items.indexOf(item) + 1).padStart(2, '0') }}</span>{{ item }}
      </button>
    </nav>
    <div class="build-info"><span class="status-dot good" />STAGE 1 · LOCAL</div>
  </aside>
</template>
