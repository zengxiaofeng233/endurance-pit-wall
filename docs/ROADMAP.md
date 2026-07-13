# Endurance Pit Wall — 路线图

## 当前门禁

Stage 1 / Stage 1.5 当前状态为 **BLOCKED**。核心实现与自动测试已完成，但 Windows CI 没有真实运行结果，本机 Tauri/NSIS 受 Smart App Control 阻止，真实 AC 冒烟测试尚未执行。Stage 2 尚未开始，也不具备进入条件。

## Stage 1：本地可运行基础（本次范围）

完成模块化单仓库、领域模型、AC Windows 共享内存适配、Mock/Replay 接口、圈次管线、基础策略纯函数、SQLite 迁移与恢复、Tauri 生命周期、LIVE/LAPS/SETTINGS、三语言、Vitest/Playwright/Rust 测试和本地滚动日志。

## Stage 2：Iroh 房间与复制

**未开始、未实现。** 未来在独立适配层引入 Iroh 1.x：加密房间连接、一次性邀请码、成员身份、append-only 领域事件复制、断线重连和冲突测试。实现可验证的候选顺序、PeerHealthSnapshot 指标、临时协调者租约、Host 自动选举与迁移。Host 不拥有房间，高频遥测不经 Host 中转；只要至少一个成员在线，房间状态可继续传播。

Stage 2 开始前必须先解除 Stage 1 验收门禁：至少取得 Windows CI 全绿和 Tauri/NSIS artifacts，并完成真实 AC 冒烟测试后重新评审。此外需形成威胁模型、协议版本策略、密钥生命周期和跨 NAT 测试矩阵。不得用 WebSocket 云服务器替代 P2P 目标。

## Stage 3：协作策略与耐力赛工作流

扩展可审计排班编辑、驾驶时长规则、进站窗口、轮胎/维修、燃油情景和策略比较；所有算法继续作为可测试纯函数，原计划、实时预测和实际事实保持分离。

## Stage 4：更多游戏适配与成熟度

在统一 TelemetrySource 能力协商下评估其他模拟器；增加回放文件格式、诊断导出、性能基准、自动更新和签名发布。是否支持 ACC、移动端或可选云服务必须经过独立产品和安全评审，不属于既定承诺。

## 明确边界

本路线图不是提前授权。本次交付停在 Stage 1.5，不创建 Iroh/P2P 房间、邀请码、Host 候选或选举算法、网络模拟器、账号、语音或移动端。
