# Endurance Pit Wall — 数据模型（Stage 1）

## 1. 聚合与身份

- `RaceSession`：比赛实例、赛道、计划起止、实际起止和状态。
- `TeamCar`：车队参赛车位；独立于具体设备、车手和游戏车辆对象。
- `Driver`：车手资料。
- `Device`：运行客户端的 Windows 设备。
- `TelemetrySourceIdentity`：某设备上的某个游戏/Mock 输入实例，包含来源纪元。
- `Stint`：某辆 TeamCar 由某 Driver 驾驶的一段连续比赛工作。
- `Lap`：平台接受的逻辑完成圈，属于 RaceSession、TeamCar、Stint 和 Driver。

所有主键为 UUID。`TelemetrySourceIdentity` 可变化但 `TeamCar` 不变化；一个 Stint 可以因设备故障跨越多个来源纪元。

## 2. 遥测值

`TelemetryFrame` 使用采集 UTC 毫秒和单调序列号，组合 `VehicleState`、`TyreState`、`SessionState`、`PitState` 和 `DataQuality`。单位进入字段名或新类型：`speed_kph`、`fuel_liters`、`lap_time_ms`、`tyre_temperature_celsius`。未知值为可空值并附能力/质量原因。

`LapClassification`：Normal、FirstLap、OutLap、InLap、YellowFlag、PitLane、Invalid、Incident、DataGap、ManualExcluded。

`StrategyMode`：Base、Extend、Short、FuelSave、BoxNow、DriverChange、Repair。

## 3. 计划、预测和事实

`ScheduleEntry` 分别保存：

- `planned_start_utc_ms` / `planned_end_utc_ms` / `planned_laps`
- `predicted_start_utc_ms` / `predicted_end_utc_ms` / `predicted_laps`
- `actual_start_utc_ms` / `actual_end_utc_ms` / `completed_laps`

三个时间轴含义不同，不允许复用一列或用预测覆盖计划。人工编辑计划会更新计划字段并追加 `ManualScheduleEdited` 事件；实际值只由已确认的比赛事实写入。

## 4. 圈数规则

`logical_lap_number` 是 TeamCar 在平台内的严格递增圈号。AC 的 `source_local_completed_laps` 只用于判断源内变化。新源连接时建立基线；只有观察到新的完整 LapCompleted 边沿并通过质量检查后，聚合器将当前逻辑圈数加一。因此来源从本地 83 圈切换到本地 2 圈不会把平台总圈数改为 2，也不会自动新增 81 圈。

数据库以 `(race_session_id, team_car_id, logical_lap_number)` 唯一；另以 `(telemetry_source_id, source_epoch, source_lap_sequence)` 可选去重来源重放。

## 5. SQLite 表

- `race_sessions`：状态、赛道、计划/实际 UTC 毫秒、恢复时间。
- `team_cars`：比赛外观和车辆身份。
- `drivers`：显示名和可选短名。
- `devices`：设备名、首次/最后见到时间。
- `stints`：比赛、赛车、车手、计划/实际边界和策略。
- `laps`：逻辑圈、圈速毫秒、消耗升、剩余升、分类和质量。
- `schedule_entries`：三套时间轴、圈数、策略和状态。
- `telemetry_sources`：设备、游戏、实例、来源纪元和能力。
- `domain_events`：append-only 事件头和 JSON 载荷。
- `app_settings`：命名空间键、JSON 值和更新时间。

油量以 `fuel_used_milliliters`、`fuel_remaining_milliliters` 整数存储以避免模糊 float；领域边界按需要换算为 liters。

## 6. DomainEvent

事件头包含 `event_id`、`race_session_id`、`team_car_id`、`occurred_at_utc_ms`、`source_device_id`、`kind`、`schema_version` 和 Serde JSON 载荷。事件表禁止 UPDATE/DELETE 的仓储 API。Stage 1 事件至少包括 SessionRecovered、TelemetrySourceChanged、ConnectionStateChanged、LapCompleted、PitStateChanged、ManualScheduleEdited 和 DataQualityChanged。
