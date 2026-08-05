import { useCallback, useEffect, useRef, useState } from "react";
import { Icon } from "@/shared/icons/Icon";
import {
  AttachIcon,
  SendIcon,
  StopIcon,
  CodeIcon,
  FileIcon,
} from "@/shared/icons/set";
import { ComposerModelSelector } from "./ComposerModelSelector";
import { ComposerModeSelector } from "./ComposerModeSelector";
import { matchSlashCommand, applySlashCommand } from "./slashCommands";
import { SlashCommandMenu } from "./SlashCommandMenu";
import { AttachmentTile } from "./AttachmentTile";
import { useActiveThread, useActiveThreadContextUsage } from "@/stores/chatStore";
import { agentClient } from "@/api";
import type { Attachment, FsEntry } from "@/api";
import { cn } from "@/shared/lib/cn";
import { formatTokens } from "@/shared/lib/format";

export interface ComposeBarProps {
  autoFocus?: boolean;
  placeholder?: string;
  streaming?: boolean;
  /** 当前线程 id；WelcomePage 首发时为空（影响粘贴截图能否即时落盘）。 */
  threadId?: string;
  onSend?: (text: string, attachments: Attachment[]) => void;
  onStop?: () => void;
  /** 文本变化回调（用户开始输入时触发，WelcomePage 用于清除错误状态）。 */
  onChange?: () => void;
}

/**
 * 输入区 - 严格对齐 Claude Code 节奏.
 *
 * 布局:
 *   ┌──────────────────────────────────────────────┐
 *   │  textarea ......                              │  (上半部分,12px 内 padding)
 *   ├──────────────────────────────────────────────┤
 *   │  [附件 chip ...]                              │  (有附件时)
 *   ├──────────────────────────────────────────────┤
 *   │ [📎] [/] [🌐]                Model Mode  [↑]  │  (下半部分,28px 高 toolbar)
 *   └──────────────────────────────────────────────┘
 *
 * 圆角 16px,边框 + focus 高亮.
 * 高度档: input area 自适应 (1-8 行),底栏固定 28px + 8 padding = 44.
 *
 * 三个附件入口：
 *   1. 📎 按钮 -> rfd 原生多选对话框（拿真实绝对路径）
 *   2. 拖入文件 -> Tauri `tauri://drag-drop` 事件（拿真实绝对路径）
 *   3. Ctrl+V 粘贴 -> 文件走 Win32 CF_HDROP 取路径；截图走 ClipboardEvent blob
 * 路径统一以 `<attachments>` 块拼进消息文本，由 Agent 的 read_file 读取。
 */
