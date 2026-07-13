# Endurance Pit Wall

> Stage 1 最终状态：**BLOCKED**（2026-07-13）

Windows 10/11 耐力赛工程师平台的 Stage 1 实现。首发遥测适配 Assetto Corsa 原版，提供 AC 共享内存采集、Mock 演示、SQLite 恢复、LIVE/LAPS/SETTINGS 和简中/繁中/英文界面。

核心 Rust/前端测试、Clippy、格式化、前端构建和浏览器 Mock 流程已通过；但本机 Smart App Control 阻止 Tauri CLI 原生模块和生成的未签名 EXE，Windows CI 尚未运行，真实 AC 冒烟测试也未执行。因此浏览器演示不等于桌面应用通过，当前不能标记 PASS 或 CONDITIONAL PASS。

## 环境

- Rust 1.97.0（Rust 2024 Edition）
- Node.js 24
- pnpm 10.17.1
- Visual Studio C++ Desktop workload
- WebView2 Runtime

## 开发

```powershell
pnpm install --frozen-lockfile
pnpm dev
pnpm tauri dev
```

无 AC 时可直接在 LIVE 的 Mock 控制栏完成圈次、断线、进站、速度和遥测源切换演示。正常读取共享内存不需要管理员权限。

## 验证

```powershell
./scripts/verify.ps1
```

Windows 安装包：

```powershell
pnpm tauri build
```

本机错误 4551 的精确文件、hash、CodeIntegrity 3077/3089/3099 和合规处置见 [Windows App Control 诊断](./docs/WINDOWS_APP_CONTROL_DIAGNOSIS.md)。真实 AC 测试必须按 [AC 冒烟清单](./docs/AC_REAL_GAME_SMOKE_TEST.md) 在有游戏实例的 Windows 环境执行。

Windows CI 工作流位于 `.github/workflows/windows-stage1.yml`。当前仓库没有远端，工作流尚未推送或运行，不能宣称 CI、Tauri release EXE 或 NSIS artifact 已通过。

架构、协议、数据模型与范围边界见 [docs](./docs)。本仓库没有 P2P 房间、Host 选举、邀请码、Iroh、云端业务服务器、账号、语音或移动端实现。
