# AGENTS.md

本文件是给 AI 协作助手的项目导航。开始任何工作前先读这里，再读 `planning/GOAL.md` 和 `planning/PLAN.md`。

## 项目概述

**Coco** 是一个 **Tauri 2 + React 18 + Rust** 桌面 AI 编码 Agent 客户端（Windows 优先，MIT）。

- 前端：React 18 + TypeScript + Vite 6 + Zustand（状态 + 自研路由）+ Tailwind 3（暗色优先）+ Phosphor Icons + xterm.js + 增量 markdown。
- 后端：Rust 2021 workspace。
- 打包：仅 NSIS，currentUser 安装。
- 数据流：用户输入 -> `ComposeBar` -> `chatStore.sendMessage`（乐观回显）-> `invoke("send_message")` -> 后端 `AgentEngine` agent loop（流式 SSE + 工具调用 + 权限判定）-> Tauri 事件 -> `chatStore` reducer -> `MessageList` -> `AssistantMessage`。

## Crate 布局

后端是 Rust workspace，含 8 个 crate：

| Crate | 职责 |
| --- | --- |
| `crates/app` | Tauri 桌面应用、IPC 命令、打包配置、事件装配 |
| `crates/core` | Agent 引擎、权限、记忆、上下文处理、Hooks |
| `crates/client` | 模型 API 客户端 |
| `crates/tools` | 文件、Shell、Web Search、Web Fetch 等工具 |
| `crates/state` | SQLite 本地状态（threads/projects/messages/usage/checkpoints） |
| `crates/tokenizer` | Token 估算和上下文预算 |
| `crates/mcp` | MCP 服务器管理和桥接 |
| `crates/skill` | Skill 发现与加载 |

外加 `frontend/`（React / TypeScript 前端）和 `docs/`（对外文档）。

命名惯例：crate 包名带 `deepseek-*` 前缀（引擎遗产），产品/二进制名是 `coco`。

## 关键约定

### IPC 契约

- Rust DTO 一律 `#[serde(rename_all = "camelCase")]`，TS 侧字段用 camelCase。
- `Option<T>` 字段在 JSON 中**显式 `null`**，不用 `skip_serializing_if`。
- TS 侧唯一类型真相源是 `frontend/src/api/contracts.ts`；前端接口声明在 `AgentClient.ts`。
- 新增/改 DTO 必须同时改 `crates/app/src/dto.rs` 和 `contracts.ts`；新增事件要在 `crates/app/src/events.rs` 加 shape 测试。
- 新增 `#[tauri::command]` 必须注册进 `crates/app/src/main.rs` 的 `generate_handler!`，并在 `TauriAgentClient.ts` 加映射、`AgentClient.ts` 加接口声明、`MockAgentClient.ts` 加 mock。

### 契约状态

- 新端点在 `frontend/src/api/status.ts` 用 `CONTRACT_STATUS` 标 `connected` / `mock` / `wip`，且必须真实——不要全标 `connected` 掩盖问题。

### Rust 约束

- `crates/state` 保持 `#![deny(unsafe_code, clippy::unwrap_used)]` 与 `#![warn(missing_docs)]`。
- 热路径避免 `unwrap()` / `expect()`；错误用 `Result<T, String>` 经 `.map_err(|e| e.to_string())`。

### 前端约束

- 组件遵循 feature-folder；状态进对应 Zustand store；引用稳定更新（`upsertMessage` 模式）；`React.memo` 友好；暗色优先。
- 颜色用 Tailwind 主题 token（如 `text-warning`、`bg-elevated`、`border-border-subtle`），不要硬编码颜色。

## 开发工作流

启动开发（两个进程）：

```bash
# 前端 Vite dev
cd frontend && npm install && npm run dev          # -> http://localhost:5180

# 桌面端（真后端，Tauri 窗口）
cd crates/app && cargo tauri dev
```

Windows 上也可用 `scripts/dev.bat` 一键启动。

## 测试与校验

| 用途 | 命令 |
| --- | --- |
| Rust 单测/集成测试（全 workspace） | `cargo test --workspace --lib --tests` |
| Rust 编译 | `cd crates/app && cargo build` |
| Rust IPC shape 测试 | `cd crates/app && cargo test` |
| 前端类型检查 | `cd frontend && npm run build`（内含 `tsc -b`） |
| 端到端 | `cd frontend && node e2e/run-e2e.mjs`（Playwright 自定义 harness） |
| 发布构建 | `cd crates/app && cargo tauri build`（产物在 `target/release/bundle/nsis/`） |

> Windows 上跳过 doctests（`--lib --tests` 已排除 doctests，避免路径/编码相关问题）。

## 规划文档

| 文档 | 路径 | 用途 |
| --- | --- | --- |
| 长期 AI 协作提示词 | `planning/GOAL.md` | 长期 AI 协作开发系统提示词，每轮开工连同 PLAN.md 一起喂给 AI |
| 任务清单 | `planning/PLAN.md` | 可勾选的模块/任务/检验点清单，跟踪补全进度 |

> 备注：`docs/*` 被 `.gitignore` 忽略，仅保留 `DEMO_1_0_AUDIT.md` 与 `assets/`；规划文档放 `planning/`。`docs/DEMO_1_0_AUDIT.md` 是 2026-06-04 初始审计快照，部分条目已过时，最新状态以 `planning/PLAN.md` 为准。
