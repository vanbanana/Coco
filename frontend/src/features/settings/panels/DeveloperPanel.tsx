import { useEffect, useState } from "react";
import { PanelTitle, Section, Row } from "./_shared";
import { Button } from "@/shared/ui/Button";
import { Pill } from "@/shared/ui/Pill";
import {
  DownloadIcon,
  BugIcon,
  ExternalLinkIcon,
  RefreshIcon,
} from "@/shared/icons/set";
import { useUiStore } from "@/stores/uiStore";
import { useActiveThread } from "@/stores/chatStore";
import {
  agentClient,
  apiMode,
  computeContractStats,
  devtools,
  type ToolPermissionContextDto,
} from "@/api";
import { cn } from "@/shared/lib/cn";

/**
 * 开发者设置 — 集中放置所有 dev 专用控件.
 *
 * 顶栏不再放 IPC% / Bug 入口,这些 dev 工具都通过这里访问,
 * 普通用户看不到也不会被打扰. 快捷键 Ctrl+Shift+D 仍保留.
 */
export function DeveloperPanel() {
  const stats = computeContractStats();
  const toggleDevtools = useUiStore((s) => s.toggleDevtools);
  const [diagnosticsPath, setDiagnosticsPath] = useState<string | null>(null);
  const [diagnosticsError, setDiagnosticsError] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const ready = stats.byStatus.connected + stats.byStatus.verified;
  const pct = (stats.pctConnected * 100).toFixed(0);

  // 权限上下文调试快照 (per-thread)
  const thread = useActiveThread();
  const [permCtx, setPermCtx] = useState<ToolPermissionContextDto | null>(null);
  const [permCtxError, setPermCtxError] = useState<string | null>(null);
  useEffect(() => {
    if (!thread) {
      setPermCtx(null);
      return;
    }
    setPermCtxError(null);
    void agentClient
      .getPermissionContext(thread.id)
      .then(setPermCtx)
      .catch((e) =>
        setPermCtxError(e instanceof Error ? e.message : String(e)),
      );
  }, [thread]);

  const tone =
    stats.pctConnected >= 0.8
      ? "success"
      : stats.pctConnected >= 0.4
        ? "warning"
      : "neutral";

  async function exportDiagnostics() {
    setExporting(true);
    setDiagnosticsPath(null);
    setDiagnosticsError(null);
    try {
      setDiagnosticsPath(await agentClient.exportDiagnostics());
    } catch (error) {
      setDiagnosticsError(error instanceof Error ? error.message : String(error));
    } finally {
      setExporting(false);
    }
  }

  return (
    <div>
      <PanelTitle
        title="开发者"
        description="对接进度、日志、诊断 — 仅开发期可见"
      />

      {/* IPC 对接看板入口 — 替代原来顶栏的 IPC% Badge */}
      <Section title="后端对接">
        <Row
          label="API 模式"
          description="VITE_API_MODE 环境变量决定 (mock / hybrid / tauri)"
          control={
            <Pill tone={apiMode === "tauri" ? "success" : "warning"}>
              {apiMode}
            </Pill>
          }
        />
        <Row
          label="IPC 对接进度"
          description={`${ready}/${stats.total} 端点已对接 · 连接 ${stats.byStatus.connected} · 已验证 ${stats.byStatus.verified} · WIP ${stats.byStatus.wip} · Mock ${stats.byStatus.mock}`}
          control={
            <div className="flex items-center gap-3">
              <span
                className={cn(
                  "text-sm font-mono tabular-nums",
                  tone === "success" && "text-success",
                  tone === "warning" && "text-warning",
                  tone === "neutral" && "text-text-tertiary",
                )}
              >
                {pct}%
              </span>
              <Button
                variant="primary"
                size="sm"
                icon={BugIcon}
                onClick={() => toggleDevtools(true)}
              >
                打开看板
              </Button>
            </div>
          }
        />
        <Row
          label="清空运行时记录"
          description="重置调用次数 / 形状不匹配警告"
          control={
            <Button
              variant="ghost"
              size="sm"
              icon={RefreshIcon}
              onClick={() => devtools.clear()}
            >
              清空
            </Button>
          }
        />
      </Section>

      <Section title="日志">
        <Row
          label="日志级别"
          description="ERROR > WARN > INFO > DEBUG > TRACE (当前通过 RUST_LOG 环境变量在启动时配置)"
          control={<Pill tone="neutral">运行时切换暂未规划</Pill>}
        />
        <Row
          label="完整 prompt dump"
          description="每次 LLM 调用记录完整 request/response (磁盘占用大)"
          control={<Pill tone="neutral">暂未规划</Pill>}
        />
      </Section>

      <Section title="诊断">
        <Row
          label="导出诊断包"
          description="用量统计 + 配置快照 (脱敏 API key) + 系统信息"
          control={
            <Button
              variant="secondary"
              size="sm"
              icon={DownloadIcon}
              disabled={exporting}
              onClick={exportDiagnostics}
            >
              {exporting ? "导出中" : "导出"}
            </Button>
          }
        />
        {(diagnosticsPath || diagnosticsError) && (
          <Row
            label={diagnosticsPath ? "诊断包已导出" : "诊断导出失败"}
            description={diagnosticsPath ?? diagnosticsError ?? undefined}
            control={null}
          />
        )}
        <Row
          label="数据库路径"
          description={diagnosticsPath ? `${diagnosticsPath} (同目录下的 state.db)` : "导出诊断包后在此显示数据目录"}
          control={
            <Pill tone="neutral" icon={ExternalLinkIcon}>
              {diagnosticsPath ? "已显示" : "待导出"}
            </Pill>
          }
        />
      </Section>

      <Section title="权限上下文 (调试)">
        {!thread ? (
          <Row
            label="无活动线程"
            description="打开一个对话后此处显示其权限上下文快照"
            control={null}
          />
        ) : permCtxError ? (
          <Row label="读取失败" description={permCtxError} control={null} />
        ) : permCtx ? (
          <>
            <Row
              label="当前模式"
              description={`thread: ${thread.id.slice(0, 12)}…`}
              control={<Pill tone="brand">{permCtx.mode}</Pill>}
            />
            <Row
              label="Allow 规则"
              description={permCtx.alwaysAllowRules.map((r) => r.ruleValue.toolName).join(", ") || "无"}
              control={<Pill tone="success">{permCtx.alwaysAllowRules.length}</Pill>}
            />
            <Row
              label="Deny 规则"
              description={permCtx.alwaysDenyRules.map((r) => r.ruleValue.toolName).join(", ") || "无"}
              control={<Pill tone="danger">{permCtx.alwaysDenyRules.length}</Pill>}
            />
            <Row
              label="Ask 规则"
              description={permCtx.alwaysAskRules.map((r) => r.ruleValue.toolName).join(", ") || "无"}
              control={<Pill tone="warning">{permCtx.alwaysAskRules.length}</Pill>}
            />
            <Row
              label="额外工作目录"
              description={permCtx.additionalWorkingDirectories.join(", ") || "无"}
              control={
                <Pill tone="neutral">{permCtx.additionalWorkingDirectories.length}</Pill>
              }
            />
          </>
        ) : (
          <Row label="加载中…" description="" control={null} />
        )}
      </Section>

      <Section title="快捷键">
        <Row
          label="开发者面板"
          description="随时呼出 IPC 对接看板"
          control={
            <kbd className="inline-flex items-center px-2 h-7 rounded-md text-xs font-mono bg-canvas border border-border-default text-text-secondary">
              Ctrl+Shift+D
            </kbd>
          }
        />
      </Section>
    </div>
  );
}
