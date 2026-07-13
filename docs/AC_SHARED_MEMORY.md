# Assetto Corsa 共享内存适配说明

## 1. 范围与来源验证

Stage 1 读取 AC 原版的三个命名映射：`Local\\acpmf_physics`、`Local\\acpmf_graphics`、`Local\\acpmf_static`（打开失败时兼容无 `Local\\` 前缀的名称）。实现基于 Kunos 公布的 SharedFileOut 结构定义与运行时样本校验；每个字段都在 Rust 中使用固定宽度类型、`repr(C)` 和布局测试验证，不能以来源不明的结构体盲拷贝替代。

## 2. Windows API

使用 `windows` crate 调用 `OpenFileMappingW`、`MapViewOfFile`、`UnmapViewOfFile` 和 `CloseHandle`。只申请只读映射，不需要管理员权限。所有实现放在 `cfg(windows)` 模块；非 Windows 构建提供明确的 PlatformUnsupported 状态，领域与 Mock 测试仍可运行。

## 3. 字符串

AC 静态区使用定长 UTF-16LE 数组。转换在第一个 NUL 截断并使用 `String::from_utf16`；无效代理项返回明确的 Decode 错误，不使用损失性替换来伪造合法字段。测试覆盖 NUL 截断、非 ASCII、无终止符和无效代理项。

## 4. 帧稳定性

physics 和 graphics 的首字段为 `packet_id: i32`。每次读取流程为：

1. 以易失语义读取映射内 packet ID。
2. 将整个 `repr(C)` 结构复制到本地。
3. 再次读取映射 packet ID。
4. 仅当首尾 ID 相同、复制体 ID 相同、ID 非负且关键枚举/范围合法时接受。

最多做有限次立即重试；失败标记 IncompleteFrame，不阻塞或崩溃。static 没有 packet ID，在连接时复制并验证 `sm_version` / `ac_version`、字符串终止和关键范围。动态映射之间没有 AC 保证的原子快照；适配器保留各自包号并在短容忍窗口内合并，质量状态会反映不同步。

## 5. 连接状态机

`WaitingForGame -> Connecting -> Live`。映射不存在或 AC 未启动保持 WaitingForGame；定期重试但不叠加定时器。版本无法识别进入 IncompatibleVersion，并显示检测值。packet ID 长时间不变进入 Stale；映射失效或 AC 退出进入 Disconnected，释放全部句柄并返回 WaitingForGame。任务取消后立即停止并释放映射。

## 6. 字段映射与能力

适配器只输出统一领域字段：速度、油量、转速、挡位、当前/上一圈时间、源本地圈计数、维修区状态、旗语、轮胎温度和压力等。AC 原始字段和枚举不暴露到 Vue。

每项可选能力为 Available、Unavailable 或 Unsupported。静态协议不存在、模组不提供或值不可验证时保持空值并说明原因；零只在协议明确表示真实零时使用。

## 7. 版本策略

支持的共享内存版本集中定义并有测试。未知 `sm_version` 不猜测兼容性，返回 SharedMemoryVersionUnsupported。新增版本必须先保存脱敏样本、核对官方结构、更新尺寸/偏移测试，再加入允许列表。
