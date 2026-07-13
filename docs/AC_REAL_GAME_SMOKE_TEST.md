# Assetto Corsa 真实游戏冒烟测试

## 使用规则

本清单只用于 Assetto Corsa 原版（AC，不是 ACC）的真实 Windows 进程和共享内存。Mock、浏览器演示、单元测试或人工构造映射不能代替真实 AC 结果。每一项必须填写实际值、结果和可定位证据；结果只允许 `PASS`、`FAIL`、`BLOCKED` 或 `NOT RUN`。

本次 Stage 1.5 没有可用的 AC 实例，所以下列项目全部保持 `NOT RUN`，没有勾选通过。

建议证据目录使用 `artifacts/ac-smoke/<UTC timestamp>/`，保存应用滚动日志、去敏截图、SQLite 查询输出和测试环境版本。证据不得包含房间密钥或敏感令牌。

## 环境记录

| 项目 | 实际值 | 预期值 | 结果 | 证据 |
| --- | --- | --- | --- | --- |
| Windows 版本 | 未执行真实 AC 测试 | Windows 10/11 x64 | NOT RUN | 无 |
| AC 版本与 Steam build | 未执行真实 AC 测试 | 记录可复现的 AC 原版版本 | NOT RUN | 无 |
| 车辆/模组 | 未执行真实 AC 测试 | 先 Kunos 原厂车，再选择一个模组车 | NOT RUN | 无 |
| 赛道/布局 | 未执行真实 AC 测试 | 记录赛道和 layout | NOT RUN | 无 |
| 应用 commit / lock hash | 未执行真实 AC 测试 | 记录 Git commit 或工作树及两份 lock SHA-256 | NOT RUN | 无 |

## 测试清单

| ID | 场景与步骤 | 预期值 | 实际值 | 结果 | 证据 |
| --- | --- | --- | --- | --- | --- |
| AC-01 | AC 未启动，启动 Endurance Pit Wall 并观察至少 15 秒 | LIVE 显示“等待游戏”；进程稳定，无致命错误 | 未执行 | NOT RUN | 无 |
| AC-02 | 保持客户端运行，启动 AC 并进入赛道 | 无需重启客户端即自动连接，状态转为 Live | 未执行 | NOT RUN | 无 |
| AC-03 | 核对车辆和赛道 | 与 AC 当前车辆、赛道和 layout 一致；缺失值为 Unavailable | 未执行 | NOT RUN | 无 |
| AC-04 | 驾驶并采集 Physics/Graphics/Static | 三个映射均打开；Physics/Graphics packet 持续更新，Static 稳定可读 | 未执行 | NOT RUN | 无 |
| AC-05 | 使用含非 ASCII 名称的车手/车辆/赛道字段 | UTF-16 正确转换，无乱码、截断越界或孤立代理项 | 未执行 | NOT RUN | 无 |
| AC-06 | 查看采集诊断中的 packet ID 双读 | 前后 packet ID 相同才发布；不稳定帧丢弃并标记 incomplete，不混合半帧 | 未执行 | NOT RUN | 无 |
| AC-07 | 对照 AC HUD 的当前圈、上一圈、油量、速度、挡位 | 数值和单位一致；不可用字段不是伪造的 0 | 未执行 | NOT RUN | 无 |
| AC-08 | 正常驶入维修区和停入维修位 | 识别 pit lane/box 状态，入站圈分类正确，并即时推送事件 | 未执行 | NOT RUN | 无 |
| AC-09 | 驶出维修区并完成出站圈 | 退出维修区和 OutLap 正确识别；下一正常圈分类恢复 | 未执行 | NOT RUN | 无 |
| AC-10 | 完成一个计时圈 | 完成圈即时写入 SQLite 一次；LAPS 显示逻辑总圈、圈速、燃油和质量 | 未执行 | NOT RUN | 无 |
| AC-11 | 连接后退出 AC | 共享内存释放，客户端不崩溃并自动回到“等待游戏” | 未执行 | NOT RUN | 无 |
| AC-12 | 不重启客户端，再次启动 AC 并进入赛道 | 自动重新连接并恢复更新，无需管理员权限 | 未执行 | NOT RUN | 无 |
| AC-13 | 使用缺失部分数据的模组车辆 | 缺失字段显示 Unsupported/Unavailable，不显示伪造 0 | 未执行 | NOT RUN | 无 |
| AC-14 | 有未结束比赛和已完成圈时正常关闭并重启应用 | 恢复相同未结束比赛、逻辑总圈和已落库圈 | 未执行 | NOT RUN | 无 |
| AC-15 | 在同一 TeamCar 上从 AC 源切到 Mock/另一设备源再切回 | TelemetrySourceIdentity 改变；平台逻辑总圈不下降、不清零，不被 AC 本地圈覆盖 | 未执行 | NOT RUN | 无 |
| AC-16 | 暂停在赛道或让 AC 数据停止更新 | 明确显示 stale/数据暂时停止更新，与 AC 未启动和断线状态区分 | 未执行 | NOT RUN | 无 |
| AC-17 | 检查运行日志和关闭过程 | 数据库事务完成，当前比赛持久化，映射释放，后台任务停止，日志刷新 | 未执行 | NOT RUN | 无 |

## 最低通过证据

每个 PASS 至少附一项可审查证据：带 UTC 时间的日志片段、客户端与 AC HUD 同屏截图、对应 SQLite 只读查询、或 packet 诊断摘要。AC-06、AC-10、AC-14、AC-15 必须同时有日志/数据库类证据，不能只凭截图判定。

任何 FAIL 必须保留原始错误和发生时间；修复后新增一行复测记录，不覆盖首次结果。全部必测项 PASS 前，真实 AC 验收仍为待完成。
