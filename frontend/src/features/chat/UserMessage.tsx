import { useMemo } from "react";
import type { Attachment, Message } from "@/api";
import { useChatStore } from "@/stores/chatStore";
import { Icon } from "@/shared/icons/Icon";
import {
  CopyIcon,
  EditIcon,
  RefreshIcon,
  SwapToRightIcon,
} from "@/shared/icons/set";
import { AttachmentTile } from "./AttachmentTile";

interface UserMessageProps {
  message: Message;
}

/**
 * Strip a leading `<system-reminder>...</system-reminder>` block (injected by
 * slash commands like /plan) so the user sees only their real task text.
 */
function stripReminderPrefix(content: string): string {
  const m = content.match(/^<system-reminder>[\s\S]*?<\/system-reminder>\s*/);
  return m ? content.slice(m[0].length) : content;
}

/** 末尾的 `<attachments>` 块（由 send_message / chatStore 附加）。 */
const ATTACHMENTS_RE = /\n*<attachments>\s*([\s\S]*?)<\/attachments>\s*$/;

/** 取末尾 `<attachments>` 块里的路径列表；没有则返回空数组。 */
function parseAttachmentPaths(content: string): string[] {
  const m = content.match(ATTACHMENTS_RE);
  if (!m) return [];
  return m[1]
    .split("\n")
    .map((l) => l.replace(/^\s*-\s*/, "").trim())
    .filter((l) => l.length > 0);
}

/** 去掉末尾 `<attachments>` 块，只留正文。 */
function stripAttachmentsBlock(content: string): string {
  return content.replace(ATTACHMENTS_RE, "");
}

/** 跨平台取路径末尾文件名。 */
function basename(p: string): string {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  return i >= 0 ? p.slice(i + 1) : p;
}

/**
 * 用户消息 - 右对齐 + DeepSeek 蓝气泡 + 白字.
 * 气泡内 padding: 上下 12, 左右 16.
 * action 按钮高度 28,与其他 IconButton 一致.
 *
 * 消息末尾的 `<attachments>` 块（附件路径）从气泡正文里 strip 掉，改为在
 * 气泡下方渲染文件 chip 列表 - 与 ComposeBar 的 chip 视觉一致。
 */
export function UserMessage({ message }: UserMessageProps) {
  const rewind = useChatStore((s) => s.rewind);
  const sendMessage = useChatStore((s) => s.sendMessage);

  async function handleRewind() {
    if (message.seq == null) return;
    const ok = window.confirm(
      "回到这里？将删除此消息之后的所有对话，并还原那之后被工具改动的文件。此操作不可撤销。",
    );
    if (!ok) return;
    await rewind(message.threadId, message.seq);
  }

  async function handleResend() {
    if (message.seq == null) return;
    const ok = window.confirm(
      "重发此消息？将删除此消息及之后的所有对话，还原文件，然后重新发送原始内容。",
    );
    if (!ok) return;
    // Rewind to this message (excludes it), then re-send the original content.
    const originalText = stripAttachmentsBlock(stripReminderPrefix(message.content));
    await rewind(message.threadId, message.seq);
    await sendMessage(message.threadId, originalText, []);
  }

  const bodyText = stripAttachmentsBlock(stripReminderPrefix(message.content));
  // 把路径列表转成 path 类型的 Attachment，复用 AttachmentTile（readOnly，无 ✕，
  // 图片仍可点开放大预览）。
  // 必须 useMemo：AttachmentTile 的 useEffect 依赖 attachment 引用，若每次渲染
  // 都新建对象会导致 effect 反复重跑 -> revoke 旧的 blob URL -> <img> 拿到失效
  // URL 报 ERR_FILE_NOT_FOUND（碎图一闪而过）。依赖 message.content 即可。
  const attachments: Attachment[] = useMemo(
    () =>
      parseAttachmentPaths(message.content).map((path) => ({
        kind: "path",
        path,
        name: basename(path),
      })),
    [message.content],
  );

  return (
    <div className="group flex flex-col items-end gap-2" data-testid="user-message">
      {bodyText.length > 0 && (
        <div
          className="max-w-[80%] rounded-2xl px-4 py-3 text-msg whitespace-pre-wrap break-words bg-brand text-white"
          style={{ borderTopRightRadius: "8px" }}
        >
          {bodyText}
        </div>
      )}
      {attachments.length > 0 && (
        <div className="max-w-[80%] flex flex-wrap justify-end gap-1.5">
          {attachments.map((att, idx) => (
            <AttachmentTile
              key={`${att.name}-${idx}`}
              readOnly
              attachment={att}
            />
          ))}
        </div>
      )}
      <div className="opacity-0 group-hover:opacity-100 transition-opacity flex items-center gap-1">
        <ActionBtn icon={CopyIcon} label="复制" />
        <ActionBtn icon={EditIcon} label="编辑" />
        <ActionBtn icon={RefreshIcon} label="重发" onClick={handleResend} />
        {message.seq != null && (
          <ActionBtn icon={SwapToRightIcon} label="回到这里" onClick={handleRewind} />
        )}
      </div>
    </div>
  );
}

function ActionBtn({
  icon,
  label,
  onClick,
}: {
  icon: typeof CopyIcon;
  label: string;
  onClick?: () => void;
}) {
  return (
    <button
      title={label}
      aria-label={label}
      onClick={onClick}
      className="h-7 w-7 flex items-center justify-center rounded-md text-text-tertiary hover:bg-hover hover:text-text-secondary transition-colors focus-ring"
    >
      <Icon icon={icon} size={12} />
    </button>
  );
}
