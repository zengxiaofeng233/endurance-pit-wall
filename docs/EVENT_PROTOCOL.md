# 本地事件协议（Stage 1）

## 1. 目的

事件协议解耦高频采集、持久化、Tauri UI 和未来房间复制。Stage 1 只在本机使用；协议不代表已经实现网络安全、签名或共识。

## 2. 信封

```json
{
  "event_id": "uuid",
  "schema_version": 1,
  "kind": "lap_completed",
  "occurred_at_utc_ms": 0,
  "race_session_id": "uuid",
  "team_car_id": "uuid",
  "source_device_id": "uuid",
  "payload": {}
}
```

命名使用 snake_case，整数时间为 UTC 毫秒，未知可选值为 `null` 并附质量原因。接收方按 `event_id` 幂等处理；完成圈还受业务唯一键保护。事件顺序以聚合内序列为主，墙钟仅用于展示，不能单独解决冲突。

## 3. 通道

- `telemetry://snapshot`：约 5 Hz、可丢弃旧值的完整 UI 快照。
- `domain://event`：LapCompleted、PitStateChanged、ConnectionStateChanged、TelemetrySourceChanged、DataQualityChanged 等即时事件。
- Tauri command：读取恢复状态、列出圈次、更新设置和控制 Mock。

慢 UI 不得反压采集。快照通道使用 latest-value 语义；DomainEvent 写入有界队列，容量告警后进入 Degraded，不能静默丢失完成圈。

## 4. 人工修改审计

人工修改通过 command 提交，校验后在同一事务中更新投影并追加事件。`ManualScheduleEdited` 载荷包含目标实体、字段、修改前值、修改后值、原因和操作者设备 ID。没有绕过事件写入的仓储方法。

## 5. 未来网络边界

Stage 2 可为信封增加签名、成员身份、Lamport/混合逻辑时钟和复制确认，而不改变业务载荷。Iroh 适配器负责加密连接和点对点传输；Host 只是临时协调者。高频 `telemetry://snapshot` 默认不进入 Host 中转，房间复制聚焦领域事件和低频投影。

Stage 1 不生成邀请码、不持有房间密钥、不选择 Host、不实现伪随机候选顺序、健康评分、租约或迁移，也不使用 WebSocket 或云服务器模拟这些行为。
