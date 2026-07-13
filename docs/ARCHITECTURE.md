# Endurance Pit Wall — 架构（Stage 1）

## 1. 总体结构

```text
AC shared memory / Mock / Replay skeleton
                 │
        TelemetrySource trait
                 │ normalized TelemetryFrame
        telemetry-core pipeline
          │ snapshots   │ immediate events
          ▼             ▼
      Tauri state   storage write queue ──► SQLite
          │
   commands + events (typed DTO)
          │
       Vue / Pinia ──► LIVE, LAPS, SETTINGS
```

Rust 工作区由 `domain`、`ac-telemetry`、`telemetry-core`、`strategy-core`、`storage` 和桌面入口组成。前端只能调用 Tauri command 并订阅 event；不能直接访问 SQLite、共享内存或策略计算。

## 2. 模块边界

### domain

纯领域类型、ID、单位、状态和 DomainEvent。只依赖 Serde、UUID 和 thiserror，不依赖 Tauri、SQLite、Tokio 或 Windows API。领域命名不出现 AC 原始字段名。

### ac-telemetry

定义 `TelemetrySource` 及 AC、Mock、Replay 三种实现。AC 适配器负责 Windows 共享内存映射、稳定帧读取、UTF-16 解码和统一模型转换；Windows API 全部在 `cfg(windows)` 下。Mock 可独立运行，Replay 在 Stage 1 仅提供明确的 Unsupported 骨架。

### telemetry-core

负责采样、圈次状态机、异常分类、数据质量和事件生成。输入为统一 `TelemetryFrame`。逻辑圈数由聚合状态和已接受事件推进，不采用新源报告的累计圈数作为赋值。

### strategy-core

只包含纯函数：平均油耗、中位数有效圈速、可跑圈数、安全余量，以及计划/预测/实际时间容器。不读取数据库、网络或 UI 状态。

### storage

拥有版本化 SQLite 迁移和仓储。单独的 Tokio 写入任务通过有界通道接收写请求，避免阻塞采集线程。事务、唯一键和 append-only 约束在数据库层兜底。

### apps/desktop

Tauri 入口组合依赖并管理生命周期。Rust 内部可以高频采集，但发送 UI 快照前做约 5 Hz 节流；完成圈、进站和断线事件不等待下一次快照。Vue 使用 Pinia 维护规范化状态，表格通过事务更新行而非逐帧重建。

## 3. 生命周期

启动时先初始化滚动日志和 SQLite，运行迁移，恢复最近的未结束 RaceSession，然后启动存储写队列和所选遥测源。AC 源用可取消循环重试映射；不存在不是致命错误。关闭时依次取消采集、等待采集退出、关闭写入通道并等待事务完成、保存会话快照、释放映射、刷新日志。

## 4. 数据一致性

AC 每个动态映射按 `packet_id_before -> 复制结构 -> packet_id_after` 读取；仅在 ID 相同且满足版本/范围检查时发布。连续失败产生 IncompleteFrame，长期不更新产生 Stale。来自不同映射的 physics 和 graphics 以各自 packet ID、采样时间和容忍窗口合并，不能宣称跨映射原子性。

完成圈采用数据库业务唯一键去重。源切换会生成 `TelemetrySourceChanged` 事件并开始新的来源纪元，但不会修改 TeamCar 的逻辑总圈数。

## 5. 未来 Iroh 1.x 边界

Stage 1 仅在领域层预留网络无关的接口概念：

- `RoomTransport`：发送已签名领域事件和低频快照，不关心 Host 身份。
- `RoomReplica`：按事件 ID 幂等合并 append-only 事件。
- `CoordinatorLease`：表达临时协调者任期，而不是房间所有权。
- `PeerHealthSnapshot`：未来承载覆盖率、直连比例、延迟、丢包、抖动和稳定性。

这些接口不包含 Iroh 类型，具体 Iroh 1.x 适配器属于 Stage 2。高频遥测未来采用源到订阅者的数据路径，不经 Host 中转。本阶段不实现 transport、房间、候选排序、评分、选举、租约或迁移，也不提供假的网络实现。

## 6. 安全边界

当前本地事件可记录设备 UUID，但没有身份认证含义。未来房间密钥只能进入专用密钥存储和加密传输，禁止写入 DomainEvent、SQLite 普通设置或日志。
