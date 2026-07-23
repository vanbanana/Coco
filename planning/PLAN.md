# Coco 桌面应用补全 · 计划与任务清单 (PLAN)

> 配套 `planning/GOAL.md`（目标提示词）。每轮工作认领一个未勾选任务，完成后把 `[ ]` 改 `[x]` 并附 commit。
>
> **判定完成**：每个检验点必须有**实际命令输出**佐证，而非口头声称。检验点未通过即未完成。
>
> 优先级：**P0**（必做，挡住「合格桌面应用」门槛）> **P1**（必做，核心体验）> **P2**（应做，功能完整性）> **P3**（可做，健壮性/打磨）。

---

## 进度总览

| 里程碑 | 优先级 | 任务数 | 完成 | 状态 |
|---|---|---|---|---|
| M1 空壳与死按钮 | P0 | 7 | 1/7 | 进行中 |
| M2 设置面板「开发中」项 | P1 | 7 | 0/7 | 未开始 |
| M3 孤儿命令接线 | P1 | 5 | 0/5 | 未开始 |
| M4 功能残缺补全 | P2 | 6 | 0/6 | 未开始 |
| M5 死监听器与事件对齐 | P2 | 2 | 0/2 | 未开始 |
| M6 文档对齐 | P2 | 3 | 0/3 | 未开始 |
| M7 健壮性 | P3 | 2 | 0/2 | 未开始 |

---

## M1 · 空壳与死按钮 [P0]

> 目标：用户触达的每个 workspace/顶栏/欢迎页/输入栏控件都有效，无空 `onClick`、无无说明的 `disabled`。

