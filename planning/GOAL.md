# Coco 桌面应用补全 · 目标提示词 (GOAL)

> 本文件是**长期 AI 协作开发**的系统提示词。每次开始一轮工作时，把它连同 `planning/PLAN.md` 一起喂给 AI 助手，使其在不丢失上下文的前提下持续推进补全任务。
>
> 配套文件：`planning/PLAN.md`（可勾选的模块/任务/检验点清单）。

---

## 0. 如何使用本文件

1. **每轮开工**：把本文件 `GOAL.md` + `planning/PLAN.md` 作为上下文输入。
2. **认领任务**：从 `PLAN.md` 选一个未勾选的任务，状态置 `in_progress`。
3. **动手前**：先读「必读文档引用」里该任务涉及的文件，确认当前真实状态（审计可能已过时）。
4. **动手时**：遵守「工程约束」；改动遵循既有命名/分层/serde 约定。
5. **完成时**：运行该任务的「检验点」全部命令，把实际输出贴回；勾选 `[ ]` -> `[x]` 并标注日期/commit。
6. **跨轮交接**：在对话末尾用一句话写明「本次完成了哪个任务、下一轮该从哪开始」，写入提交信息或 `planning/PROGRESS.md`。

**判定「完成」的硬规则**：任务的每个检验点都必须有**实际命令输出**佐证，而非口头声称。检验点未通过即未完成。

---

## 1. 项目是什么

**Coco** 是一个 **Tauri 2.x 桌面 AI Agent 客户端**（Windows 优先，MIT，Demo 1.0）。

- 前端：React 18 + TypeScript + Vite 6 + Zustand（状态 + 自研路由）+ Tailwind 3（暗色优先）+ Phosphor Icons + xterm.js + `@incremark/core`（增量 markdown）。
- 后端：Rust 2021 workspace，8 个 crate（`app`/`core`/`client`/`state`/`tools`/`tokenizer`/`mcp`/`skill`）。
- 打包：仅 NSIS，currentUser 安装。
- 命名惯例：crate 包名带 `deepseek-*` 前缀（引擎遗产），产品/二进制名是 `coco`。
- 当前分支：`feature/pr-1-integration`（基于 `main` + PR #1 合并，**不含 main**）。

数据流：用户输入 → `ComposeBar` → `chatStore.sendMessage`（乐观回显）→ `HybridClient` → `invoke("send_message")` → 后端 `AgentEngine` agent loop（流式 SSE + 工具调用 + 权限 9 步判定）→ Tauri 事件 → `useTauriEvents` → `chatStore` reducer（引用稳定更新）→ `MessageList` → `AssistantMessage` → `groupSegments` → `ReasoningBlock`/`MarkdownRenderer`/`ToolGroup`。

IPC 契约：Rust DTO 全 `#[serde(rename_all="camelCase")]`，Option 显式 `null`；`crates/app/src/events.rs` 有 shape 测试钉住线上格式；`frontend/src/api/contracts.ts` 是 TS 侧唯一真相源。

---

## 2. 当前状态审计结论（2026-07-24）

一次四路并行审计得出：**IPC 契约层是健康的**（67 命令全注册全实现，零 `todo!()`/`unimplemented!()`，零 TS stub-throw），但存在大量**空壳面板、死按钮、孤儿命令、死监听器、功能残缺**。核心缺口分类：

### A. 完全空壳（无后端、纯占位）
- `BrowserView`（workspace dock）：刷新/地址栏/打开三按钮全无 `onClick`，正文「原型阶段不渲染实际网页」。
- `ReviewView`（workspace dock）：硬编码 `MOCK_CHANGES` 假 diff，无真实数据源。
- `TopBar` 菜单按钮：`<IconButton icon={MenuIcon} label="菜单" />` 无 `onClick`。

