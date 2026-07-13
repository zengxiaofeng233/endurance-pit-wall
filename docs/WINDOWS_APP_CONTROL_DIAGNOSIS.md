# Windows 错误 4551 与 App Control 诊断

## 结论

2026-07-13 的错误 4551 已确认是 Windows Smart App Control 所使用的强制 App Control 策略 `VerifiedAndReputableDesktop` 拦截了一个无 Authenticode 签名、当时未获得信誉授权的 Cargo build-script EXE。确认依据不是错误文本推测，而是 CodeIntegrity 事件 3077 的平面 SHA-256 与磁盘文件 SHA-256 完全一致，并由同一时间的 3089 零签名事件和 3099 策略加载事件交叉验证。

这次拦截不是 AppLocker、Microsoft Defender 隔离、文件 ACL 或 Rust 编译失败。干净目标目录随后能够执行重新生成的 `serde_core` build-script；它又暴露出 Tauri 依赖版本错配、图标缺失和一处 Rust 类型错误。这些项目问题已单独修复，不能归因于 4551。

## 设备与管理状态

采集时间：2026-07-13（Asia/Shanghai），当前进程未提升权限。

| 项目 | 实际值 |
| --- | --- |
| 操作系统 | Microsoft Windows 11 家庭版 中文版，x64 |
| Edition | `CoreCountrySpecific`（Home China） |
| DisplayVersion | `25H2` |
| Version / Build | `10.0.26200.8655` |
| 工作组/域 | `WORKGROUP`；未加入域 |
| Entra/Azure AD | `AzureAdJoined: NO` |
| Enterprise join | `EnterpriseJoined: NO` |
| Workplace join | `WorkplaceJoined: NO` |
| 当前令牌 | 中等完整性；未提升 |

`Win32_OperatingSystem.Caption` 明确报告 Windows 11。`CurrentVersion.ProductName` 仍返回兼容性字符串 `Windows 10 Home China`，因此本文采用 WMI Caption、Edition、Version 和 Build 的组合，不把该兼容性字符串误判为 Windows 10。

`dsregcmd /status` 未显示域、Entra 或 Workplace 加入，因此没有证据表明本机当前受组织目录管理。注册表中存在通用 enrollment GUID 项本身不足以证明设备正在受 MDM 管理。

## 生效的应用控制状态

| 证据源 | 实际值 | 含义 |
| --- | --- | --- |
| `Win32_DeviceGuard` | `CodeIntegrityPolicyEnforcementStatus = 2` | 内核模式策略强制执行 |
| `Win32_DeviceGuard` | `UsermodeCodeIntegrityPolicyEnforcementStatus = 2` | 用户模式策略强制执行 |
| CI Policy registry | `VerifiedAndReputablePolicyState = 1` | Verified/Reputable 策略开启 |
| CI Policy registry | `SAC_PreviousState = 2` | Smart App Control 状态历史值 |
| CI Policy registry | `SAC_EnforcementReason = 1` | Smart App Control 执行原因已记录 |
| CodeIntegrity 3099 | `VerifiedAndReputableDesktop`，状态 `0x0` | 相关策略成功加载 |

相关策略：

- 名称：`VerifiedAndReputableDesktop`
- Policy GUID：`{0283AC0F-FFF1-49AE-ADA1-8A933130CAD6}`
- 版本：`27555.1000.240208`
- 模式：Enforced；3077 是强制阻止事件，而不是 3076 审计事件
- Policy hash：`2668895A5B233A80432D00D67251D7B7F52686A3FB13780F4B242C5A1F937A01`
- 本地策略文件：`C:\Windows\System32\CodeIntegrity\CiPolicies\Active\{0283AC0F-FFF1-49AE-ADA1-8A933130CAD6}.cip`

在未提升权限的会话中执行 `CiTool -lp -json` 返回 `OperationResult = -2147024891`（Access denied）。因此无法用 CiTool 导出完整策略清单；本文没有请求或执行提权，也没有修改任何策略。上述相关策略的名称、ID、版本和模式来自成功读取的 CodeIntegrity 事件以及 Device Guard/注册表状态。

