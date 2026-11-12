# 同步原始上游并更新本机 Mac 应用

| Field | Value |
| --- | --- |
| Status | Completed (2026-11-11 17:12) |
| Artifacts | [Artifacts](../artifacts/update-macos-from-upstream/) |
| Kind | Task |

## Target
- [x] T1: 将用户指定的原始远端最新代码同步到本地，保留并正确整合本地已有功能。
- [x] T2: 从同步后的源码生成可运行的 macOS 应用，替换本机已安装版本并验证启动，保留用户数据。

## Plan

1. 独立审查上游合并的兼容性、构建及安装验证证据。
2. 核对最终源码与安装产物身份，交付版本、备份和使用方式。

## Execution Log

### 001 — 上游与本机状态核对

用户确认原始上游是 Zleap-AI/SAG-Wiki，并要求保留本地 OpenAI／思考强度功能及用户数据。GitHub API 确认当前 fork 的 parent/source 均为该仓库。已 fetch main，固定目标为 49ce53079ed7cfec905fa1cab43a3b572f07a567，共9项上游提交，包含版本0.2.8、Zleap默认决策模型、连接验证参数修正、文档解析与界面改进。当前本地有4项已推送功能／记录提交；仅本任务生命周期文件未提交。

现有 /Applications/SAG Wiki.app 为0.2.7（build0.2.7），bundle id com.sag.desktop。正在运行开发版桌面及开发／正式服务，安装前需正常退出并停止相关服务。沿用 Tauri beforeBuildCommand 构建扩展、release CLI及前端；项目 Safari 安装镜像缺失时允许禁用导出，不会生成未公证的替代安装包。本次仅本地安装，使用仓库既有 ad-hoc 签名，不执行上传Apple公证或远端发布。

### 002 — 合并冲突与兼容性核验

以 --no-ff --no-commit 合并固定上游提交，7个文件发生冲突（模型服务、供应商列表、供应商断言、两份模型说明、两张Jev截图）。已逐一核对 base／local／upstream 意图：保留所有聊天使用共享参数构造、无旧 max_tokens=8，保留OpenAI独立Decisions；同时加入上游Zleap预设与新安装默认值。切换Zleap时补齐Zev-1及API Key鉴权，避免从OpenAI切换后使用错误模型。

真实Settings组件＋模拟桥浏览器核验六个Jev供应商均显示，OpenAI切换为gpt-6-luna／OpenAI Decisions，Zleap切换为Zev-1／Typesafe Noul；聊天连接配置仍携带gpt-6.1-sol／xhigh，保存保留两者。重新生成双语Jev截图并合并双方文档，修正连接验证说明。所有冲突已解决并暂存，git diff --cached --check通过。npm run check、Rust core全目标cargo check、文档构建通过，未运行测试套件。下一步完成本地合并提交后构建release产物。

### 003 — 用户补充本地数据隔离要求

用户提供开发客户端与服务构建不一致的截图，明确要求使用本地 SAG_DATA_DIR。后续构建入口与安装后启动验证固定使用项目内 .cache/macos-release-data，客户端与服务均使用同一批release产物。当前已启动的首轮编译不读取用户知识库，保留其编译缓存；最终将显式设置该变量重新运行构建入口。日常数据目录不作为验证环境；安装前仅正常停止其旧服务以避免下次打开出现旧构建连接，备份原应用及数据，不删除或重建日常知识库。隔离验证完成后退出验证实例，使用户下次从Finder打开时恢复默认日常数据目录。

### 004 — 构建、备份与安装验证完成

上游合并提交为 b15221a；已核验固定上游49ce530是当前HEAD祖先，本地OpenAI／思考强度提交均保留。显式 SAG_DATA_DIR=.cache/macos-release-data 运行 npm run tauri build -- --bundles app,dmg 返回0，生成0.2.8 arm64 release App及DMG。内置CLI标识 release-08c69c843d61d681，协议2。应用codesign深度严格校验及DMG hdiutil verify通过；本地ad-hoc签名，没有公证或发布。Safari安装器原来就不存在，本次仍未附带，Chrome扩展包正常生成。

旧GUI已退出；使用旧应用内CLI正常停止日常目录服务。安装脚本先完整复制日常数据到0700备份目录，再移动旧应用到 /Users/caishilin/Library/Application Support/SAG-Wiki-Backups/20261111-170100.noindex/SAG Wiki.app，并复制新构建到 /Applications/SAG Wiki.app。旧数据备份位于同目录 daily-data。安装后校验应用与构建产物文件树一致、版本及build均0.2.8、签名通过。

通过agent-desktop以显式本地SAG_DATA_DIR从安装位置启动，实际GUI进程路径为 /Applications/SAG Wiki.app/Contents/MacOS/sag-desktop。CLI service status确认运行服务来自该应用Resources/bin/sag，使用项目内数据目录，版本0.2.8且build id与内置CLI一致；原生问答页面正常显示，无服务连接错误。原生设置AX树确认思考强度入口与Zleap／Zev-1默认配置存在。启动截图仅含隔离环境，无个人资料或密钥。

