<script setup lang="ts">
import AppNav from './components/AppNav.vue'
import LiveView from './views/LiveView.vue'
import LapsView from './views/LapsView.vue'
import SettingsView from './views/SettingsView.vue'
import EmptyView from './views/EmptyView.vue'
import { useRaceStore } from './stores/race'

const store = useRaceStore()
void store.initializeBackend()
</script>

<template>
  <div class="app-shell">
    <AppNav />
    <main class="workspace">
      <LiveView v-if="store.activePage === 'LIVE'" />
      <LapsView v-else-if="store.activePage === 'LAPS'" />
      <SettingsView v-else-if="store.activePage === 'SETTINGS'" />
      <EmptyView v-else :name="store.activePage" />
    </main>
  </div>
</template>
