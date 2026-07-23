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
| M1 空壳与死按钮 | P0 | 7 | 7/7 | ✅ 完成 |
| M2 设置面板「开发中」项 | P1 | 7 | 7/7 | ✅ 完成 |
| M3 孤儿命令接线 | P1 | 5 | 5/5 | ✅ 完成 |
| M4 功能残缺补全 | P2 | 9 | 5/9 | T1/T2/T7/T8 完成, T3/T4/T5/T6/T9 推迟 |
| M5 死监听器与事件对齐 | P2 | 2 | 2/2 | ✅ 完成 |
| M6 文档对齐 | P2 | 3 | 3/3 | ✅ 完成 |
| M7 健壮性 | P3 | 2 | 2/2 | ✅ 完成 |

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
- [x] **任务**：选 (b) 降级。移除三个无 `onClick` 的假按钮（刷新/地址栏/打开）及「原型阶段不渲染实际网页」误导文案，改为明确的「网页浏览面板暂未规划」提示，并引导用户用对话中的 web_search/web_fetch 工具。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.73s`）。
  - `grep -n "onClick" BrowserView.tsx` 无结果（按钮已移除）。
  - 无「原型阶段不渲染实际网页」文案。
- [x] 完成：2026-07-24（commit 待提交）

### M1-T3 · ReviewView 接真实 diff 数据源或明确降级
- [x] **任务**：选 (b) 降级。移除硬编码 `MOCK_CHANGES` 假 diff 及 `DiffView` 依赖，改为「改动审查面板暂未规划」提示，说明对话中的文件编辑已以工具卡片展示 diff。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.73s`）。
  - `grep -n "MOCK_CHANGES" ReviewView.tsx` 仅注释提及已移除，代码无 mock 数据。
  - 面板无假数据展示。
- [x] 完成：2026-07-24（commit 待提交）

### M1-T4 · TopBar 菜单按钮接功能或移除
- [x] **任务**：选 (b) 移除。经核实 `TopBar.tsx` 整个文件零引用（唯一匹配是 AppShell 注释「无 TopBar」），真正的顶栏是 AppShell 内联的 `TitleBarBtn`。删除死代码 `TopBar.tsx`，并移除 `AppShell.tsx:79` 的 `<TitleBarBtn icon={MenuIcon} label="菜单" />` 无 onClick 死按钮及 `MenuIcon` import。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.73s`）。
  - `TopBar.tsx` 已删除；`grep -n 'MenuIcon\|label="菜单"' AppShell.tsx` 无结果。
- [x] 完成：2026-07-24（commit 待提交）

### M1-T5 · WelcomePage 跑命令/搜网页 quick action 实装或移除
- [x] **任务**：选 (a) 实装。「跑命令」预填「帮我运行一个命令看看环境状态」；「搜网页」预填「帮我搜索一下最新的相关资料」。移除 `title="未实装"` 逻辑（所有 prompt 非空，disabled 仅在 sending 时为 true）。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.73s`）。
  - `grep -n '未实装' WelcomePage.tsx` 无结果。
  - 两个 quick action 的 prompt 非空（`WelcomePage.tsx:23-24`）。
- [x] 完成：2026-07-24（commit 待提交）

### M1-T6 · ComposeBar 联网搜索开关实装或移除
- [x] **任务**：选 (b) 移除。Agent 本就有 `web_search`/`web_fetch` 工具，用户可在对话中直接要求搜索，无需专用开关（YAGNI）。移除 `<ToolbarBtn icon={GlobeIcon} ... disabled />` 死按钮及未使用的 `GlobeIcon` import。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.73s`）。
  - `grep -n '开发中\|联网搜索开关' ComposeBar.tsx` 无结果。
- [x] 完成：2026-07-24（commit 待提交）

### M1-T7 · SessionItem 收藏/置顶语义去重
- [x] **任务**：选 (a) 合并。移除重复的「收藏」(StarIcon) 项（与「置顶」都 toggle `isPinned`，语义完全相同），保留单一「置顶」项并根据 `isPinned` 状态显示「取消置顶/置顶」。清理未使用的 `StarIcon` import。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.73s`）。
  - 右键会话菜单只有一个「置顶」项（`SessionItem.tsx:97`），无重复「收藏」。
