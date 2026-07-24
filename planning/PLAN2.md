# Coco 代码 Agent 完整度 · 计划 (PLAN2)

## G1 · 编辑前 diff 预览审批 [P0]

### G1-T1 · edit_file/write_file 产出结构化 diff
- [x] 后端 engine.rs 加 `ToolDiffData` 结构体 + `build_tool_diff()` 从 tool args 构造 diff; `EngineEvent::ToolCallUpdate` 加 `diff` 字段; Success 时填充; events.rs 映射到 `ToolDiffDto`; 前端 chatStore 已有 diff 映射到 ToolSegment + ToolRow 已渲染 DiffView.
- [x] 检验: `cargo build --workspace` 通过; `cargo test -p deepseek-core --lib` 168 passed; `cargo test -p coco` 通过.

### G1-T2 · ApprovalPanel 展示 diff 预览
- [x] 前端 ApprovalPanel 对 edit_file(从 old_string/new_string) 和 write_file(从 content) 提取 diff, 用 DiffView 在审批按钮下方展示预览.
- [x] 检验: `npm run build` 通过 (6.43s).

## G2 · @file 提及 [P0]

### G2-T1 · @file autocomplete
- [x] ComposeBar 输入 `@` 触发文件列表(debounce 200ms, fsListDirectory 过滤), ↑↓导航, Tab/Enter 选中, 选中后读文件内容内联展开为 `<file_content path="...">` 块.
- [x] 检验: `npm run build` 通过.

## G3 · 重发按钮接线 [P0]

### G3-T1 · UserMessage 重发
- [x] UserMessage "重发"按钮接 handleResend: rewind 到该消息(删除它及后续) + 重新发送原始文本.
- [x] 检验: `npm run build` 通过.

## G4 · Git 状态工具 [P1]

### G4-T1 · git_status 工具
- [x] 新增 git.rs: GitStatusTool 运行 `git status --porcelain=v2 --branch`, 解析为结构化摘要(branch/ahead/behind/staged/modified/untracked). read-only + parallel-safe. 注册为第 14 个工具.
- [x] 检验: `cargo test -p deepseek-tools` 206 passed; specs 测试更新为 14.

## 进度
| 目标 | 优先级 | 任务数 | 完成 |
|---|---|---|---|
| G1 diff预览 | P0 | 2 | 2/2 ✅ |
| G2 @file | P0 | 1 | 1/1 ✅ |
| G3 重发 | P0 | 1 | 1/1 ✅ |
| G4 git工具 | P1 | 1 | 1/1 ✅ |
