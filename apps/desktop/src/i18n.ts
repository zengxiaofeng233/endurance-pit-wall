import type { Locale } from './types'

const messages = {
  'zh-CN': { waiting: '等待游戏', live: '实时连接', mock: 'Mock 模式', disconnected: '遥测断线', stale: '数据已过期', settings: '设置', laps: '逐圈记录', noFeature: '此功能将在后续阶段提供', source: '遥测源', quality: '数据质量' },
  'zh-TW': { waiting: '等待遊戲', live: '即時連線', mock: 'Mock 模式', disconnected: '遙測斷線', stale: '資料已過期', settings: '設定', laps: '逐圈記錄', noFeature: '此功能將在後續階段提供', source: '遙測來源', quality: '資料品質' },
  en: { waiting: 'Waiting for game', live: 'Live', mock: 'Mock mode', disconnected: 'Telemetry disconnected', stale: 'Data is stale', settings: 'Settings', laps: 'Laps', noFeature: 'This feature is planned for a later stage', source: 'Telemetry source', quality: 'Data quality' },
} satisfies Record<Locale, Record<string, string>>

export function t(locale: Locale, key: keyof (typeof messages)['en']): string { return messages[locale][key] }