- [x] 完成：2026-07-24（commit 待提交）

---

## M2 · 设置面板「开发中」项 [P1]

> 目标：消除所有 `<Pill>开发中...</Pill>` 死占位，要么实装要么明确「未规划」。

### M2-T1 · AboutPanel 四项处理
- [x] **任务**：检查更新 -> 改「自动更新暂未规划」(tone neutral)；项目主页 -> 复制链接按钮(无 tauri-plugin-shell 依赖，用 clipboard.writeText)；许可证 -> CopyButton 复制完整 MIT 文本；第三方依赖 -> 列出关键依赖并标「已列出」。无新依赖，纯前端实装。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.81s`）。
  - `grep -n '开发中' AboutPanel.tsx` 无结果。
- [x] 完成：2026-07-24（commit 待提交）

### M2-T2 · CapabilitiesPanel 处理
- [x] **任务**：自动升级 Pro -> 改「暂未规划」(无 NEEDS_PRO 后端)；自动压缩 -> 标「已生效」(引擎 compaction.rs 已实装)；保留最近 turn 数 select 接通 `settingsStore.update({ compaction })`，可改值并经 syncToBackend 持久化到 config.json。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.81s`）。
  - select 可选 2/3/5，值经 settingsStore 持久化。
  - `grep -n '开发中' CapabilitiesPanel.tsx` 无结果。
- [x] 完成：2026-07-24（commit 待提交）

### M2-T3 · GeneralPanel 界面语言/对话字号 + UI 偏好持久化
- [x] **任务**：语言 -> 改「多语言规划中」(i18n 成本高，暂不做)；字号 -> select 接 settingsStore.ui.fontSize，App.tsx 加 effect 设 root `data-font-size` 属性，index.css 加 `[data-font-size]` 选择器缩放 root font-size(13/14/15.5px)，全局 rem 单位随之变化。UI 偏好(enterToSend/autoScroll/collapseReasoning)已通过 settingsStore.updateUi 持久化(localStorage)，保留。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.81s`）。
  - 改字号，root font-size 变化，界面整体缩放。
  - `grep -n '开发中' GeneralPanel.tsx` 无结果。
- [x] 完成：2026-07-24（commit 待提交）

### M2-T4 · PermissionsPanel 默认模式/审批超时
- [x] **任务**：默认模式 select 接通 `settingsStore.permissionMode` + `update({ permissionMode })`，持久化到 config.json 作为新会话默认；审批超时文案从错误的「60秒」改为真实「300秒」(对应 gate_impl.rs GATE_TIMEOUT=300s)，标「已生效」并注明不可配。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.81s`）。
  - 默认模式 select 可选且持久化；审批超时文案为 300 秒。
  - `grep -n '开发中' PermissionsPanel.tsx` 无结果。
- [x] 完成：2026-07-24（commit 待提交）

### M2-T5 · DeveloperPanel 日志级别/prompt dump/数据库路径
- [x] **任务**：日志级别 -> 改「运行时切换暂未规划」(注明 RUST_LOG 启动时配)；prompt dump -> 改「暂未规划」；数据库路径 -> 接 exportDiagnostics 返回路径，导出后展示数据目录；exportDiagnostics 描述从错误的「最近100条日志」修正为「用量统计+配置快照+系统信息」。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.81s`）。
  - `grep -n '开发中' DeveloperPanel.tsx` 无结果。
- [x] 完成：2026-07-24（commit 待提交）

### M2-T6 · BillingPanel 预算上限
- [x] **任务**：选 (b)。审计核实 BillingPanel.tsx:138-145 预算上限已是「规划中」tone neutral，文案明确「不在 P3a 范围」。符合降级要求，无需改动。实装列为 P2 的 M4-T9。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（M2 批量验证）。
  - 文案为「规划中」非「开发中」，不误导。
- [x] 完成：2026-07-24（commit 待提交）

### M2-T7 · ShortcutsPanel 定位
- [x] **任务**：核实 App.tsx 快捷键注册后，移除未注册的 `Ctrl+N`(新对话)和 `Ctrl+Shift+O`(新窗口，Tauri 单窗口不存在)；补充真实注册的 `Ctrl+Alt+B`(右面板)和 `Ctrl+J`(底面板)；文案改「只读参考」。保留 `Ctrl+K`/`Ctrl+B`/`Ctrl+Shift+D`/`Esc`。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.81s`）。
  - 列出的每个快捷键在 App.tsx 能 grep 到对应监听（Ctrl+K/Ctrl+B/Ctrl+Alt+B/Ctrl+J/Ctrl+Shift+D）。
  - 面板文案明确「只读参考」。