## 精确复现与被阻止文件

复现命令：`cargo check -p endurance-pit-wall -j 1`。

| 项目 | 实际值 |
| --- | --- |
| 开始时间 | `2026-07-13T15:02:20.3283861+08:00` / `07:02:20.3283861Z` |
| 结束时间 | `2026-07-13T15:02:25.0449222+08:00` / `07:02:25.0449222Z` |
| Cargo exit code | `101` |
| Windows error | `os error 4551` |
| 完整路径 | `D:\coding\Java\ControlTable\target\debug\build\serde_core-73cd2946b3f6ef2e\build-script-build.exe` |
| 文件长度 | `285696` bytes |
| SHA-256 | `83AD3CDC781E46D83BF298C3C2A5EC3448EB944EAE91CA8DA1E21DE63D35C6D3` |
| Authenticode | `NotSigned`；无 signer、无 timestamp |
| Zone.Identifier | 不存在；仅有默认 `$DATA` 流 |
| Cargo 目标 | `x86_64-pc-windows-msvc`，debug build-script |
| crate / step | `serde_core v1.0.228` 的 custom build command，在编译桌面 crate `endurance-pit-wall` 的依赖图期间执行 |

文件 ACL 的 owner 为当前用户；Administrators/SYSTEM 有 FullControl，Authenticated Users 有 Modify，Users 有 ReadAndExecute。文件可读且权限允许执行，因而不支持“文件系统权限导致 4551”的解释。

## 事件证据

事件日志：`Microsoft-Windows-CodeIntegrity/Operational`。

### 3077：强制阻止

- 时间：`2026-07-13T07:02:24.9764701Z`（本地 `15:02:24.9764701+08:00`）
- Event ID / Record ID：`3077 / 24972`
- 发起进程：Rust toolchain 中的 `cargo.exe`
- 被验证映像：位于设备卷 7，和上述 `build-script-build.exe` 对应
- Policy GUID：`{0283AC0F-FFF1-49AE-ADA1-8A933130CAD6}`
- Policy name：`VerifiedAndReputableDesktop`
- Requested signing level：`2`
- Validated signing level：`1`
- Status：`0xC0E90002`
- Event flat SHA-256：`83AD3CDC781E46D83BF298C3C2A5EC3448EB944EAE91CA8DA1E21DE63D35C6D3`
- Event non-flat SHA-256：`6518658D27BB8FE0FE80962AB83F25B36615C19F603B6DF121C78653474C52A5`

事件 flat hash 与 `Get-FileHash` 逐字一致，且事件时间落在 Cargo 复现窗口内。这满足“日志与具体被拦截文件对应后才能确认 App Control”的要求。

### 3089：签名信息

- 时间：`2026-07-13T07:02:24.9764797Z`
- Event ID / Record ID：`3089 / 24973`（同一 Activity 的相邻签名记录还包括 24971）
- `TotalSignatureCount = 0`
- Publisher：`Unknown`
- Signature type：`0`
- Validated signing level：`0`

这与文件的 `AuthenticodeStatus = NotSigned` 相符。

### 3099：策略加载

- 时间：`2026-07-07T03:12:16.9661619Z`
- Event ID / Record ID：`3099 / 24826`
- Policy name：`VerifiedAndReputableDesktop`
- Policy GUID、版本和 hash 与 3077 相同
- 加载状态：`0x0`
- Policy options：`0xB18C2714`

微软对事件的官方定义是：3077 表示强制策略实际阻止，3089 提供关联的签名信息，3099 表示策略已加载。参见 [App Control event ID explanations](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/operations/event-id-explanations)。

## 排除项与独立项目错误