### B. 设置面板「开发中」死按钮（`<Pill>开发中...</Pill>`）
- `AboutPanel`：检查更新/项目主页/许可证/第三方依赖。
- `CapabilitiesPanel`：整面板静态；自动升级 Pro、自动压缩控件 disabled。
- `GeneralPanel`：界面语言、对话字号；且 UI 偏好（enterToSend/autoScroll/collapseReasoning）仅存 localStorage，`config.rs` 不读 `ui` 字段。
- `PermissionsPanel`：默认模式 select disabled、审批超时死 Pill（文案「60秒」与后端 `GATE_TIMEOUT=300s` 不符）。
- `DeveloperPanel`：日志级别/prompt dump/数据库路径。
- `BillingPanel`：预算上限死 Pill（后端 budget 字段恒 `None`）。
- `ShortcutsPanel`：整面板纯静态参考列表。
- `ProviderPanel`：孤儿组件，因 tab 路由错位（`provider`↔`models` 标签互换）永不渲染。

### C. 死按钮 / 死监听器 / 孤儿命令
- `WelcomePage` 跑命令/搜网页两个 quick action（`disabled`, `title="未实装"`）。
- `ComposeBar` 联网搜索开关（Globe icon, `disabled`）。
- `SessionItem` 收藏 vs 置顶语义重复（都 toggle `isPinned`，无 `isStarred`）。
- 事件 `status:budget_warning` / `status:model_escalated`：后端从不 emit，前端监听器空转。
- 孤儿后端命令（已实现已注册但零调用）：`export_thread`、`list_rewind_points`、`cycle_permission_mode`、`get_permission_context`、`rewindThread`（后者虽有 chatStore action 但无按钮）。

### D. 功能残缺
- **多供应商定价**：`crates/core/src/pricing/openai.rs`、`anthropic.rs` 的 `pricing_for()` 恒返回 `None`，非 DeepSeek 模型费用统计恒为 $0。
- **多供应商余额**：`crates/app/src/commands/balance.rs:48` 仅 DeepSeek 实现，其余 `Ok(None)`。
- **Web 搜索**：`crates/tools/src/web/search.rs` 无 Exa/Serper/SerpAPI 的 dispatch arm（`config.rs` 模板 `implemented:false`）。
- **Hooks**：22 事件中 4 个从不触发（`Notification`/`InstructionsLoaded`/`ConfigChange`/`CwdChanged`）；4 种命令类型仅 `Command` 执行，`Prompt`/`Agent`/`Http` 永远 "unsupported"。
- **权限规则**：`crates/core/src/permission/settings.rs:188` 的 AddDirectories/RemoveDirectories/ReplaceRules 空臂；`crates/tools/src/permission.rs` 6 个 `PermissionRuleSource` 变体仅 `Session` 实现，`rule_content` 恒 `None`。
- **SearchPalette**：占位符说「搜索对话/项目/技能」但无项目搜索。
- `restart_mcp_server` 忽略 `name`，重连变成重连全部。

### E. 文档与代码不符（次要但需修）
- README/audit 把附件标「开发中」，实际**代码完整可用**（`ComposeBar.tsx:395` 按钮已启用）。
- **Brainstorm**（`brainstorm.rs` ~1800 行完整多代理功能）完全未在 README/audit 出现。
- `stats.rs:7` 注释说 `export_diagnostics` 是 P5 占位，实际已实现。
- `status.ts` 多处 stale 注释。

### F. 健壮性
- `main.rs:130` / `config.rs:539`：API key 缺失时用字面量 `"placeholder"` 构造 client，运行时才 401。
- `thread.rs:160`：`ThreadCache::new(0)` 会 panic。

**一个反转认知**：附件功能其实已完整可用（审计标「开发中」是过时文档）；Brainstorm 是个完整可用但文档没提的功能。补全不止是填空，还涉及对齐认知。

---

## 3. 补全目标

把 Coco 从「Demo 1.0 可用但有大量死按钮/空壳」推进到「**一个合格桌面应用：用户能触达的每个控件都有效、每个面板都接真实后端、文档与代码一致**」。

**合格线（Definition of Done）**：
1. 仓库内无 `<Pill>开发中...</Pill>` 死占位（除非该功能明确决定不做并改为「未规划」）。
2. 无空 `onClick` / `disabled` 且无注释说明的死按钮。
3. 无「已实现已注册但零调用」的孤儿命令（要么接 UI，要么删除并从 `generate_handler!` 移除）。
4. 无「前端监听但后端从不 emit」的死监听器。
5. README/audit 与代码一致：附件标可用、Brainstorm 入文档、stale 注释清理。
6. 非 DeepSeek 供应商的费用/余额有合理降级（实现或明确「不支持」提示，而非静默 $0）。

