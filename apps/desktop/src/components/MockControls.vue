<script setup lang="ts">
import { useRaceStore } from '../stores/race'
import type { MockAction } from '../types'

const store = useRaceStore()
function run(action: MockAction): void { store.mockAction(action) }
</script>

<template>
  <section class="mock-controls" aria-label="Mock 控制">
    <div class="control-heading"><span>MOCK CONTROL</span><small>不依赖 AC</small></div>
    <button type="button" data-testid="mock-toggle" @click="run(store.snapshot.paused ? 'resume' : 'pause')">{{ store.snapshot.paused ? '继续' : '暂停' }}</button>
    <div class="speed-control" aria-label="回放速度">
      <button v-for="speed in ([1, 5, 20] as const)" :key="speed" type="button" :class="{ active: store.snapshot.speed === speed }" :data-testid="`speed-${speed}`" @click="store.setSpeed(speed)">{{ speed }}×</button>
    </div>
    <button type="button" @click="run(store.snapshot.connectionState === 'disconnected' ? 'reconnect' : 'disconnect')">{{ store.snapshot.connectionState === 'disconnected' ? '恢复连接' : '模拟断线' }}</button>
    <button type="button" class="primary" data-testid="complete-lap" @click="run('complete_lap')">完成一圈</button>
    <button type="button" @click="run('enter_pits')">进入维修区</button>
    <button type="button" @click="run('switch_source')">切换遥测源</button>
  </section>
</template>