验证完成后已正常退出GUI和停止隔离服务。再次计算日常数据目录全文件树hash，与安装前完全一致；安装应用文件树仍与构建一致。证据保存于本任务 evidence/installation.json、build-result.json、build-output.txt、构建／安装脚本及installed-launch.png。未运行任何测试套件，未发送模型请求、未迁移或验证日常库新版本运行；此边界用于遵守用户的本地数据隔离要求。

## Task Summary

**上游同步与模型兼容性**：本仓库整合上游0.2.8的9项提交；[模型配置](../../src/) 和 [模型服务](../../core/src/) 保留本地OpenAI Decisions／思考强度能力，同时纳入Zleap预设与新的默认模型。

**模型文档**：[docs-site](../../docs-site/) 合并两侧的中英文模型说明并更新Jev截图，与实际合并后界面一致。

**本机应用**：从当前合并源码构建本地release应用和DMG，备份并替换 /Applications/SAG Wiki.app；使用项目内隔离数据目录完成原生启动验证。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| 简洁性 | S | 使用原有Tauri打包入口与现有配置结构，仅解决冲突所需兼容点，没有新增打包系统或依赖。 | 本地脚本仅作为本次构建及安装证据，不加入产品流程。 |
| 稳定性 | A | 类型检查、core全目标编译、文档和release构建通过；安装签名、DMG、实际原生启动及同批服务构建标识均已核验；日常数据前后hash一致且有备份。 | 未运行测试套件或在日常库执行新版本迁移；本地ad-hoc签名未公证，不作为公开分发包。 |
| 完整性 | S | 固定上游已合并、本地功能保留，0.2.8已安装，隔离启动及数据保护条件均有证据，见T1／T2。 | 没有推送或发布；日常使用需用户从Finder正常打开，验证实例已退出。 |

## Result

- T1: 上游49ce530已fetch并合并为b15221a，祖先检查通过；原4项本地提交保留。7处冲突已按双方意图解决；Zleap／OpenAI预设、协议与模型切换及Sol xhigh保留经真实Settings＋模拟桥核验。类型检查、core全目标编译、文档构建与双语页面／搜索均通过，未运行测试套件。
- T2: 显式项目内SAG_DATA_DIR的release构建返回0；0.2.8 App和arm64 DMG已生成并通过codesign与hdiutil verify。旧应用及日常数据完整备份后安装，实际安装文件树与构建一致；安装版本/build均0.2.8。原生进程及CLI service status确认安装路径、隔离数据目录和同批build id；截图无连接错误。退出隔离实例和服务后日常数据hash仍与安装前一致。完整路径、摘要及脚本见evidence/installation.json等；本地ad-hoc签名未公证，未在日常库验证迁移。
- Review gate: Passed — 新鲜只读Reviewer 6f0146ce-9307-468a-9a19-8ef36063fd90无发现，反馈已保存round-01。主会话审查后check-evidence确认83文件与报告摘要verified，并重算实际安装App树hash、DMGhash、日常数据hash、源HEAD及备份存在性，均与记录一致；codesign深度严格校验再次通过，补齐审查工具无法计算摘要的证据绑定限制。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 上游源码合并含模型协议冲突解决，并已构建、备份替换本机应用，需独立核对兼容性、安装产物和数据隔离证据。
- Snapshot: snapshot:tasks/artifacts/update-macos-from-upstream/evidence/7387558c571dbaeddcbeb3f590f2a93271b54ffad3a0dc0f0e89b0775f8469aa.json#7387558c571dbaeddcbeb3f590f2a93271b54ffad3a0dc0f0e89b0775f8469aa
- Evidence: T1／T2 Result与Execution Log 001—004；evidence/installation.json绑定源码提交、安装App树hash、DMGhash、备份路径及数据保护观测；build-result／build-output证明本地SAG_DATA_DIR的成功构建。
- Task fingerprint: d719992abf702153272d588d7fd759c6c561107fcbab1fcd9b2a12545ae78414

## Review Reports

- Schema: task-review-reports/v1

| Round | Report | Snapshot | Outcome | SHA256 |
| --- | --- | --- | --- | --- |
| 01 | [Round 01](../artifacts/update-macos-from-upstream/reviews/round-01.md) | snapshot:tasks/artifacts/update-macos-from-upstream/evidence/7387558c571dbaeddcbeb3f590f2a93271b54ffad3a0dc0f0e89b0775f8469aa.json#7387558c571dbaeddcbeb3f590f2a93271b54ffad3a0dc0f0e89b0775f8469aa | no blocking findings | 27c477c8898faa68d11567674c4f4b490b5ad1cdbbc4bea989993a3c79b5c9fd |

## Verification

- Passed: T1／T2完成且复审无发现。最终check-evidence verified；当前安装App及DMG实际摘要与证据一致，日常数据hash仍与安装前完全相同，应用／数据备份存在；源码HEAD为b15221a且产品源码无未提交差异，codesign再次通过。构建及原生启动验证均显式使用项目内SAG_DATA_DIR，隔离GUI和服务已退出，临时浏览器及QA服务已清理。自评依据／限制未变化。未跑测试、未验证日常库迁移，ad-hoc未公证，无推送／发布。工作区仅任务证据及后台记忆变更，均未混入产品构建。
