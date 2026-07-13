<script setup lang="ts">
import { computed } from 'vue'
import { useRaceStore } from '../stores/race'
import { t } from '../i18n'

const store = useRaceStore()
const statusLabel = computed(() => {
  const key = store.snapshot.connectionState === 'live' ? 'live' : store.snapshot.connectionState === 'mock' ? 'mock' : store.snapshot.connectionState === 'disconnected' ? 'disconnected' : store.snapshot.connectionState === 'stale' ? 'stale' : 'waiting'
  return t(store.locale, key)
})
const statusTone = computed(() => ['live', 'mock'].includes(store.snapshot.connectionState) ? 'good' : store.snapshot.connectionState === 'waiting_for_game' ? 'waiting' : 'bad')
</script>

<template>
  <header class="status-bar" data-testid="connection-status">
    <div class="status-primary"><span :class="['status-dot', statusTone]" /><strong>{{ statusLabel }}</strong><span>{{ store.snapshot.telemetrySource }}</span></div>
    <div class="status-context"><span>{{ store.snapshot.car }}</span><i /> <span>{{ store.snapshot.track }}</span></div>
    <div v-if="store.isStale" class="stale-warning" role="alert">数据已过期 · {{ store.dataAgeMs }} ms</div>
    <time>{{ new Date(store.snapshot.lastUpdatedUtcMs).toLocaleTimeString() }}</time>
  </header>
</template>