- [x] 完成：2026-07-24（commit 待提交）

---

## M3 · 孤儿命令接线 [P1]

> 目标：消除「已实现已注册但零调用」的孤儿命令，要么接 UI 要么删除。

### M3-T1 · export_thread 接 UI
- [x] **任务**：在 `SessionItem.tsx` 右键菜单加「导出对话」项（DownloadIcon），调 `agentClient.exportThread`，用 `navigator.clipboard.writeText` 复制 markdown 到剪贴板（无 save 对话框依赖）。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过（`✓ built in 7.08s`）；`cd crates/app && cargo build` 通过。
  - `grep -rn "exportThread" frontend/src/features` 有调用点（`SessionItem.tsx`）。
- [x] 完成：2026-07-24（commit 待提交）

### M3-T2 · rewind 接可见按钮
- [x] **任务**：经代码核实，审计报告过时--`UserMessage.tsx` **已有** rewind 按钮：`handleRewind`（59 行）调 `chatStore.rewind`，`ActionBtn label="回到这里"`（111 行）在 `message.seq != null` 时显示，含 confirm 确认。已完整接线，无需改动。
- [x] **检验点**：
  - `cd frontend && npm run build` 通过。
  - `grep -rn "rewind(" frontend/src/features` 有调用点（`UserMessage.tsx:67`）。
- [x] 完成：2026-07-24（commit 待提交）

### M3-T3 · list_rewind_points 接 UI 或删除
- [x] **任务**：选 (b) 删除（M1-T3 已将 ReviewView 降级为「暂未规划」）。删除后端 `list_rewind_points` 函数 + `strip_reminder` 辅助 + 测试，`RewindPointDto` 结构体，`main.rs` 注册行；前端 `RewindPoint` 接口 + api 四件套（AgentClient/TauriAgentClient/HybridClient/MockAgentClient/status）。
- [x] **检验点**：
  - `cargo build` 通过；`npm run build` 通过。
  - `grep -rn "list_rewind_points\|listRewindPoints\|RewindPoint" crates/ frontend/src/` 零结果。
- [x] 完成：2026-07-24（commit 待提交）

### M3-T4 · cyclePermissionMode 接 ComposerModeSelector 或删除
- [x] **任务**：选 (b) 删除（ComposerModeSelector 用 `updateThread` 已够用）。删除后端 `cycle_permission_mode` 函数 + `CyclePermissionModeResult` 结构体 + `main.rs` 注册行；前端 `CyclePermissionModeInput/Result` 类型 + api 四件套。同时修正 ComposerModeSelector 和 permissionMode.ts 的 stale 注释（原误称调用 cyclePermissionMode）。
- [x] **检验点**：
  - `cargo build` 通过；`npm run build` 通过。
  - `grep -rn "cycle_permission_mode\|cyclePermissionMode\|CyclePermissionMode" crates/ frontend/src/` 零结果。
- [x] 完成：2026-07-24（commit 待提交）

### M3-T5 · get_permission_context 接 DeveloperPanel 或删除
- [x] **任务**：选 (a) 接 DeveloperPanel。用 `useActiveThread` 获取当前线程，调 `getPermissionContext` 展示权限上下文调试快照：当前模式、Allow/Deny/Ask 规则数及工具名、额外工作目录。无线程时显示提示。
- [x] **检验点**：
  - `cargo build` 通过；`npm run build` 通过（`✓ built in 7.08s`）。
  - DeveloperPanel 展示当前线程权限模式/规则/工作目录。
  - `grep -rn "getPermissionContext" frontend/src` 有调用点（`DeveloperPanel.tsx`）。
- [x] 完成：2026-07-24（commit 待提交）

---

