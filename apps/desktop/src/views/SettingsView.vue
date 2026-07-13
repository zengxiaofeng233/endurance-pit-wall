<script setup lang="ts">
import { useRaceStore } from '../stores/race'
import type { Locale } from '../types'
const store = useRaceStore()
function changeLocale(event: Event): void { store.setLocale((event.target as HTMLSelectElement).value as Locale) }
</script>
<template>
  <div class="page settings-page">
    <div class="page-heading"><div><span>LOCAL CONFIGURATION</span><h1>设置</h1></div></div>
    <section class="settings-block"><header><h2>界面</h2><p>本地显示偏好</p></header><label><span>界面语言<small>Language</small></span><select :value="store.locale" @change="changeLocale"><option value="zh-CN">简体中文</option><option value="zh-TW">繁體中文</option><option value="en">English</option></select></label></section>
    <section class="settings-block"><header><h2>遥测</h2><p>Stage 1 数据输入</p></header><label><span>数据源模式<small>切换不会重置逻辑总圈数</small></span><select :value="store.snapshot.mode" @change="store.mockAction('reconnect')"><option value="ac">Assetto Corsa</option><option value="mock">Mock 比赛</option></select></label><div class="setting-row"><span>共享内存<small>只读 · 无需管理员权限</small></span><strong class="state-waiting">等待游戏</strong></div></section>
    <section class="settings-block"><header><h2>本地存储</h2><p>SQLite 与诊断</p></header><div class="setting-row"><span>数据库<small>endurance-pit-wall.db · WAL</small></span><strong class="state-good">可写</strong></div><div class="setting-row"><span>滚动日志<small>不记录密钥或敏感令牌</small></span><strong class="state-good">已启用</strong></div></section>
  </div>
</template>
