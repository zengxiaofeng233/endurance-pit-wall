# Stage 1 验收清单

## 最终判定（Stage 1.5，2026-07-13）

**BLOCKED**。

判定规则只有三档：完整 Windows 构建并通过真实 AC 才是 PASS；Windows CI 完整通过而真实 AC 待测才是 CONDITIONAL PASS；Tauri/NSIS 与真实 AC 均未验证则是 BLOCKED。当前本机 debug Tauri EXE 虽由 `cargo build` 生成，但启动被 Smart App Control 阻止；Tauri CLI/NSIS 未完成，Windows CI 未运行，真实 AC 全部 NOT RUN。因此浏览器 Mock 演示不能提升验收状态。

### 实际结果

| 验证项 | 结果 | 实际证据 |
| --- | --- | --- |
| `pnpm install --frozen-lockfile` | PASS | pnpm 10.17.1，exit 0 |
| `pnpm lint` | PASS | ESLint exit 0 |
| `pnpm test -- --run` | PASS | Vitest 2 files、9 tests 全通过 |
| `pnpm build` | PASS | vue-tsc + Vite exit 0；628 modules |
| Playwright | PASS | 1/1；完成圈并切换源后保留逻辑总圈 |
| 浏览器交互冒烟 | PASS（仅 Web/Mock） | 等待游戏；83→84；切源后仍 84；LAPS 可见；无 console error/warn |
| `cargo fmt --all -- --check` | PASS | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS | exit 0 |
| `cargo test --workspace --locked` | PASS | Rust 18/18，doc tests 0 failure |
| 干净目标桌面 crate `cargo check` | PASS | `target/stage15-fresh`，exit 0 |
| debug Tauri EXE 生成 | PASS（仅生成） | `target/stage15-fresh/debug/endurance-pit-wall.exe`，SHA-256 `949F3D...6991` |
| Tauri EXE 启动 | BLOCKED | CodeIntegrity 3077 record 24987；同一 Smart App Control policy |
| pnpm Tauri CLI / release build | BLOCKED | `cli.win32-x64-msvc.node` 被 3077 record 24977 阻止 |
| Cargo 版 Tauri CLI 对照 | BLOCKED | release `serde_core` build-script 被 4551 / 3077 record 24982 阻止 |
| NSIS 安装包 | NOT GENERATED | Tauri CLI 未进入 NSIS 打包阶段 |
| Windows GitHub Actions | NOT RUN | 工作流已创建；仓库无 remote，未推送、未触发 |
| 真实 AC 冒烟 | NOT RUN | 当前无 AC 实例；`AC_REAL_GAME_SMOKE_TEST.md` 无 PASS 勾选 |

完整错误 4551 证据见 `WINDOWS_APP_CONTROL_DIAGNOSIS.md`，最终汇总见 `STAGE_1_5_FINAL_REPORT.md`。

## 1. 构建与启动

1. Windows 10/11 执行 `pnpm install --frozen-lockfile`、`pnpm build` 和 `pnpm tauri build`。**前两项通过；Tauri build 被本机 App Control 阻止。**
2. Tauri 应用可启动；无管理员权限即可打开。**未通过；生成的 debug EXE 被阻止启动。**
3. 若当前环境缺少 Rust/MSVC/WiX/NSIS 等打包依赖，必须记录准确阻塞，不能宣称安装包通过。

## 2. 运行场景

1. AC 未运行：LIVE 显示“等待游戏”，应用不退出。**仅浏览器/Mock 展示已验证，Tauri 桌面未验证。**
2. AC 启动：自动进入连接并展示经过统一模型转换的基础数据。
3. AC 退出：释放映射并回到等待状态。
4. 版本不支持、停更、半帧、字段缺失分别显示明确状态。
5. Mock：无需 AC 即可暂停/继续、选择 1x/5x/20x、断线、完成圈、进入维修区和切换源。
6. Mock 完成圈后 SQLite 只写一条，LAPS 立即更新。
7. 切换到新遥测源后平台逻辑总圈数不下降、不清零。
8. 异常退出模拟后重新打开，恢复最近未结束比赛和已完成圈。
9. LIVE 排班同时显示计划、预测、实际；视觉和数据字段互不混淆。

## 3. 自动测试

Rust 测试覆盖 UTF-16、FFI 尺寸/偏移、无效圈过滤、中位圈速、油耗、安全余量、可跑圈数、重复圈去重、来源切换、迁移、恢复和 Mock 生成。前端 Vitest 覆盖三套时间轴、连接状态、过期警告、可编辑性、Mock 速度和圈次渲染。Playwright 覆盖核心 Mock 工作流。

在可验收环境中必须真实运行并通过：

```text
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
pnpm lint
pnpm test -- --run
pnpm build
pnpm exec playwright test
```

## 4. 代码与文档审计

- Rust 2024、TypeScript strict、固定依赖版本和 `pnpm-lock.yaml` 存在。
- AG Grid 只使用 Community 包；没有 Enterprise 依赖或模块。
- Vue 不接触 SQLite/Windows API，不含策略算法，不使用 `any`。
- 后台循环可取消且没有 `setInterval` 堆叠。
- 日志滚动且不记录密钥/令牌。
- Stage 1 与 Stage 1.5 文档集合与实际代码一致，无未决占位标记或含糊的延期措辞。
- 明确没有 P2P 房间、Host 选举、云端、语音、账号或手机端实现。

## 未满足的退出条件

- 在独立 Windows 环境运行 `.github/workflows/windows-stage1.yml` 并取得完整成功记录和 artifacts。
- 生成并启动 Tauri release EXE，生成 NSIS 安装包。
- 在真实 AC 原版上完成 `AC_REAL_GAME_SMOKE_TEST.md` 全部必测项。
- 完成上述两类证据后，才可在 PASS 或 CONDITIONAL PASS 中重新判定；当前不得进入 Stage 2。