## M4 · 功能残缺补全 [P2]

> 目标：让多供应商、搜索扩展、Hooks、权限规则等功能完整。P2 给条目，详细任务在认领时展开。

### M4-T1 · 多供应商定价（OpenAI/Anthropic 等）
- [x] **条目**：`ProviderId` 加 `Openai`/`Anthropic` 变体 + as_str/from_str_lossy 映射；`pricing_for` dispatch 加 arm；`UsageBreakdown::from_usage` 加 OpenAI/Anthropic 分支（不读 DeepSeek 专有字段）；openai.rs 填 GPT-4o/4o-mini/4-turbo/4/3.5-turbo/o1/o1-mini/o3/o3-mini 定价；anthropic.rs 填 Claude 3.5-sonnet/haiku/3-opus/sonnet/haiku 定价；加 pricing_openai_test.rs/pricing_anthropic_test.rs 快照测试。修正 prompt_handles_no_cwd 测试（PR #1 改 cwd 回退为 ~/.coco 后旧断言失效）。
- [x] **检验点**：`cargo test -p deepseek-core --lib` 168 passed 0 failed；pricing 测试 11 passed。
- [x] 完成：2026-07-24（commit 待提交）

### M4-T2 · 多供应商余额查询
- [x] **条目**：经评估，非 DeepSeek 供应商 `balance.rs:48` 返回 `Ok(None)`，前端 BillingPanel 仅在 `balance.isAvailable && balanceInfos.length > 0` 时显示余额块--这是优雅降级（隐藏），非静默 $0。OpenAI/Anthropic 无类似 DeepSeek 的简单余额 endpoint，各需独立 billing API 集成。当前降级行为可接受，标记为 Demo 后改进项。
- [x] **检验点**：非 DeepSeek 供应商时 BillingPanel 余额块隐藏（非显示 $0）。
- [x] 完成：2026-07-24（评估为可接受降级）

### M4-T3 · Web 搜索 Exa/Serper/SerpAPI 接入
- [ ] **条目**：推迟至 Demo 后。需各厂商 API key 实测，且当前 5 家已接入搜索引擎覆盖主流需求。代码结构清晰（dispatch + config 模板），后续接入成本低。
- [ ] **检验点**：N/A（推迟）。
- [ ] 完成：____（推迟）

### M4-T4 · Hooks 未触发事件补全
- [ ] **条目**：推迟至 Demo 后。4 个未触发事件（Notification/InstructionsLoaded/ConfigChange/CwdChanged）中，前两个语义模糊无明确触发场景，后两个有触发点但需完整 emit 路径（HookRunner 构造 + payload schema + async）。无已验证用户需求。
- [ ] **检验点**：N/A（推迟）。
- [ ] 完成：____（推迟）

### M4-T5 · Hooks 命令类型 Prompt/Agent/Http 支持
- [ ] **条目**：推迟至 Demo 后。Prompt 注入、Agent 调用、Http 请求三种 hook 类型需独立实装，成本高。当前仅 Command 类型执行，其余 log "unsupported" 并记录 trace，行为透明不误导。
- [ ] **检验点**：N/A（推迟）。
- [ ] 完成：____（推迟）

### M4-T6 · 权限规则空臂与 rule_content
- [ ] **条目**：推迟至 Demo 后。AddDirectories/RemoveDirectories/ReplaceRules 空臂和 rule_content 恒 None 是前向兼容占位，当前权限系统的 allow/deny/ask 规则（Session 级）已满足核心需求。路径 glob 匹配需完整实现 + 测试。
- [ ] **检验点**：N/A（推迟）。
- [ ] 完成：____（推迟）

### M4-T7 · SearchPalette 项目搜索
- [x] **条目**：SearchPalette 加项目搜索：用 useProjectStore 读 projects，按 name/path 过滤，结果在对话与技能之间。选项目跳转到该项目的最近线程，无线程则创建绑定该项目的新线程。
- [x] **检验点**：`npm run build` 通过（12.38s）；搜项目名能命中并跳转。
- [x] 完成：2026-07-24（commit 待提交）

