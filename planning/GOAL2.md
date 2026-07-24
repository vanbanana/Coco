# Coco 代码 Agent 完整度提升 · 目标 (GOAL2)

> 基于 2026-07-24 主流代码 agent (Claude Code / Cursor / Cline) 对比审计制定。
> 配套 `planning/PLAN2.md`。

## 现状

Coco 作为代码 agent 已有:13 工具(含并行执行)、9步权限系统、子代理(explore/plan/general-purpose 并行)、压缩(cache-aligned)、MCP、Skills、rewind、ask_user_question、shell graceful kill。

## 关键差距(对比主流)

| # | 差距 | 对标 | Coco 现状 | 优先级 |
|---|---|---|---|---|
| G1 | 编辑前 diff 预览审批 | Cline/Cursor 核心 | diff 字段恒 None(GAP-DIFF-001),后端有 format_edit_diff 但未接通 | P0 |
| G2 | @file 提及 | Cursor/Cline | 仅附件路径,无 `@` autocomplete 内联展开 | P0 |
| G3 | 重发按钮未接线 | 基础 | UserMessage 有"重发"按钮无 onClick | P0 |
| G4 | Git 状态工具 | Claude Code | 仅 run_command,无结构化 git_status/diff | P1 |
| G5 | 对话分叉 | ChatGPT/Cursor | 仅 rewind,无 fork | P1 |
| G6 | 测试/lint 工具 | Cursor | 仅 run_command | P2 |

## 本次目标

完成 G1-G4(diff 预览 + @file + 重发 + git 工具),使 Coco 接近 Cline 级别的核心编码体验。G5-G6 列为后续。