---

## 4. 必读文档引用清单

动手任何任务前，先读对应文件确认当前状态。**审计结论可能已过时，以代码为准。**

### 4.1 项目级文档（先读）
| 文档 | 路径 | 用途 |
|---|---|---|
| 项目自述 | `README.md` | 项目目标、特性矩阵、本地开发、目录图、隐私 |
| Demo 审计 | `docs/DEMO_1_0_AUDIT.md` | 已知缺口清单（注意：附件条目过时，Brainstorm 缺失）|
| 本目标提示词 | `planning/GOAL.md`（本文件）| 长任务上下文 |
| 任务清单 | `planning/PLAN.md` | 可勾选模块/任务/检验点 |
| 工作空间忽略规则 | `.gitignore` | 注意 `docs/*` 被忽略，仅留 `DEMO_1_0_AUDIT.md`+`assets/`；规划文档放 `planning/` |

### 4.2 架构骨架（理解全局）
| 主题 | 路径 | 关键内容 |
|---|---|---|
| Tauri 装配 | `crates/app/src/main.rs` | `AppState`、`generate_handler!`（~75 命令）、启动流程 |
| 事件映射 | `crates/app/src/events.rs` | `EngineEvent`→Tauri 事件 + shape 测试 |
| Agent 引擎 | `crates/core/src/engine.rs` | `AgentEngine::send_message`、agent loop、工具分区并发 |
| IPC DTO | `crates/app/src/dto.rs` | 所有请求/响应 DTO（camelCase）|
| TS 契约 | `frontend/src/api/contracts.ts` | TS 侧唯一类型真相源 |
| AgentClient 接口 | `frontend/src/api/AgentClient.ts` | 67 命令 + 27 事件声明 |
| 状态机 | `frontend/src/stores/chatStore.ts` | 中央状态机、reducer、引用稳定更新 |
| 事件订阅 | `frontend/src/hooks/useTauriEvents.ts` | 单点订阅 27 事件 |

### 4.3 按任务类型索引的文件
| 任务类型 | 必读路径 |
|---|---|
| 空壳面板（BrowserView/ReviewView）| `frontend/src/features/workspace/views/*.tsx`、`frontend/src/features/workspace/RightPanel.tsx`、`crates/app/src/commands/`（找有无对应后端）|
| 设置面板死按钮 | `frontend/src/features/settings/panels/*.tsx`、`frontend/src/features/settings/SettingsPage.tsx`、`frontend/src/features/sidebar/SettingsSidebar.tsx`、`crates/app/src/commands/config.rs` |
| 孤儿命令接线 | `crates/app/src/main.rs`（`generate_handler!`）、`frontend/src/api/tauri/TauriAgentClient.ts`、对应 `commands/*.rs` |
| 死监听器 | `frontend/src/hooks/useTauriEvents.ts`、`crates/app/src/events.rs`、`crates/app/src/commands/stats.rs`（budget）|
| 多供应商定价 | `crates/core/src/pricing/*.rs`、`crates/core/src/pricing/mod.rs` |
| 多供应商余额 | `crates/app/src/commands/balance.rs`、`crates/app/src/commands/config.rs`（provider 模板）|
| Web 搜索扩展 | `crates/tools/src/web/search.rs`、`crates/app/src/commands/config.rs`（搜索供应商模板）|
| Hooks 补全 | `crates/core/src/hooks.rs`（事件枚举 + 命令类型）、`crates/app/src/commands/hooks.rs` |
| 权限规则 | `crates/core/src/permission/settings.rs`、`crates/tools/src/permission.rs`、`crates/core/src/permission/check.rs` |
| 文档对齐 | `README.md`、`docs/DEMO_1_0_AUDIT.md`、`crates/app/src/commands/stats.rs:7`、`frontend/src/api/status.ts` |
| 健壮性 | `crates/app/src/main.rs:128-135`、`crates/app/src/commands/config.rs:539`、`crates/core/src/thread.rs:160` |