export function ComposeBar({
  autoFocus,
  placeholder = "给 Agent 发条消息...",
  streaming = false,
  threadId,
  onSend,
  onStop,
  onChange,
}: ComposeBarProps) {
  const [text, setText] = useState("");
  const [menuIndex, setMenuIndex] = useState(0);
  const [attachments, setAttachments] = useState<Attachment[]>([]);
  const ref = useRef<HTMLTextAreaElement>(null);

  // @file mention state
  const activeThread = useActiveThread();
  const [fileQuery, setFileQuery] = useState<string | null>(null);
  const [fileResults, setFileResults] = useState<FsEntry[]>([]);
  const [fileIndex, setFileIndex] = useState(0);
  const [fileLoading, setFileLoading] = useState(false);
  // 标记"最后一次文本变更来自附件插入"（addPaths/addImageBlob 调 insertAtCursor
  // 时置 true，用户手敲 onChange 置 false）。Ctrl+Z 据此判断：true 则撤回最后一
  // 个附件 + 其 〖〗 占位符（textarea 原生 undo 拿不到 setText 的改动），false
  // 则交还原生 undo 撤回用户输入的文本。
  const lastEditWasAttachment = useRef(false);

  const menuCommands = matchSlashCommand(text);
  // 命令名后一旦出现空格（开始写 args）即收起菜单，避免霸屏，并让
  // `/clarify 我的需求` 这类一句话形态直接发送而不被菜单挡住。
  const menuOpen =
    text.startsWith("/") &&
    menuCommands.length > 0 &&
    !text.includes("\n") &&
    !text.trimStart().includes(" ");
  // Clamp the highlighted index to the (possibly narrowed) command list so a
  // stale index can't read past the end and crash on Tab. menuCommands shrinks
  // as the user types, while menuIndex only resets on send/pick.
  const safeMenuIndex =
    menuCommands.length > 0
      ? Math.min(menuIndex, menuCommands.length - 1)
      : 0;

  useEffect(() => {
    if (autoFocus) ref.current?.focus();
  }, [autoFocus]);

  useEffect(() => {
    const ta = ref.current;
    if (!ta) return;
    ta.style.height = "auto";
    ta.style.height = Math.min(8 * 24, ta.scrollHeight) + "px";
  }, [text]);

  const canSend = (text.trim().length > 0 || attachments.length > 0) && !streaming;

  // @file mention: detect "@query" at end of text (not after newline/space boundary)
  const fileMenuOpen = (fileQuery !== null && fileResults.length > 0) || (fileLoading && fileQuery !== null);

  useEffect(() => {
    if (fileQuery === null) return;
    const cwd = activeThread?.cwd;
    if (!cwd) {
      setFileResults([]);
      return;
    }
    setFileLoading(true);
    let cancelled = false;
    const timer = setTimeout(() => {
      void agentClient.fsListDirectory(cwd).then((entries) => {
        if (cancelled) return;
        const filtered = entries
          .filter((e) => e.name.toLowerCase().includes(fileQuery.toLowerCase()))
          .slice(0, 8);
        setFileResults(filtered);
        setFileIndex(0);
        setFileLoading(false);
      }).catch(() => {
        if (!cancelled) {
          setFileResults([]);
          setFileLoading(false);
        }
      });
    }, 200);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [fileQuery, activeThread?.cwd]);

  const addPaths = useCallback((paths: string[]) => {
    const next: Attachment[] = paths
      .filter((p) => p.length > 0)
      .map((p) => ({ kind: "path" as const, path: p, name: basename(p) }));
    if (next.length === 0) return;
    // 每个附件在文本光标处插入 〖文件名〗 占位标记，与 attachments[] 同序同长。
    // Agent 收到的是后端拼的 <attachments> 块，占位符仅作输入框可见标记，
    // 发送时会被 handleSend 清掉。
    const markers = next.map((att) => `〖${att.name}〗`);
    insertAtCursor(markers);
    setAttachments((prev) => dedupe([...prev, ...next]));
  }, []);

  function removeAttachment(idx: number) {
    // 同步删除文本里第 idx 个 〖...〗 占位标记，保持与 attachments[] 对应。
    // 不能简单 replace 第一个（文件名可能重复），要按全局匹配取第 idx 个的区间。
    setText((cur) => removeNthPlaceholder(cur, idx));
    setAttachments((prev) => prev.filter((_, i) => i !== idx));
  }

  /**
   * 在 textarea 光标处一次性插入多个 marker，每个独占一行，光标移到末尾。
   * 多 marker 用一次 setText，避免循环里多次读过期 text / 光标位置。
   * 未聚焦时追加到末尾。
   *
   * 独占一行：marker 之间用 \n 分隔；插入点不在行首时前补 \n，不在行尾时后
   * 补 \n。让附件在 textarea 里视觉成块、与正文文字流分开。发送时 handleSend
   * 会把占位符清掉并压缩残留空行。
   *
   * 标记 lastEditWasAttachment=true：附件插入走 setText 不进 textarea 原生 undo
   * 栈，Ctrl+Z 据此标记撤回最后一个附件，而不是交给原生 undo（会没反应）。
   */
  function insertAtCursor(markers: string[]) {
    if (markers.length === 0) return;
    const joined = markers.join("\n");
    const ta = ref.current;
    const pos = ta ? ta.selectionStart ?? text.length : text.length;
    const needPrefixNL = pos > 0 && text[pos - 1] !== "\n";
    const needSuffixNL = pos < text.length && text[pos] !== "\n";
    const inserted =
      (needPrefixNL ? "\n" : "") + joined + (needSuffixNL ? "\n" : "");
    setText(text.slice(0, pos) + inserted + text.slice(pos));
    lastEditWasAttachment.current = true;
    requestAnimationFrame(() => {
      const el = ref.current;
      if (!el) return;
      const caret = pos + inserted.length;
      el.setSelectionRange(caret, caret);
    });
  }

  /** Ctrl+Z 撤回最后一个附件（含其 〖〗 占位符）。无附件时返回 false 让原生 undo 接管。 */
  function undoLastAttachment(): boolean {
    if (attachments.length === 0) return false;
    const lastIdx = attachments.length - 1;
    setText((cur) => removeNthPlaceholder(cur, lastIdx));
    setAttachments((prev) => prev.slice(0, -1));
    // 仍标记 true：连续 Ctrl+Z 可继续撤回更早的附件插入（removeNthPlaceholder
    // 也是 setText 改动，不进原生栈）。
    lastEditWasAttachment.current = true;
    return true;
  }

  // 拖入文件：Tauri 默认拦截 OS 文件拖放并以 `tauri://drag-drop` 事件派发
  // （payload { paths: string[], position }），HTML5 drop 不会触发。这里挂
  // 窗口级监听，把 paths 追加为附件。组件卸载时取消监听。
  //
  // 用动态 import 拿 @tauri-apps/api/window，与 WindowControls 同款降级：浏览器
  // dev / 测试环境模块不存在时静默跳过拖入（不崩），仅 Tauri 桌面里生效。
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    (async () => {
      try {
        const mod = await import("@tauri-apps/api/window");
        const win = mod.getCurrentWindow();
        const fn = await win.onDragDropEvent((ev) => {
          // Tauri 2 的 onDragDropEvent 把三种阶段（enter/over/drop/leave）合到
          // 一个事件里，只处理 paths 非空的 drop 阶段。
          if (ev.payload.type === "drop" && ev.payload.paths.length > 0) {
            addPaths(ev.payload.paths);
            ref.current?.focus();
          }
        });
        if (cancelled) {
          fn();
        } else {
          unlisten = fn;
        }
      } catch {
        // 非 Tauri 环境：拖入功能不可用，静默降级。
      }
    })();
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [addPaths]);

  function handleSend() {
    if (!canSend) return;
    // 清掉 〖...〗 占位标记（仅输入框可见，Agent 收到的是后端拼的 <attachments> 块）。
    // 占位符独占一行（见 insertAtCursor），先按"整行只有占位符"删整行（含行尾换行，
    // 干净不留空行）；再全局兜底 strip 任何残留的行中占位符（用户 backspace 合并
    // 行等边界导致占位符跑到行中）；最后压一下 3+ 连续空行 -> 单空行。
    const stripped = text
      .replace(/^[ \t]*〖[^〗]*〗[ \t]*\r?\n?/gm, "")
      .replace(/〖[^〗]*〗/g, "")
      .replace(/\n{3,}/g, "\n\n");
    const raw = stripped.trim();
    if (!raw && attachments.length === 0) return;
    // Slash commands rewrite the content sent to the backend (e.g. /plan
    // injects a "plan first, then execute" reminder). The user-facing echo
    // strips this prefix (see UserMessage).
    const transformed = applySlashCommand(raw);
    onSend?.(transformed ?? raw, attachments);
    setText("");
    setMenuIndex(0);
    setAttachments([]);
    setFileQuery(null);
  }

  function pickCommand(cmd: { name: string } | undefined) {
    if (!cmd) return; // guard against an out-of-range / empty selection
    setText(`/${cmd.name} `);
    setMenuIndex(0);
    ref.current?.focus();
  }

  async function handleAttachClick() {
    try {
      const paths = await agentClient.pickAttachFiles();
      addPaths(paths);
    } catch (err) {
      if (import.meta.env.DEV) {
        // eslint-disable-next-line no-console
        console.warn("[ComposeBar] pickAttachFiles failed:", err);
      }
    }
    ref.current?.focus();
  }

  async function handlePaste(e: React.ClipboardEvent<HTMLTextAreaElement>) {
    const cb = e.clipboardData;
    if (!cb) return;

    // 1) 资源管理器复制的文件（含多图）：浏览器 ClipboardEvent 只暴露第一个文件
    //    的 blob，多文件拿全要靠 Rust 侧 Win32 CF_HDROP。先试路径，拿到就用——
    //    这一路能正确处理"选中 N 张图复制"的多文件场景（原来 image 优先 + find
    //    只取第一张，导致多图粘贴只见一张）。
    if (cb.types.length === 0 || cb.types.includes("Files")) {
      try {
        const paths = await agentClient.clipboardReadFilePaths();
        if (paths.length > 0) {
          e.preventDefault();
          addPaths(paths);
          return;
        }
      } catch (err) {
        if (import.meta.env.DEV) {
          // eslint-disable-next-line no-console
          console.warn("[ComposeBar] clipboardReadFilePaths failed:", err);
        }
      }
    }

    // 2) 截图 / 网页复制的图片：CF_HDROP 没路径（截图工具直接放位图），走
    //    ClipboardEvent 拿 image blob。items 里可能有多张（部分浏览器多图复制
    //    会暴露多个 image/* item），逐个转附件——不能 find 只拿第一张。
    const imageBlobs: Blob[] = [];
    for (const it of Array.from(cb.items)) {
      if (!it.type.startsWith("image/")) continue;
      const f = it.getAsFile();
      if (f) imageBlobs.push(f);
    }
    if (imageBlobs.length > 0) {
      e.preventDefault();
      // 并行落盘（各自独立 IPC，Rust 侧 ULID 保证路径唯一），但占位符必须一次性
      // 插入——insertAtCursor 闭包读 text，连续调用第二次会看到第一次 setText 前
      // 的旧 text，导致第二次插入覆盖第一次。
      const atts = await Promise.all(
        imageBlobs.map((b, i) => imageBlobToAttachment(b, i)),
      );
      insertAtCursor(atts.map((a) => `〖${a.name}〗`));
      setAttachments((prev) => dedupe([...prev, ...atts]));
    }
  }

  /**
   * 把粘贴的截图 blob 转成附件：有 threadId 立刻落盘成 path，否则暂存 blob。
   * 纯转换，不动 text/attachments state——调用方负责一次性插入占位符（多张图
   * 必须一次性插入，见 handlePaste 注释）。idx 仅给 blob 暂存的重名加序号。
   */
  async function imageBlobToAttachment(blob: Blob, idx = 0): Promise<Attachment> {
    const name = `pasted-${Date.now()}-${idx}.png`;
    if (threadId) {
      try {
        const bytes = new Uint8Array(await blob.arrayBuffer());
        const path = await agentClient.savePastedImage(threadId, bytes);
        return { kind: "path", path, name: basename(path) };
      } catch (err) {
        if (import.meta.env.DEV) {
          // eslint-disable-next-line no-console
          console.warn("[ComposeBar] savePastedImage failed:", err);
        }
        // 落盘失败仍退回 blob 暂存（父层会在有 thread 后重试）。
        return { kind: "blob", blob, name };
      }
    }
    return { kind: "blob", blob, name };
  }

  async function pickFile(entry: FsEntry) {
    if (!entry) return;
    setFileQuery(null);
    setFileResults([]);
    // Replace the @query at end of text with inline file content
    const newText = text.replace(/@([^\s@\n]*)$/, "");
    setText(newText);
    if (entry.isDir) {
      // For directories, just insert the path reference
      setText(newText + `@${entry.name} `);
      ref.current?.focus();
      return;
    }
    // For files, read content and inline as <file_content> block
    try {
      const file = await agentClient.fsReadFile(entry.path, 256 * 1024);
      const block = `\n<file_content path="${entry.path}">\n${file.content}\n</file_content>\n`;
      setText(newText + block);
    } catch {
      // Fallback: just insert path reference
      setText(newText + `@${entry.name} `);
    }
    ref.current?.focus();
  }

  function handleKey(e: React.KeyboardEvent<HTMLTextAreaElement>) {
    // @file menu navigation
    if (fileMenuOpen) {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        setFileIndex((i) => (i + 1) % fileResults.length);
        return;
      }
      if (e.key === "ArrowUp") {
        e.preventDefault();
        setFileIndex((i) => (i - 1 + fileResults.length) % fileResults.length);
        return;
      }
      if (e.key === "Tab" || (e.key === "Enter" && !e.shiftKey)) {
        e.preventDefault();
        pickFile(fileResults[Math.min(fileIndex, fileResults.length - 1)]);
        return;
      }
      if (e.key === "Escape") {
        e.preventDefault();
        setFileQuery(null);
        return;
      }
    }
    if (menuOpen) {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        setMenuIndex((i) => (i + 1) % menuCommands.length);
        return;
      }
      if (e.key === "ArrowUp") {
        e.preventDefault();
        setMenuIndex((i) => (i - 1 + menuCommands.length) % menuCommands.length);
        return;
      }
      if (e.key === "Tab") {
        e.preventDefault();
        pickCommand(menuCommands[safeMenuIndex]);
        return;
      }
    }
    // Ctrl+Z（非 Shift）撤回：若最后一次文本变更是附件插入，撤回最后一个附件
    // + 其 〖〗 占位符（setText 不进 textarea 原生 undo 栈，必须自己处理）；
    // 否则交还给原生 undo 撤回用户输入的文本。Shift+Ctrl+Z / Ctrl+Y（redo）
    // 不拦截，原生处理。
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && (e.key === "z" || e.key === "Z")) {
      if (lastEditWasAttachment.current && undoLastAttachment()) {
        e.preventDefault();
        return;
      }
      // 标记为 false 或无附件 -> 落到原生 undo（不 preventDefault）
    }
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  }

  return (
    <div
      className={cn(
        "rounded-2xl bg-input-bg border border-border-subtle",
        "transition-colors focus-within:border-border-focus",
      )}
    >
      {menuOpen && (
        <div className="px-2 pt-2">
          <SlashCommandMenu
            commands={menuCommands}
            activeIndex={safeMenuIndex}
            onSelect={pickCommand}
          />
        </div>
      )}

      {fileMenuOpen && (
        <div className="px-2 pt-2">
          <div className="mb-2 rounded-xl border border-border-subtle bg-overlay shadow-lg overflow-hidden max-h-64 scrollable">
            {fileLoading && fileResults.length === 0 ? (
              <div className="px-3 py-2 text-sm text-text-tertiary">搜索文件中…</div>
            ) : (
              fileResults.map((f, i) => (
                <button
                  key={f.path}
                  onMouseDown={(e) => {
                    e.preventDefault();
                    pickFile(f);
                  }}
                  onMouseEnter={() => setFileIndex(i)}
                  className={cn(
                    "w-full flex items-center gap-2 px-3 py-2 text-left transition-colors",
                    i === fileIndex ? "bg-hover" : "hover:bg-hover",
                  )}
                >
                  <Icon
                    icon={FileIcon}
                    size={14}
                    className={f.isDir ? "text-brand" : "text-text-tertiary"}
                  />
                  <span className="text-sm text-text-primary truncate">{f.name}</span>
                  {f.isDir && (
                    <span className="text-xs text-text-tertiary">目录</span>
                  )}
                </button>
              ))
            )}
          </div>
        </div>
      )}

      {/* 输入区 - 上 12 / 下 8 padding,横向 16. 附件 tile 与文字同属一个带 focus
          边框的容器：文字在上，tile 在下方横向排列自动换行。 */}
      <div className="px-4 pt-3 pb-2">
        <textarea
          ref={ref}
          value={text}
          onChange={(e) => {
            // 用户手敲文本：清掉"最后一次是附件插入"标记，之后 Ctrl+Z 走原生 undo。
            lastEditWasAttachment.current = false;
            const val = e.target.value;
            setText(val);
            onChange?.();
            // @file mention detection: check if text ends with @<query>
            const atMatch = val.match(/@([^\s@\n]*)$/);
            if (atMatch && !val.startsWith("/")) {
              setFileQuery(atMatch[1]);
            } else {
              setFileQuery(null);
            }
          }}
          onKeyDown={handleKey}
          onPaste={handlePaste}
          placeholder={placeholder}
          rows={1}
          data-testid="compose-input"
          className="scrollable w-full bg-transparent text-msg text-text-primary placeholder:text-text-tertiary resize-none outline-none"
        />
        {attachments.length > 0 && (
          <div className="mt-2 flex flex-wrap gap-1.5">
            {attachments.map((att, idx) => (
              <AttachmentTile
                key={`${att.name}-${idx}`}
                attachment={att}
                onRemove={() => removeAttachment(idx)}
              />
            ))}
          </div>
        )}
      </div>

      {/* 工具栏 - 横向 padding 12,垂直 padding 8 */}
      <div className="flex items-center px-3 pb-2 gap-1">
        <ToolbarBtn icon={AttachIcon} label="附件（选择文件）" onClick={handleAttachClick} />
        <ToolbarBtn
          icon={CodeIcon}
          label="斜杠命令"
          onClick={() => {
            setText("/");
            setMenuIndex(0);
            ref.current?.focus();
          }}
        />

        <div className="flex-1" />

        {/* Context Usage 圆环 */}
        <ContextRing />

        {/* 模型 + 模式 - 替代原顶栏位置 */}
        <ComposerModelSelector />
        <ComposerModeSelector />

        {/* 发送 / 停止 */}
        <div className="ml-1">
          {streaming ? (
            <button
              onClick={onStop}
              aria-label="停止"
              data-testid="compose-stop"
              className="h-7 w-7 rounded-md bg-danger text-white flex items-center justify-center hover:opacity-90 active:scale-95 transition-all focus-ring"
            >
              <Icon icon={StopIcon} size={14} weight="fill" />
            </button>
          ) : (
            <button
              onClick={handleSend}
              disabled={!canSend}
              aria-label="发送"
              data-testid="compose-send"
              className={cn(
                "h-7 w-7 rounded-md flex items-center justify-center transition-all focus-ring",
                canSend
                  ? "bg-brand text-white hover:bg-brand-hover active:scale-95"
                  : "bg-elevated text-text-tertiary cursor-not-allowed",
              )}
            >
              <Icon icon={SendIcon} size={14} weight="bold" />
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

function ToolbarBtn({
  icon,
  label,
  onClick,
  disabled,
}: {
  icon: typeof AttachIcon;
  label: string;
  onClick?: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      title={label}
      aria-label={label}
      onClick={onClick}
      disabled={disabled}
      className={cn(
        "h-7 w-7 rounded-md text-text-tertiary transition-all flex items-center justify-center focus-ring",
        disabled
          ? "opacity-40 cursor-not-allowed"
          : "hover:bg-hover hover:text-text-secondary active:scale-95",
      )}
    >
      <Icon icon={icon} size={14} />
    </button>
  );
}

/**
 * Context Usage 圆环 - 20px SVG arc 显示上下文窗口用量.
 * <60% tertiary / 60-75% warning / >75% danger.
 * 无数据或 ratio=0 时隐藏.
 */
function ContextRing() {
  const usage = useActiveThreadContextUsage();
  if (!usage || usage.ratio <= 0) return null;

  const { ratio, usedTokens, maxTokens } = usage;
  const r = 8;
  const stroke = 2.5;
  const circumference = 2 * Math.PI * r;
  const offset = circumference * (1 - ratio);
  const color =
    ratio > 0.75
      ? "var(--ds-danger)"
      : ratio > 0.6
        ? "var(--ds-warning)"
        : "var(--ds-text-tertiary)";

  return (
    <div
      title={`${formatTokens(usedTokens)} / ${formatTokens(maxTokens)} tokens (${(ratio * 100).toFixed(0)}%)`}
      className="shrink-0 cursor-default"
    >
      <svg width={20} height={20}>
        <circle
          cx={10}
          cy={10}
          r={r}
          fill="none"
          stroke="var(--ds-border-subtle)"
          strokeWidth={stroke}
        />
        <circle
          cx={10}
          cy={10}
          r={r}
          fill="none"
          stroke={color}
          strokeWidth={stroke}
          strokeDasharray={circumference}
          strokeDashoffset={offset}
          strokeLinecap="round"
          transform="rotate(-90 10 10)"
          className="transition-all duration-500 ease-out"
        />
      </svg>
    </div>
  );
}

/**
 * 删除文本里第 `idx` 个 `〖...〗` 占位标记（0-based）。
 *
 * 占位标记与 attachments[] 一一对应、同序，移除第 idx 个附件时必须删第 idx 个
 * 占位符。不能简单 replace 第一个（文件名可能重复），要全局匹配后定位第 idx 个
 * 的字符区间再切除。idx 越界时原样返回（防御）。
 */
function removeNthPlaceholder(text: string, idx: number): string {
  const re = /〖[^〗]*〗/g;
  let count = 0;
  let match: RegExpExecArray | null;
  while ((match = re.exec(text)) !== null) {
    if (count === idx) {
      return text.slice(0, match.index) + text.slice(match.index + match[0].length);
    }
    count++;
  }
  return text;
}

/** 取路径末尾的文件名，跨平台分隔符。 */
function basename(p: string): string {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  return i >= 0 ? p.slice(i + 1) : p;
}

/** 按路径去重（blob 之间不去重，避免丢多张截图）。 */
function dedupe(list: Attachment[]): Attachment[] {
  const seen = new Set<string>();
  const out: Attachment[] = [];
  for (const a of list) {
    if (a.kind === "path") {
      if (seen.has(a.path)) continue;
      seen.add(a.path);
    }
    out.push(a);
  }
  return out;
}