| 候选原因 | 判断 | 证据 |
| --- | --- | --- |
| WDAC/App Control 强制策略 | 确认底层执行机制 | 3077、Device Guard enforcement 状态、相同 hash |
| Smart App Control 信誉/签名判断 | 确认本次直接策略来源 | `VerifiedAndReputableDesktop`、SAC registry、无签名 3089 |
| 组织自定义 WDAC | 未发现证据 | 设备未加入组织；相关阻止策略明确是 Verified/Reputable Desktop |
| AppLocker 路径/发布者规则 | 不支持 | 精确复现窗口内 EXE/DLL 和 MSI/Script 日志无对应阻止事件；Home 版未提供 `Get-AppLockerPolicy` cmdlet |
| Microsoft Defender/杀毒隔离 | 不支持 | 精确复现窗口内 Defender Operational 无对应检测/隔离事件；文件仍在原路径且可哈希 |
| 文件系统权限 | 排除 | ACL、owner、读取和执行权限正常 |
| Rust/Tauri 编译错误 | 不是 4551 根因，但另有真实问题 | 干净目标越过该 build-script 后暴露版本错配、缺图标和 Rust 类型错误，均已修复 |

微软说明 Smart App Control 在信誉服务无法做出安全判断时会检查有效签名，未签名或无效签名文件可能被视为不可信；同时它不提供针对单个应用的用户绕过。[Smart App Control FAQ](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions)

## 诊断性路径对照

这些实验只用于确认根因，未作为交付方案，也未复制、改名或隐藏被阻止的 EXE。

1. `CARGO_TARGET_DIR=D:\coding\Java\ControlTable\target\stage15-fresh`：重新生成的 `serde_core` build-script SHA-256 为 `3C1BFCA84B6035BFDA9354D4A7933CFCE372A99E1025FDBBC72594615E890D58`，同样未签名，但实际执行并产生 `invoked.timestamp`/`output`；未产生对应 3077。之后桌面 crate `cargo check` 成功。
2. `CARGO_TARGET_DIR=C:\Users\Yuki Wong\AppData\Local\EndurancePitWallBuildDiagnostic\target`：`cargo check -p domain -j 1 --locked` 于 `2026-07-13T07:14:48.6423745Z` 开始、`07:15:08.7688423Z` 结束，exit `0`；窗口内 3077 数量为 `0`。

因此 D 盘不是被路径规则整体封锁，标准用户 LocalAppData 也可以完成本次核心 crate 对照。新的哈希能否运行不构成长期保证；Smart App Control 的信誉决定可能随文件和环境变化。不得将切换 target、移动或改名 EXE 当作正式规避方式。

## 后续桌面构建阻止证据

干净 `cargo check`、Clippy 和 Rust 测试能够完成，并不代表同一机器上以后生成的每个二进制都会获准执行。继续进行 Tauri 打包时记录了三次新的、与同一策略对应的阻止：

| 时间（本地） | Event / Record | 发起进程 | 被阻止文件 | SHA-256 / 签名 | 构建影响 |
| --- | --- | --- | --- | --- | --- |
| `2026-07-13 15:24:29 +08:00` | 3077 / 24977，3089 / 24978 | `node.exe` | `D:\coding\Java\ControlTable\node_modules\.pnpm\@tauri-apps+cli-win32-x64-msvc@2.11.4\node_modules\@tauri-apps\cli-win32-x64-msvc\cli.win32-x64-msvc.node` | `37C4D79256120893F2C12C1385BCE5F7510B5063AFDEB09B40A9EFFEC28D0208`；NotSigned | pnpm 版 Tauri CLI 无法加载，未开始 NSIS |
| `2026-07-13 15:26:52 +08:00` | 3077 / 24982，3089 / 24983 | `cargo.exe` | `D:\coding\Java\ControlTable\target\stage15-cli-build\release\build\serde_core-70828e1cbded484f\build-script-build.exe` | `E982096F1AC7593E35513D9310528C36CEAF156DA65B5FCBBEF1F7BAB891D91E`；NotSigned | 官方 `cargo install tauri-cli 2.11.4 --locked` 的 release 编译被 4551 阻止 |
| `2026-07-13 15:28:36 +08:00` | 3077 / 24987，3089 / 24988 | `powershell.exe` | `D:\coding\Java\ControlTable\target\stage15-fresh\debug\endurance-pit-wall.exe` | `949F3D92FBFB10091B9FD7D98AFC131E7CB6B333EAE20C26711D782939596991`；NotSigned | `cargo build` 已生成 debug Tauri EXE，但 Windows 阻止启动，不能算桌面运行通过 |

