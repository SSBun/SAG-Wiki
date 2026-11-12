# 提交全部改动并构建替换本机应用

| Field | Value |
| --- | --- |
| Status | Completed (2026-11-12 11:15) |
| Artifacts | [Artifacts](../artifacts/commit-build-install-responses/) |
| Kind | Task |

## Target
- [x] T1: 当前全部有效未提交改动保存为本地 Git 提交。
- [x] T2: 包含 Responses 接入的 macOS 应用构建并替换本机版本，签名和隔离启动验证通过，日常数据保持完整。

## Scope

用户已确认提交全部有效改动、构建并替换本机应用。不运行测试套件，不推送或发布。构建与启动验证使用项目内 .cache/macos-release-data，保留日常资料、配置与凭据，替换前备份旧应用。

## Plan

1. 核对并提交所有当前改动，沿用既有 Tauri app／DMG 构建流程。
2. 验证产物与签名，备份旧应用后安装，执行隔离启动与构建标识核对。
3. 归档验证结果，完成审查与最终记录提交。

## Execution Log

### 001 — 已确认范围

用户确认目标。现有产品差异为已完成审查的 Responses 接入及双语文档，另有项目记忆、上游安装与 Responses 任务证据。沿用 0.2.8 版本和 ad-hoc 本地签名，不进行 Apple 公证或远程发布。打包入口为 npm run tauri build -- --bundles app,dmg，包含 CLI、扩展资源与前端构建，不执行 package:macos 的测试后置步骤。

### 002 — 提交与构建启动

全部现有源码、双语文档、记忆、任务记录与证据已提交为 71c1a50。额外显式纳入被通用 *.log 规则忽略、但被 Responses 快照引用的七份验证日志；保留原始日志字节（含进度输出空白），未修改历史证据。已启动 app／DMG Release 构建，环境 SAG_DATA_DIR 指向项目 .cache/macos-release-data。产物完成与安装尚待验证。

### 003 — 安装与隔离启动验证

Release app／DMG 构建成功，产物及安装位置 codesign 验证和 hdiutil verify 均通过。新构建为 release-c7bcd83d3bddb4af，版本仍为 0.2.8。已正常停止日常服务，备份旧应用与完整日常数据后替换应用；安装、隔离启动并退出后，日常数据哈希均一致。已挂载 DMG 并确认其内部 app 与构建目录及安装目录的完整树哈希一致。原生窗口已出现并存有截图，隔离服务目录和构建标识已核对，验证实例与服务均已停止。

### 004 — 配套 CLI 的同版本构建更新

首次隔离启动仍使用旧全局 CLI，源于现有 bootstrap 对相同版本不同构建的保护。标准 install cli 在检查未登记的 .zprofile 配置时拒绝执行，未覆盖该配置。已备份受管理的 CLI、安装凭据及 .zshrc／.zprofile，验证旧 CLI 内容符合所有权凭据后，原子替换为新应用内的 CLI，并同步对应版本、构建标识和内容哈希；失败路径保留恢复备份。两份 shell 配置字节保持一致。重新启动后服务使用新应用内 CLI，版本／构建标识一致。此操作未修改产品源码，也未变更日常模型配置与知识库。证据见 installation.json。

## Task Summary

**桌面分发**：生成 macOS app 与 DMG，并替换 [本机 SAG Wiki](</Applications/SAG Wiki.app>)，保留旧应用与日常数据备份；同步受管理 CLI，使桌面与后台使用本次 Responses 构建。

**验证记录**：[任务证据](../artifacts/commit-build-install-responses/evidence/) 保存构建输出、安装与备份身份、内容摘要和原生启动截图。本任务未修改产品源码。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| 简洁性 | A | 复用现有 Tauri 构建和本地安装流程，无产品代码或版本调整；配套 CLI 使用同一构建字节。 | 标准 CLI 安装因用户 shell 配置拒绝，采用有备份与摘要校验的原子替换。 |
| 稳定性 | A | 签名、DMG、应用完整树与 CLI 凭据核对通过；日常数据前后哈希一致，shell 配置不变，隔离服务构建正确。 | 未公证、未运行测试套件；未在日常库上验证新版本启动。 |
| 完整性 | A | 全部原有改动已提交；新应用和配套 CLI 已安装并验证，隔离实例停止，备份可恢复。 | 仅完成本地交付，不包含远程推送、发布或日常库完整问答验证。 |

## Result

- T1: 全部既有有效改动已提交 71c1a508aa5a6c21f753accad4dae28f46d6a848，包括源码、双语文档、记忆及历史任务证据，并补齐被 *.log 忽略的必要验证日志。
- T2: Release 0.2.8 / release-c7bcd83d3bddb4af 已安装；签名及 DMG 验证通过，DMG／构建／安装 app 树摘要相同；原生窗口与隔离服务已观察，配套 CLI 及安装凭据一致，shell 配置与日常数据不变，验证实例已停止。见 evidence/installation.json 与 installed-launch.png；未公证、未运行测试套件或日常库启动。
- Review gate: Passed — 独立只读审查 round-01 无确认问题；主会话审查后重新核对实际 App 树、DMG、CLI／receipt、日常数据、shell 配置摘要和隔离进程停止，均一致；Git cat-file 验证两个提交存在，当前只剩最终记录待提交。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 应用与配套受管理 CLI 替换涉及运行产物身份和日常数据边界，需要独立审查安装证据。
- Snapshot: snapshot:tasks/artifacts/commit-build-install-responses/evidence/2ba9214b75b100c17214b500c16335bff5c4a1f87e2dfb70509715303ef63536.json#2ba9214b75b100c17214b500c16335bff5c4a1f87e2dfb70509715303ef63536
- Evidence: Result T1/T2、Self Assessment 与 installation.json：签名、DMG／App 字节一致、CLI 同构建、隔离启动和数据不变。
- Task fingerprint: 2320868ca7eb10d4b6fbc96abf2497ce6b83db8b1da3ae5065a76671c89c1f1c

## Review Reports

- Schema: task-review-reports/v1

| Round | Report | Snapshot | Outcome | SHA256 |
| --- | --- | --- | --- | --- |
| 01 | [Round 01](../artifacts/commit-build-install-responses/reviews/round-01.md) | snapshot:tasks/artifacts/commit-build-install-responses/evidence/2ba9214b75b100c17214b500c16335bff5c4a1f87e2dfb70509715303ef63536.json#2ba9214b75b100c17214b500c16335bff5c4a1f87e2dfb70509715303ef63536 | no blocking findings | 56b93ca4e0f5ec97678d3f3c899c0a7cbd6a2bc7a01034b44082e66acfbfb827 |

## Verification

- Passed: 审查后实际安装 App 与构建树、DMG、CLI／receipt 均匹配安装记录；签名通过，数据及 shell 配置未变，隔离 app／service 已退出；check-evidence snapshot verified。Self Assessment 仍适用。最终生命周期与审查记录随最后提交保存，不改已构建源码。
