# 提交全部改动并构建替换本机应用

| Field | Value |
| --- | --- |
| Status | In Progress (2026-11-12 10:57) |
| Kind | Task |

## Target

- [ ] T1: 当前全部有效未提交改动保存为本地 Git 提交。
- [ ] T2: 包含 Responses 接入的 macOS 应用构建并替换本机版本，签名和隔离启动验证通过，日常数据保持完整。

## Scope

用户已确认提交全部有效改动、构建并替换本机应用。不运行测试套件，不推送或发布。构建与启动验证使用项目内 .cache/macos-release-data，保留日常资料、配置与凭据，替换前备份旧应用。

## Plan

1. 核对并提交所有当前改动，沿用既有 Tauri app／DMG 构建流程。
2. 验证产物与签名，备份旧应用后安装，执行隔离启动与构建标识核对。
3. 归档验证结果，完成审查与最终记录提交。

## Execution Log

### 001 — 已确认范围

用户确认目标。现有产品差异为已完成审查的 Responses 接入及双语文档，另有项目记忆、上游安装与 Responses 任务证据。沿用 0.2.8 版本和 ad-hoc 本地签名，不进行 Apple 公证或远程发布。打包入口为 npm run tauri build -- --bundles app,dmg，包含 CLI、扩展资源与前端构建，不执行 package:macos 的测试后置步骤。