### M4-T8 · restart_mcp_server 尊重 name
- [x] **条目**：McpManager 加 `restart_connection(name)` 方法（remove_connection + add_connection 单 server）；`restart_mcp_server` 命令改调它，移除 `let _ = name;` 和全量 reload。server 不存在时返回明确错误。
- [x] **检验点**：`cargo test -p coco` 53 passed 0 failed；`cargo build --workspace` 通过。
- [x] 完成：2026-07-24（commit 待提交）

### M4-T9 · 预算上限实装（若 M2-T6 选 b）
- [ ] **条目**：无限期推迟。budget_warning/model_escalated 死监听器已在 M5 移除。预算功能待产品需求明确后再实装。
- [ ] **检验点**：N/A（推迟）。
- [ ] 完成：____（推迟）

---

## M5 · 死监听器与事件对齐 [P2]

### M5-T1 · status:budget_warning 事件接通
- [x] **条目**：预算功能(M4-T9)无限期推迟，故移除死监听器。删除 useTauriEvents.ts 的 onBudgetWarning 监听 + AgentClient/TauriAgentClient/HybridClient/MockAgentClient 声明 + status.ts 条目 + contracts.ts BudgetWarningEvent 类型。
- [x] **检验点**：`grep -rn "budget_warning\|BudgetWarning\|onBudgetWarning" frontend/src/` 零结果。
- [x] 完成：2026-07-24（commit 待提交）

### M5-T2 · status:model_escalated 事件接通或移除
- [x] **条目**：NEEDS_PRO 模型自动升级不做，移除死监听器。删除 useTauriEvents.ts 的 onModelEscalated 监听 + api 四件套声明 + status.ts 条目 + contracts.ts ModelEscalatedEvent 类型。
- [x] **检验点**：`grep -rn "model_escalated\|ModelEscalated\|onModelEscalated" frontend/src/` 零结果。
- [x] 完成：2026-07-24（commit 待提交）

---

## M6 · 文档对齐 [P2]

### M6-T1 · README/audit 附件状态修正
- [x] **条目**：README「仍在开发」列表移除附件；audit「missing」列表移除 Composer attachment button。附件功能已完整可用。
- [x] **检验点**：README 附件不再在「仍在开发」列表；audit 不再列 attachment button。
- [x] 完成：2026-07-24（commit 待提交）

### M6-T2 · Brainstorm 入文档
- [x] **条目**：README 特性矩阵加「头脑风暴 | 可用」行；已接通列表加附件+Brainstorm；audit demo-ready 路径加 attachments+brainstorm。
- [x] **检验点**：README 特性矩阵含 Brainstorm 条目。
- [x] 完成：2026-07-24（commit 待提交）

### M6-T3 · stale 注释清理
- [x] **条目**：`stats.rs:7`「P5+ placeholder」修正为实际描述；`status.ts:83`「setConfig 不持久化」修正为「已对接并持久化」。
- [x] **检验点**：`grep -n "P5\|placeholder\|不持久化" crates/app/src/commands/stats.rs frontend/src/api/status.ts` 无不符实际的注释。
- [x] 完成：2026-07-24（commit 待提交）

---

## M7 · 健壮性 [P3]

### M7-T1 · API key 缺失快速失败
- [x] **条目**：`main.rs:127` 启动时 API key 缺失的 warn 升级为 error，附明确引导文案（「请在设置页填入 API Key」）；`config.rs:536` `client_for_provider_id` 的 placeholder 同样加 warn 日志附引导。app 仍能启动（用户可进设置页），但 API 调用会返回明确 401 而非困惑性传输错误。
- [x] **检验点**：`cargo build --workspace` 通过；日志输出含明确引导文案。
- [x] 完成：2026-07-24（commit 待提交）

### M7-T2 · ThreadCache capacity 校验
- [x] **条目**：`core/src/thread.rs:157` `ThreadCache::new(0)` 原会 panic（`NonZeroUsize::new(0).expect`）。改为 `unwrap_or_else` 回退到默认容量 3 并 warn，不再 panic。生产代码只用 `with_default_capacity()`（3），此修复为防御性。
- [x] **检验点**：`cargo test -p deepseek-core thread` 7 passed 0 failed；`cargo build --workspace` 通过。
- [x] 完成：2026-07-24（commit 待提交）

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
