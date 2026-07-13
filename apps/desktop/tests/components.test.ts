import { createPinia, setActivePinia } from 'pinia'
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import StatusBar from '../src/components/StatusBar.vue'
import MockControls from '../src/components/MockControls.vue'
import { isEditableScheduleField } from '../src/scheduleColumns'
import { useRaceStore } from '../src/stores/race'

describe('Stage 1 UI', () => {
  beforeEach(() => setActivePinia(createPinia()))

  it('shows AC waiting state', () => {
    expect(mount(StatusBar, { global: { plugins: [createPinia()] } }).text()).toContain('等待游戏')
  })

  it('shows stale data warning', () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    const store = useRaceStore()
    store.applySnapshot({ ...store.snapshot, lastUpdatedUtcMs: Date.now() - 5_000 })
    const wrapper = mount(StatusBar, { global: { plugins: [pinia] } })
    expect(wrapper.text()).toContain('数据已过期')
  })

  it('changes mock speed from controls', async () => {
    const pinia = createPinia()
    const wrapper = mount(MockControls, { global: { plugins: [pinia] } })
    await wrapper.get('[data-testid="speed-20"]').trigger('click')
    expect(wrapper.get('[data-testid="speed-20"]').classes()).toContain('active')
  })

  it('distinguishes editable plan fields from readonly calculated fields', () => {
    expect(isEditableScheduleField('plannedStartUtcMs')).toBe(true)
    expect(isEditableScheduleField('plannedLaps')).toBe(true)
    expect(isEditableScheduleField('predictedStartUtcMs')).toBe(false)
    expect(isEditableScheduleField('completedLaps')).toBe(false)
  })
})