三个 3077 均引用相同 Policy GUID `{0283AC0F-FFF1-49AE-ADA1-8A933130CAD6}`。相关文件可读、可哈希且仍在原路径；未发现 Defender 隔离或 AppLocker 同时阻止事件。这个结果也直接说明：给最终安装包签名并不能回溯性地授权 Cargo/Node 在编译期产生或加载的无签名临时二进制。

历史 CodeIntegrity 日志还包含同一策略对 `storage-*.exe` 测试程序及 `proc-macro2`、`serde`、`parking_lot_core` 等 build-script 的 3077。它们说明阻止不是单一 crate 的代码错误；本文以有完整路径、时间、hash 和签名核验的上述文件作为最终证据集。

## 合规解决路径

| 方案 | 当前适用性 | 说明 |
| --- | --- | --- |
| A. 管理员补充策略 | 仅适用于由设备管理员控制的开发环境 | 管理员可为受控开发工具链设计签名者、目录或 catalog 规则，并按基线是否允许 supplemental policy 正式评审和部署。当前是 Home/独立设备，且相关 SAC 策略不提供单应用例外；本项目不自动创建或部署策略。多策略关系见 [Microsoft Learn](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/design/deploy-multiple-wdac-policies)。 |
| B. Managed Installer | 当前设备不适用；企业受管设备可评估 | 需要组织配置受信任软件分发方案和启用 Managed Installer 的 App Control 策略；不是普通用户自行标记文件。见 [Microsoft Learn](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/design/configure-authorized-apps-deployed-with-a-managed-installer)。 |
| C. 独立开发机/VM | 适用，推荐 | 使用仍保持 Defender/平台安全功能开启、但明确允许本地编译工作负载的隔离 Windows 开发环境，执行完整 Tauri、NSIS 和真实 AC 验证。 |
| D. GitHub Actions Windows Runner | 适用，推荐 | 仓库已增加 `windows-latest` 干净构建工作流；当前仓库没有 remote，未推送、未触发，因此还没有 CI 结果。 |
| E. 最终发布物代码签名 | 发布前适用且必要 | 给最终 Tauri EXE/NSIS 签名有助于验证发布者和完整性，但不能自动覆盖 Cargo 编译阶段动态产生的多个 build-script/test EXE。临时 EXE 仍可能无签名且每次哈希变化，因此“只签最终安装包”不保证解决 4551。 |

没有执行或建议关闭 Defender、Smart App Control、WDAC/App Control，没有删除/修改策略，没有更改组织策略，也没有请求管理员权限。

## 可重复采集命令

以下命令均为只读，某些策略枚举在非提升会话会返回 Access denied：

```powershell
Get-CimInstance Win32_OperatingSystem
dsregcmd /status
Get-CimInstance -Namespace root\Microsoft\Windows\DeviceGuard -ClassName Win32_DeviceGuard
Get-ItemProperty HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy
Get-WinEvent -FilterHashtable @{ LogName='Microsoft-Windows-CodeIntegrity/Operational'; Id=3077,3089,3099 }
Get-WinEvent -FilterHashtable @{ LogName='Microsoft-Windows-AppLocker/EXE and DLL' }
Get-WinEvent -FilterHashtable @{ LogName='Microsoft-Windows-AppLocker/MSI and Script' }
Get-FileHash '<blocked-file>' -Algorithm SHA256
Get-AuthenticodeSignature '<blocked-file>'
Get-Acl '<blocked-file>'
CiTool -lp -json
```