### M1-T1 · 修复设置面板 tab 路由错位（provider↔models 互换）
- [x] **任务**：经代码核实，审计前提不成立——`ModelsPanel.tsx` 本就含 API Key/BaseURL/类型/测试/同步/模型列表全功能（345-441 行），`provider` tab 打开它是**正确**的；`models` tab 打开 `WebSearchPanel`，侧栏标签「联网搜索」也相符。真实问题仅是孤儿 `ProviderPanel.tsx`（零引用死代码，功能已被 ModelsPanel 覆盖并超越）。删除孤儿组件；`settingsStore` 的 provider 字段保留（耦合在 load/syncToBackend 公共路径，删除风险高收益低）。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 9.97s`，tsc -b 无错）。
  - 代码核实：`provider` tab -> ModelsPanel 含 API Key/BaseURL（`ModelsPanel.tsx:345-373`）；`models` tab -> WebSearchPanel（标签「联网搜索」）。
  - `grep -rn "ProviderPanel" frontend/src` 无结果（已删除，无悬空引用）。
- [x] 完成：2026-07-24（commit 待提交）

### M1-T2 · BrowserView 接真实网页渲染或明确降级
- [ ] **任务**：`frontend/src/features/workspace/views/BrowserView.tsx:9-33` 三个按钮（刷新/地址栏/打开）全无 `onClick`，正文「原型阶段不渲染实际网页」。决策二选一：(a) 接 Tauri 的 webview/`shell` 插件或内嵌 iframe 实现真实导航；(b) 若短期内不做浏览器，改为明确的「该面板暂未规划」提示并移除三个假按钮，避免误导。**推荐 (b)** 作为 P0，把 (a) 列为 P3。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - `grep -n "onClick" frontend/src/features/workspace/views/BrowserView.tsx` 结果与设计一致（要么有真实 handler，要么按钮已移除）。
  - 面板内无「原型阶段不渲染实际网页」这类暗示即将实装但无计划的文案。
- [ ] 完成：____

### M1-T3 · ReviewView 接真实 diff 数据源或明确降级
- [ ] **任务**：`frontend/src/features/workspace/views/ReviewView.tsx:7-50` 硬编码 `MOCK_CHANGES` 假 diff。后端 `ToolCallDto.diff` 在 `events.rs:67-69` 标注「P5 file-edit diff support」恒为 `None`。决策：(a) 实现后端在 `edit_file`/`write_file` 工具执行时产出 diff 字段，ReviewView 聚合当前线程的 file_history 展示；(b) 改为「该面板暂未规划」并移除 mock。**推荐 (b)** 作为 P0，(a) 列为 P3。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - `grep -n "MOCK_CHANGES" frontend/src/features/workspace/views/ReviewView.tsx` 应无结果（mock 已移除）。
  - 面板无假数据展示。
- [ ] 完成：____

### M1-T4 · TopBar 菜单按钮接功能或移除
- [ ] **任务**：`frontend/src/features/topbar/TopBar.tsx:33` `<IconButton icon={MenuIcon} label="菜单" />` 无 `onClick`。决策：(a) 接一个实际菜单（如「新建对话/设置/关于」下拉）；(b) 移除该按钮。按现有侧栏已有这些入口，**推荐 (b) 移除**。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - `grep -n 'label="菜单"' frontend/src/features/topbar/TopBar.tsx` 应无结果或已带 `onClick`。
- [ ] 完成：____

### M1-T5 · WelcomePage 跑命令/搜网页 quick action 实装或移除
- [ ] **任务**：`frontend/src/features/chat/WelcomePage.tsx:23-24,160-176` 两个 quick action `prompt: ""` 且 `disabled`、`title="未实装"`。决策：(a) 实装：「跑命令」预填提示词引导 Agent 用 `run_command`；「搜网页」预填引导用 `web_search`；(b) 移除这两个占位项。**推荐 (a)**，成本极低（仅预填 prompt 文本）。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 启动应用，点「跑命令」/「搜网页」，输入框出现预填 prompt 且可发送。
  - `grep -n '未实装' frontend/src/features/chat/WelcomePage.tsx` 应无结果。
- [ ] 完成：____

### M1-T6 · ComposeBar 联网搜索开关实装或移除
- [ ] **任务**：`frontend/src/features/chat/ComposeBar.tsx:405` Globe icon `disabled`、label「联网搜索开关开发中...」。决策：(a) 实装：开关后给 `sendMessage` 注入系统提示让 Agent 优先用 `web_search`；(b) 移除按钮。需确认产品意图。**若选 (a)** 参考 `/brainstorm` slash 命令的注入模式（`slashCommands.ts`）。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 开关切换有视觉反馈；开启后发送消息，Agent 实际调用 `web_search`（看 tool card）。
  - `grep -n '开发中' frontend/src/features/chat/ComposeBar.tsx` 应无结果。
- [ ] 完成：____

### M1-T7 · SessionItem 收藏/置顶语义去重
- [ ] **任务**：`frontend/src/features/sidebar/SessionItem.tsx:98-105` 「收藏」与「置顶」都 toggle `isPinned`，后端无 `isStarred`。决策：(a) 合并为单一「置顶」入口；(b) 后端加 `is_starred` 字段区分。**推荐 (a)**（YAGNI）。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 右键会话，菜单只有一个「置顶」项（或两个有明确不同行为）。
  - `cd crates/app && cargo test` 通过。
- [ ] 完成：____

---

## M2 · 设置面板「开发中」项 [P1]

> 目标：消除所有 `<Pill>开发中...</Pill>` 死占位，要么实装要么明确「未规划」。

### M2-T1 · AboutPanel 四项处理
- [ ] **任务**：`frontend/src/features/settings/panels/AboutPanel.tsx:23,28,32,37` 的检查更新/项目主页/许可证/第三方依赖。决策：检查更新 -> P3 列「自动更新」整体（Demo 不承诺），改文案为「自动更新暂未规划」；项目主页 -> 用 `shell.open` 打开 GitHub 仓库 URL；许可证 -> 弹窗展示 `LICENSE` 内容或链接；第三方依赖 -> `cargo tree`/`npm ls` 生成或硬编码链接。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 点「项目主页」打开浏览器到仓库 URL；点「许可证」展示 MIT 文本。
  - `grep -n '开发中' frontend/src/features/settings/panels/AboutPanel.tsx` 应无结果。
- [ ] 完成：____

### M2-T2 · CapabilitiesPanel 处理
- [ ] **任务**：`frontend/src/features/settings/panels/CapabilitiesPanel.tsx:4-58` 整面板静态。自动升级 Pro -> 无 `NEEDS_PRO` 后端，改「未规划」；自动压缩控件 `disabled`（`CapabilitiesPanel.tsx:35`）-> 后端 `config.rs:748` 能持久化 compaction 配置且引擎 `compaction.rs` 已实装自动折叠，接通该 select 到 `setConfig`。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 改「保留最近 turn 数」select 后，`config.json` 的 `compaction` 字段更新；重启应用值保留。
  - `grep -n '开发中' frontend/src/features/settings/panels/CapabilitiesPanel.tsx` 应无结果。
- [ ] 完成：____

### M2-T3 · GeneralPanel 界面语言/对话字号 + UI 偏好持久化
- [ ] **任务**：`GeneralPanel.tsx:43-51` 语言/字号死 Pill。语言 -> 评估 i18n 成本，若不做则文案改「多语言规划中」；字号 -> 接 `uiStore` 字号控制（CSS 变量或 Tailwind class）。另修：`enterToSend`/`autoScroll`/`collapseReasoning` 调 `setConfig` 但 `config.rs:722-756` 不读 `ui` 字段 -> 要么后端读 `ui` 持久化，要么前端注释说明仅本地。注意 `uiStore` 已有独立 `autoScroll`，去重。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 改字号，界面字号实际变化；改 enterToSend，回车行为变化。
  - 重启应用，字号/enterToSend 保留（若选了持久化路径）。
  - `grep -n '开发中' frontend/src/features/settings/panels/GeneralPanel.tsx` 应无结果。
- [ ] 完成：____

### M2-T4 · PermissionsPanel 默认模式/审批超时
- [ ] **任务**：`PermissionsPanel.tsx:54-66` 默认模式 select `disabled` -> 接 `setConfig` 持久化 `permissionMode`（`config.rs` 已支持），作为新会话默认；`PermissionsPanel.tsx:140-145` 审批超时死 Pill 且文案「60秒」与后端 `gate_impl.rs:23 GATE_TIMEOUT=300s` 不符 -> 要么接配置，要么改文案为真实值并说明不可配。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 改默认模式，`config.json` `permissionMode` 更新；新建会话沿用该模式。
  - 审批超时文案与后端实际超时一致。
  - `grep -n '开发中' frontend/src/features/settings/panels/PermissionsPanel.tsx` 应无结果。
- [ ] 完成：____

### M2-T5 · DeveloperPanel 日志级别/prompt dump/数据库路径
- [ ] **任务**：`DeveloperPanel.tsx:118-159` 三项死 Pill。日志级别 -> `RUST_LOG` 启动时读（`main.rs:111`），运行时切换需重启或接 tracing 重载，评估成本；prompt dump -> 实装一个导出当前线程完整 system prompt 的命令；数据库路径 -> 用 `shell.open` 打开 `state.db` 所在目录。另修 `DeveloperPanel.tsx:130-131` 对 `exportDiagnostics` 的错误描述（实际返回 usage/store 计数，非日志）。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 点「数据库路径」打开数据目录；点 prompt dump 导出文件。
  - `grep -n '开发中' frontend/src/features/settings/panels/DeveloperPanel.tsx` 应无结果。
- [ ] 完成：____

### M2-T6 · BillingPanel 预算上限
- [ ] **任务**：`BillingPanel.tsx:138-145` 预算上限死 Pill，后端 `stats.rs:72-73` budget 字段恒 `None`。决策：(a) 实装预算（config 存 `budget_limit_usd`，引擎每轮检查累计 cost，超限 emit `status:budget_warning`）；(b) 改「预算功能规划中」并移除死 Pill。**推荐 (b)** 作为 P1（实装列为 P2 的 M4-T1）。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - `grep -n '开发中\|规划中' frontend/src/features/settings/panels/BillingPanel.tsx` 结果与决策一致。
- [ ] 完成：____

### M2-T7 · ShortcutsPanel 定位
- [ ] **任务**：`ShortcutsPanel.tsx:3-29` 整面板纯静态参考列表。决策：保留为「快捷键参考」（非交互），改文案明确这是参考而非可配置；并核实列出的快捷键（如 `Ctrl+Shift+O`）在 `App.tsx` 真有注册。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 面板文案明确「参考」性质。
  - 列出的每个快捷键在 `frontend/src/app/App.tsx` 能 grep 到对应监听。
- [ ] 完成：____

---

## M3 · 孤儿命令接线 [P1]

> 目标：消除「已实现已注册但零调用」的孤儿命令，要么接 UI 要么删除。

### M3-T1 · export_thread 接 UI
- [ ] **任务**：`crates/app/src/commands/threads.rs:362` `export_thread`（返回 markdown）已注册但无 UI。在 `SessionItem.tsx` 右键菜单加「导出对话」，调 `agentClient.exportThread`，用 `save` 对话框落盘或写入剪贴板。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过；`cd crates/app && cargo build` 通过。
  - 右键会话 -> 导出 -> 生成 .md 文件，内容含完整消息历史。
  - `grep -rn "exportThread" frontend/src/features` 有调用点。
- [ ] 完成：____

### M3-T2 · rewind 接可见按钮
- [ ] **任务**：`rewindThread` 后端已实现，`chatStore.rewind` action 存在（`chatStore.ts:748`）但无组件调用。在 `UserMessage.tsx` 加 rewind 按钮（需 `message.seq`），或激活 `MessageScrubber` 的 rewind 入口。
- [ ] **检验点**：
  - `cd frontend && npm run build` 通过。
  - 发一条消息后，用户消息上出现 rewind 按钮；点击后对话回滚到该消息之前，文件恢复。
  - `grep -rn "rewind(" frontend/src/features` 有调用点。
- [ ] 完成：____

### M3-T3 · list_rewind_points 接 UI 或删除
- [ ] **任务**：`crates/app/src/commands/rewind.rs:30` `list_rewind_points` 零调用。决策：(a) 在 ReviewView 或 rewind 入口旁展示可回滚点列表；(b) 删除命令并从 `generate_handler!` 移除。若 M1-T3 选了 ReviewView 降级，则**推荐 (b)**。
- [ ] **检验点**：
  - `cd crates/app && cargo build` 通过；`cd frontend && npm run build` 通过。
  - `grep -n "list_rewind_points\|listRewindPoints" crates/app/src/main.rs frontend/src/api/tauri/TauriAgentClient.ts` 结果与决策一致。
- [ ] 完成：____

### M3-T4 · cyclePermissionMode 接 ComposerModeSelector 或删除
- [ ] **任务**：`permissions.rs:99` `cycle_permission_mode` 零调用；`ComposerModeSelector.tsx:84-91` 实际用 `updateThread` 而非它。决策：(a) 改 ComposerModeSelector 用 `cyclePermissionMode`（若需要循环切换语义）；(b) 删除命令。**推荐 (b)**（`updateThread` 已够用）。
- [ ] **检验点**：
  - `cd crates/app && cargo build` 通过；`cd crates/app && cargo test` 通过。
  - `grep -n "cycle_permission_mode\|cyclePermissionMode" crates/app/src/main.rs frontend/src/api/` 结果与决策一致。
- [ ] 完成：____

### M3-T5 · get_permission_context 接 DeveloperPanel 或删除
- [ ] **任务**：`permissions.rs:72` `get_permission_context`（标注「调试用」）零调用。决策：(a) 在 DeveloperPanel 加调试视图展示当前权限上下文；(b) 删除。**推荐 (a)**（调试价值高，成本极低）。
- [ ] **检验点**：
  - `cd crates/app && cargo build` 通过；`cd frontend && npm run build` 通过。
  - DeveloperPanel 能展示当前线程权限规则/模式。
  - `grep -rn "getPermissionContext\|get_permission_context" frontend/src` 有调用点（或已删除）。
- [ ] 完成：____

---

## M4 · 功能残缺补全 [P2]

> 目标：让多供应商、搜索扩展、Hooks、权限规则等功能完整。P2 给条目，详细任务在认领时展开。

### M4-T1 · 多供应商定价（OpenAI/Anthropic 等）
- [ ] **条目**：`crates/core/src/pricing/openai.rs`、`anthropic.rs` 的 `pricing_for()` 恒 `None`。填入主流模型定价表（参考各厂商官方定价），使 `compute_cost` 对非 DeepSeek 模型也能算费用。参考 `pricing/deepseek.rs` 的表结构。
- [ ] **检验点**：`cd crates/core && cargo test` 通过；用 OpenAI/Anthropic 模型跑一轮，BillingPanel 显示非零 cost。
- [ ] 完成：____

### M4-T2 · 多供应商余额查询
- [ ] **条目**：`balance.rs:48` 非 DeepSeek `Ok(None)`。对有余额 API 的供应商（如 OpenAI billing、Anthropic）接通；无 API 的在 UI 显示「该供应商不支持余额查询」。
- [ ] **检验点**：配置 OpenAI provider，BillingPanel 余额区显示真实余额或明确「不支持」。
- [ ] 完成：____

### M4-T3 · Web 搜索 Exa/Serper/SerpAPI 接入
- [ ] **条目**：`tools/src/web/search.rs:25-65` dispatch 无这三家 arm；`config.rs` 模板 `implemented:false`。各加一个 `xxx_search` 函数 + dispatch arm + `config.rs` 改 `implemented:true`。
- [ ] **检验点**：配置 Exa key，`web_search` 工具用 Exa 返回真实结果；`cd crates/tools && cargo test` 通过。
- [ ] 完成：____

### M4-T4 · Hooks 未触发事件补全
- [ ] **条目**：`core/src/hooks.rs` 的 `Notification`/`InstructionsLoaded`/`ConfigChange`/`CwdChanged` 定义但无触发点。在对应业务处 emit（如 ConfigChange 在 `set_config` 后、CwdChanged 在线程 cwd 变更后）；或若决定不支持的，从枚举移除并更新文档。
- [ ] **检验点**：`cd crates/core && cargo test` 通过；配一个 `ConfigChange` hook，改配置后 hook 触发。
- [ ] 完成：____

### M4-T5 · Hooks 命令类型 Prompt/Agent/Http 支持
- [ ] **条目**：`hooks.rs:240-255` 仅 `Command` 执行，其余 log "unsupported"。实装 Prompt 注入、Agent 调用、Http 请求三种 hook 命令类型；或明确不支持并从配置 schema 移除。
- [ ] **检验点**：配一个 Http hook，触发后实际发出 HTTP 请求；`cargo test` 通过。
- [ ] 完成：____

### M4-T6 · 权限规则空臂与 rule_content
- [ ] **条目**：`core/src/permission/settings.rs:188` AddDirectories/RemoveDirectories/ReplaceRules 空臂；`tools/src/permission.rs` `rule_content` 恒 `None`。实装目录级/路径 glob 权限匹配，或移除未实装变体。
- [ ] **检验点**：`cargo test --workspace` 通过；配一条路径 glob allow 规则，匹配路径的 `write_file` 自动放行。
- [ ] 完成：____

### M4-T7 · SearchPalette 项目搜索
- [ ] **条目**：`SearchPalette.tsx:123` 占位符说「搜索对话/项目/技能」但无项目搜索。加项目名/路径搜索（`list_projects` 已有，前端过滤或后端加 `search_projects`）。
- [ ] **检验点**：`npm run build` 通过；搜项目名能命中并跳转。
- [ ] 完成：____

### M4-T8 · restart_mcp_server 尊重 name
- [ ] **条目**：`mcp.rs:94-101` `let _ = name;` 重连全部。改为只重连指定 server。
- [ ] **检验点**：`cargo test` 通过；McpPanel 点某 server「重连」仅该 server 状态变化。
- [ ] 完成：____

### M4-T9 · 预算上限实装（若 M2-T6 选 b）
- [ ] **条目**：`stats.rs` budget 字段恒 None。config 存 `budget_limit_usd`，引擎每轮累计 cost 检查，超限 emit `status:budget_warning`（接通 M5-T1）。
- [ ] **检验点**：设预算，跑对话累计超限后 UI 收到 budget_warning 提示。
- [ ] 完成：____

---

## M5 · 死监听器与事件对齐 [P2]

### M5-T1 · status:budget_warning 事件接通
- [ ] **条目**：`useTauriEvents.ts:47` 监听但后端从不 emit。要么接 M4-T9 的预算检查 emit，要么移除监听。依赖 M2-T6/M4-T9 决策。
- [ ] **检验点**：`grep -rn "budget_warning" crates/ frontend/src/` emit 与 listen 一致（都有或都无）。
- [ ] 完成：____

### M5-T2 · status:model_escalated 事件接通或移除
- [ ] **条目**：`useTauriEvents.ts:53` 监听但后端从不 emit。若不做模型自动升级（NEEDS_PRO），移除监听 + `status.ts` 条目 + `AgentClient.ts` 声明。
- [ ] **检验点**：`grep -rn "model_escalated\|ModelEscalated" crates/ frontend/src/` 一致。
- [ ] 完成：____

---

## M6 · 文档对齐 [P2]

### M6-T1 · README/audit 附件状态修正
- [ ] **条目**：`README.md:46`、`docs/DEMO_1_0_AUDIT.md:47` 把附件标「开发中」，实际代码完整可用（`ComposeBar.tsx:395` 已启用）。改为「可用」。
- [ ] **检验点**：两文档附件条目状态为「可用」。
- [ ] 完成：____

### M6-T2 · Brainstorm 入文档
- [ ] **条目**：`brainstorm.rs` ~1800 行完整多代理功能，README/audit 完全未提。在 README 特性矩阵加一行，audit 加到 demo-ready 路径。
- [ ] **检验点**：README 特性矩阵含 Brainstorm 条目。
- [ ] 完成：____

### M6-T3 · stale 注释清理
- [ ] **条目**：`crates/app/src/commands/stats.rs:7` 说 export_diagnostics 是 P5 占位（实际已实现）；`frontend/src/api/status.ts` 多处 stale 注释（如 setConfig「不持久化」实际已持久化）。修正或删除。
- [ ] **检验点**：`grep -n "P5\|placeholder\|不持久化" crates/app/src/commands/stats.rs frontend/src/api/status.ts` 无不符实际的注释。
- [ ] 完成：____

---

## M7 · 健壮性 [P3]

### M7-T1 · API key 缺失快速失败
- [ ] **条目**：`main.rs:128-135`、`config.rs:539` 在 API key 缺失时用字面量 `"placeholder"` 构造 `DeepSeekClient`，运行时才 401。改为启动时检测，缺失则进入「未配置」状态引导用户去设置，或构造失败时给明确错误。
- [ ] **检验点**：清空 API key 启动应用，得到明确的「未配置 API Key」引导而非运行时 401。
- [ ] 完成：____

### M7-T2 · ThreadCache capacity 校验
- [ ] **条目**：`core/src/thread.rs:160` `ThreadCache::new(0)` 会 panic。加 `capacity >= 1` 校验，配置错误时返回错误或用默认值。
- [ ] **检验点**：`cd crates/core && cargo test` 通过；构造 capacity=0 不 panic 而是合理处理。
- [ ] 完成：____

---

## 完成判定（Definition of Done · 全局）

全部 P0 + P1 任务勾选完成，且：
- [ ] 仓库内 `grep -rn '开发中' frontend/src/features` 无未处理结果。
- [ ] `grep -rn '未实装' frontend/src` 无结果。
- [ ] 无空 `onClick` 的 `IconButton`/`button`（除非有 `disabled` 且带说明）。
- [ ] 无「已注册但零调用」的 `#[tauri::command]`（除非标注调试用并已接调试面板）。
- [ ] `status:budget_warning`/`status:model_escalated` emit 与 listen 一致。
- [ ] README/audit 附件状态正确；Brainstorm 入文档。
- [ ] `cd crates/app && cargo test` + `cd frontend && npm run build` 全绿。

---

## 变更记录

| 日期 | 任务 | 操作者 | commit | 备注 |
|---|---|---|---|---|
| 2026-07-24 | — | 初始规划 | — | 基于 2026-07-24 四路审计产出 M1-M7 |
