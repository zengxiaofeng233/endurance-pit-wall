# Stage 1.5 最终验收报告

日期：2026-07-13（Asia/Shanghai）  
结论：**BLOCKED**  
Stage 2：**不得进入**

## 一、成果保护与依赖基线

工作区是已初始化但无 commit 的 Git 仓库；所有 Stage 1 文件原本均为 untracked，未发现 remote。没有执行 reset、checkout、清理工作树或删除重要文件。

Stage 1.5 开始时记录的 lock SHA-256：

- `Cargo.lock`: `4B55DDBDF090047B5BB0EE5723DBA097A894E734624D6581774C6C46ADDC0902`
- `pnpm-lock.yaml`: `D352CEF4E40D7717AB8D9A4DCADF88798802E958824FC8D06B268B2C2FF1EFFC`
- `package.json`: `DE4737A01D90E272B8AE62A4A8C79EBAC4CDD077AEED9933C51F914C4F589244`
- `rust-toolchain.toml`: `4217B82B8F66AB3251AC4A91E22F28F50983B6301283043E368F75841BC2F682`

为修复干净构建发现的真实版本问题，Tauri Rust/JS 依赖更新到同一代：`tauri 2.11.5`、`tauri-build 2.6.3`、`@tauri-apps/api 2.11.1`、`@tauri-apps/cli 2.11.4`。最终 lock SHA-256：

- `Cargo.lock`: `076A82D9496CFAE2162470C7E452E716101E9E908B84876A3A03275C1E008EFA`
- `pnpm-lock.yaml`: `5C1B9703A7DCF896408AB536E829B171C99E13FA3635D287AD11C48945EEF37B`

## 二、4551 根因

根因已确认：Windows 11 Smart App Control 的强制 App Control 策略 `VerifiedAndReputableDesktop` 阻止无签名/未获信誉授权的 Cargo build-script、Tauri Node 原生模块和最终 debug EXE。

- Policy GUID：`{0283AC0F-FFF1-49AE-ADA1-8A933130CAD6}`
- Version：`27555.1000.240208`
- Mode：Enforced
- 原始错误时间：`2026-07-13 15:02:24.976 +08:00`
- 原始文件：`target/debug/build/serde_core-73cd2946b3f6ef2e/build-script-build.exe`
- 文件和事件共同 SHA-256：`83AD3CDC781E46D83BF298C3C2A5EC3448EB944EAE91CA8DA1E21DE63D35C6D3`
- CodeIntegrity：3077 record 24972；3089 record 24973 报告零签名；3099 record 24826 报告该策略成功加载

后续还精确确认了 Tauri CLI `.node`、Cargo 版 Tauri CLI 的 release build-script 和生成的应用 EXE，均被同一 Policy GUID 的 3077 阻止。完整路径、hash、ACL、签名和事件编号见 `WINDOWS_APP_CONTROL_DIAGNOSIS.md`。

没有对应的 AppLocker 或 Defender 隔离事件，文件 ACL 允许读/执行。因此 AppLocker、杀毒隔离、文件权限和 Rust 编译错误都不是 4551 根因。

## 三、独立发现并修复的项目问题

全新 target 越过最初的 4551 后发现三个与安全策略无关的问题：

1. 旧的 `tauri 2.8.5` 与解析出的 `tauri-runtime 2.11.3` / `tauri-runtime-wry 2.9.3` 发生接口不兼容；已统一到兼容的 Tauri 2.11.x 依赖。
2. Windows resource build 要求 `src-tauri/icons/icon.ico`；已加入源 SVG并生成 Tauri 图标资源。
3. `seed_source` 把 `MutexGuard<Repository>` 以错误引用层级传参；已采用具名 guard 后传递 `&Repository`。

修复后 `cargo check -p endurance-pit-wall --locked` 在干净目标通过。

## 四、实际验证结果

| 类别 | 命令/场景 | 真实结果 |
| --- | --- | --- |
| 依赖 | `pnpm install --frozen-lockfile` | PASS |
| 前端 lint | ESLint | PASS |
| 前端单测 | Vitest | 9/9 PASS |
| 前端构建 | vue-tsc + Vite | PASS |
| 前端 E2E | Playwright | 1/1 PASS |
| 渲染交互 | LIVE→完成圈→切源→LAPS | PASS；83→84→84；无 console error/warn |
| Rust format | cargo fmt check | PASS |
| Rust lint | all targets, `-D warnings` | PASS |
| Rust tests | workspace | 18/18 PASS；0 failed |
| 桌面 compile check | 干净 target | PASS |
| debug Tauri EXE build | direct Cargo | 文件生成成功 |
| debug Tauri EXE launch | Windows | BLOCKED；CodeIntegrity 3077 record 24987 |
| Tauri release/NSIS | pnpm CLI | BLOCKED；原生模块 3077 record 24977 |
| Cargo Tauri CLI 对照 | exact 2.11.4 locked | BLOCKED；4551 / 3077 record 24982 |
| Windows CI | GitHub Actions | NOT RUN；仓库无 remote |
| 真实 AC | 冒烟清单 | NOT RUN；没有 AC 实例 |

浏览器 Mock 通过只证明 Vue/Pinia/Mock 流程，未证明 Tauri command、Windows 共享内存或真实 AC。

## 五、构建产物

- 已生成但被阻止启动：`target/stage15-fresh/debug/endurance-pit-wall.exe`
- Tauri release EXE：未生成
- NSIS installer：未生成
- GitHub Actions artifacts：未生成，工作流未运行

## 六、Windows CI

新增 `.github/workflows/windows-stage1.yml`，在 `windows-latest` 上固定 Node 24.18.0、pnpm 10.17.1、Rust 1.97.0，运行 frozen install、lint、Vitest、Vite build、Playwright、fmt、Clippy warnings-as-errors、Rust tests、Tauri/NSIS，并上传测试/构建日志、Tauri EXE 和 NSIS。

当前仓库没有 remote，本次未自动推送或创建外部仓库，所以 CI 真实结果是 `NOT RUN`，不是 PASS 或 FAIL。

## 七、真实 AC

已建立 `AC_REAL_GAME_SMOKE_TEST.md`，包含 AC 等待/自动连接、车辆赛道、三个 mapping、UTF-16、packet 双读、圈/油量/速度/挡位、进出站、SQLite、退出重连、模组缺失字段、崩溃恢复和切源不重置总圈。所有项目保留实际值/预期值/结果/证据列，当前全部 `NOT RUN`。

## 八、仓库结构

```text
.github/workflows/windows-stage1.yml
apps/desktop/                 Vue 3、Vitest、Playwright、Tauri 入口
crates/ac-telemetry/          AC Windows shared memory + Mock/Replay 接口
crates/domain/                纯领域模型
crates/storage/               SQLite migration/repository
crates/strategy-core/         基础纯函数策略计算
crates/telemetry-core/        圈次与来源连续性
docs/                         产品、架构、数据、协议、诊断和验收
fixtures/                     Mock 24H 数据
scripts/                      本地验证脚本
```

## 九、最终判定与 Stage 2

最终状态为 **BLOCKED**，因为 Tauri/NSIS 和真实 AC 均未完成验收，Windows CI 也没有运行证据。当前不具备进入 Stage 2 的条件。

仍未开始的 Stage 2 内容包括 Iroh 适配、P2P 房间、一次性邀请码、房间状态复制、Host 协调/选举/迁移、候选评分和 NAT/网络测试。本次没有创建这些实现。
