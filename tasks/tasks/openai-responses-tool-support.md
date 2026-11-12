# 接入 OpenAI Responses 以支持 Sol 思考强度与工具调用

| Field | Value |
| --- | --- |
| Status | Completed (2026-11-11 17:44) |
| Artifacts | [Artifacts](../artifacts/openai-responses-tool-support/) |
| Kind | Task |

## Target
- [x] T1: gpt-6.1-sol 经 OpenAI Responses API 同时使用已支持的思考强度与 SAG／MCP 工具，正确处理流式回答和多轮工具回传。
- [x] T2: 现有聊天供应商与 Decisions 配置保持兼容，相关中英文使用文档及必要截图与实际行为一致。

## Scope

源代码接入与验证。保留其他供应商、Decisions、思考档位与工具审批边界。不运行测试套件，不安装或替换应用，不推送或发布。需要运行服务时使用项目内 SAG_DATA_DIR。

## Plan

1. 已完成协议接入、双语文档同步与受控验证。
2. 对当前快照执行独立只读审查，处理确认问题后核验最终交付。

## Execution Log

### 001 — 协议边界与实现

用户在目标检查后回复 yes，继续既定范围。官方迁移、函数调用与推理指南确认 Sol 工具调用必须使用 Responses；store=false 时需回传输出项目以保持工具和推理上下文。已增加独立协议适配模块并接入现有工具循环，保留原有 Chat Completions 与 Decisions 分支；实现尚未编译或运行验证。

### 002 — 完成受控验证

Rust 全目标编译、前端类型检查与生产构建、文档构建通过。真实 OpenAI 请求验证 low／medium／high／xhigh、默认连接、SAG 检索后引用回答、对话追问、两轮函数结果回传和 MCP stdio 工具审批后继续回答。合成 loopback 验证加密推理项原样回传、碎片 UTF-8／多行 SSE／缺少尾部空行、摘要增量、非流式格式映射、用量、提前断流、长度限制、非法参数、拒绝、错误脱敏与取消；旧 Chat Completions 分支仍返回相同内容与用量。未运行测试套件，未启动桌面实例或使用日常资料。

四个中英文文档页面已同步，生产服务的页面与中英文搜索返回成功。界面无改动，无需更新截图。剩余工作为证据归档、自查与独立只读审查。

## Task Summary

**模型与工具循环**：[core](../../core/) 增加 Responses 请求与流式解析，自动路由官方 Sol 和显式 Responses 地址，保存当前回答内的输出项目用于工具续接，并避免将加密状态当成摘要文本。

**使用文档**：[docs-site](../../docs-site/) 同步模型设置与问答的中英文说明，解释思考参数、工具支持、默认协议与状态保存边界。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| 简洁性 | A | 协议集中于独立适配模块，复用已有请求、工具执行与授权逻辑，无新增依赖或 UI 配置。 | 显式 Responses URL 需供应商自行实现对应协议，未扩展全部模型的能力映射。 |
| 稳定性 | A | 编译／前端检查通过，真实 SAG 与 MCP 续接成功；本地故障探针覆盖断流、取消、拒绝和用量，详见 evidence 日志。 | 未运行测试套件与原生桌面完整流程；长上下文压缩仅静态检查，无真实资料质量验证。 |
| 完整性 | A | 四档与默认、历史、多轮工具、双语文档页面与搜索均有观察证据，保持非 Responses 与 Decisions 路径。 | 不包含安装、发布、所有兼容服务或所有外部 MCP 工具验证；截图不变。 |

## Result

- T1: 真实 OpenAI Responses 验证四档与默认、SAG 引用、历史、两轮工具和 MCP 审批续接；合成 SSE 观察取消、断流、错误、用量与加密项回传。见 ../artifacts/openai-responses-tool-support/evidence/{live,mcp,transport}.log；未验证原生桌面与长上下文压缩运行。
- T2: 旧 Chat Completions loopback 内容／用量通过；Decisions 调用与协议保持原分支，未重复调用评分 API。Rust 全目标编译、Svelte 检查、前端与文档构建通过；四个双语页面及搜索 HTTP 200。见 evidence 中 cargo-check／frontend-check／frontend-build／docs-build／docs-pages；UI 不变，未改截图、未运行测试套件。
- Review gate: Passed — 独立审查 round-01 无确认问题；审查者要求主会话补核的快照身份已用 check-evidence 对全部 19 个文件验证，snapshot verified、报告摘要 verified。原生、长上下文运行等非阻塞限制继续保留。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 新增有状态项目回传与流式协议，涉及工具执行、上下文及错误边界，需要独立审查。
- Snapshot: snapshot:tasks/artifacts/openai-responses-tool-support/evidence/18044075b805d6964756e0f58813f47c00cea51a3305c7c2d6537e31040086b9.json#18044075b805d6964756e0f58813f47c00cea51a3305c7c2d6537e31040086b9
- Evidence: 任务 Result 与 Self Assessment；受控真实和 loopback 请求、编译与文档页面检查日志已归档。
- Task fingerprint: c67cbf042f669624aeac275ad848a426ee87672f705df2cb08f5e621cdf03674

## Review Reports

- Schema: task-review-reports/v1

| Round | Report | Snapshot | Outcome | SHA256 |
| --- | --- | --- | --- | --- |
| 01 | [Round 01](../artifacts/openai-responses-tool-support/reviews/round-01.md) | snapshot:tasks/artifacts/openai-responses-tool-support/evidence/18044075b805d6964756e0f58813f47c00cea51a3305c7c2d6537e31040086b9.json#18044075b805d6964756e0f58813f47c00cea51a3305c7c2d6537e31040086b9 | no blocking findings | 350b4ac9076ca64e957c9d762118c9611abcaef0ab4187ceee7bd40bed6882e0 |

## Verification

- Passed: 审查后 check-evidence 验证 19 个源码／双语文档／探针与日志文件字节及 Git 身份一致，审查报告已归档；git diff --check 通过，无审查范围漂移。Result 的编译、受控真实／loopback、文档页面与搜索观察保持适用，Simplicity／Stability／Completeness 自评仍适用。未运行测试套件，未安装或发布。