### 4.4 验证与构建命令
| 用途 | 命令 |
|---|---|
| 前端类型检查 | `cd frontend && npm run build`（内含 `tsc -b`）|
| 前端单测 | `cd frontend && npm test`（若有）|
| 后端编译 | `cd crates/app && cargo build` |
| 后端测试（含 IPC shape）| `cd crates/app && cargo test` |
| 全 workspace 测试 | `cargo test --workspace` |
| 端到端 | `cd frontend && node e2e/run-e2e.mjs`（Playwright 自定义 harness）|
| 启动开发 | `scripts/dev.bat`（Windows）或 `cd crates/app && cargo tauri dev` |
| 发布构建 | `scripts/build-release.bat` |

---

## 5. 工程约束

1. **IPC 契约纪律**：新增/改 DTO 必须同时改 `dto.rs`（加 `#[serde(rename_all="camelCase")]`）和 `contracts.ts`；Option 显式 `null`，不用 `skip_serializing_if`；新增事件要在 `events.rs` 加 shape 测试。
2. **后端命令**：新增 `#[tauri::command]` 必须注册进 `main.rs` 的 `generate_handler!`，并在 `TauriAgentClient.ts` 加映射，在 `AgentClient.ts` 接口声明，在 `MockAgentClient.ts` 加 mock（除非 tauri-only）。
3. **CONTRACT_STATUS**：新端点在 `frontend/src/api/status.ts` 标 `connected`/`mock`/`wip`，且必须真实（不要像现在那样全标 connected 掩盖问题）。
4. **前端**：组件遵循 feature-folder；状态进对应 Zustand store；引用稳定更新（`upsertMessage` 模式）；`React.memo` 友好；暗色优先。
5. **Rust**：`state` crate 保持 `#![deny(unsafe_code, clippy::unwrap_used)]`、`#![warn(missing_docs)]`；热路径避免 `unwrap()`/`expect()`；错误用 `Result<T, String>` 经 `.map_err(|e| e.to_string())`。
6. **持久化分层**：`config.json`（用户配置：providers/webSearch/theme/language/budget/compaction/shell/apiKey/baseUrl）；SQLite `state.db`（threads/projects/messages/usage/...）；`mcp.json`（MCP 服务器）；磁盘文件（output-styles/*.md、skills）。不要把 UI 偏好塞进 config.json 除非 `config.rs` 真的读它。
7. **不碰 main 分支**：所有工作在 `feature/pr-1-integration` 或其子分支；合并进 main 需用户明确授权。
8. **提交**：用户要求才提交；提交信息写明完成哪个任务、检验点输出摘要。

---

## 6. 决策原则

- **能接线就别重写**：孤儿命令后端已实现，优先接 UI 而非重做。
- **能降级就别静默**：多供应商余额不支持时，UI 应显示「该供应商不支持余额查询」而非空白或假 $0。
- **能复用就别造**：UI 偏好已有 `uiStore`（localStorage `ds.ui.v1`），别在 `settingsStore` 重复一份。
- **YAGNI**：`ShortcutsPanel` 这种纯参考列表，若决定不做交互，就把「开发中」改成「参考」并说明，不必硬造后端。
- **文档跟随代码**：每次改完功能，同步更新 README/audit 对应条目；删除 stale 注释。
- **检验先于声称**：任务完成的唯一凭证是检验点命令的实际输出。

---

## 7. 里程碑速览（详见 PLAN.md）

| 里程碑 | 优先级 | 范围 |
|---|---|---|
| M1 空壳与死按钮 | P0 | BrowserView/ReviewView/TopBar 菜单/WelcomePage 死按钮/ComposeBar 联网开关/设置路由错位 |
| M2 设置面板「开发中」项 | P1 | About/Capabilities/General/Permissions/Developer/Billing/Shortcuts 七面板 |
| M3 孤儿命令接线 | P1 | export_thread/rewind/list_rewind_points/cyclePermissionMode/getPermissionContext |
| M4 功能残缺补全 | P2 | 多供应商定价/余额、Exa/Serper/SerpAPI、Hooks 未触发事件、权限规则空臂 |
| M5 死监听器与事件对齐 | P2 | budget_warning/model_escalated 接通或移除 |
| M6 文档对齐 | P2 | README/audit 修正、stale 注释清理 |
| M7 健壮性 | P3 | API key 缺失快速失败、ThreadCache capacity 校验 |
