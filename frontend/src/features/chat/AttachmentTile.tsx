import { useEffect, useState } from "react";
import { Icon } from "@/shared/icons/Icon";
import { CloseIcon } from "@/shared/icons/set";
import { agentClient } from "@/api";
import type { Attachment } from "@/api";
import { fileTypeIcon, fileTypeLabel, isImageFile } from "./fileType";
import { ImageLightbox } from "./ImageLightbox";

interface AttachmentTileProps {
  attachment: Attachment;
  /** 只读模式（UserMessage 用）：不显示 ✕ 移除按钮。默认 false。 */
  readOnly?: boolean;
  onRemove?: () => void;
}

/**
 * 附件 tile - 高度约 48px（原 chip 的 ×2），左侧 32×32 图标或缩略图，中间文件名
 * + 类型副标题，右侧 ✕ 移除（readOnly 时无）。
 *
 * - 图片文件：左侧渲染缩略图，点击打开全屏 ImageLightbox 放大预览。
 *   - `kind:"path"`：调 `readImageBytes` 经 IPC 拿字节，再用
 *     `URL.createObjectURL(blob)` 渲染。不走 Tauri asset 协议（convertFileSrc），
 *     因为 asset 协议在 Windows 上对 scope `["**"]` 与 canonicalize 后的 UNC 路径
 *     匹配不可靠，常 403。IPC 直读字节对任意路径稳定。
 *   - `kind:"blob"`：直接用 `URL.createObjectURL(blob)`（WelcomePage 首发未落盘）。
 * - 非图片文件：左侧显示文件类型图标（按扩展名映射），点击无反应。
 *
 * object URL 生命周期：在一个 useEffect 里建，存到 state 供 <img> 用，仅在
 * URL 变化或组件卸载时 revoke。之前用 useMemo+独立 cleanup effect 会在渲染间
 * 误 revoke，导致 <img> 拿到已失效的 blob URL（ERR_FILE_NOT_FOUND）。
 */
export function AttachmentTile({ attachment, readOnly, onRemove }: AttachmentTileProps) {
  const [previewSrc, setPreviewSrc] = useState<string | null>(null);
  const [thumbSrc, setThumbSrc] = useState<string | null>(null);
  const [imgError, setImgError] = useState(false);
  const isImage = isImageFile(attachment.name);

  // 统一在一个 effect 里建/撤 object URL：path 走 IPC 读字节，blob 直接用。
  // 依赖 [attachment, isImage]：附件变了重建，旧 URL 在 cleanup 里 revoke。
  useEffect(() => {
    setImgError(false);
    if (!isImage) {
      setThumbSrc(null);
      return;
    }

    let revoked = false;
    let url: string | null = null;

    (async () => {
      try {
        let blob: Blob;
        if (attachment.kind === "blob") {
          blob = attachment.blob;
        } else {
          const bytes = await agentClient.readImageBytes(attachment.path);
          if (revoked || bytes.byteLength === 0) return;
          // bytes 可能是 ArrayBuffer（Tauri Raw 响应）或 Uint8Array / number[]
          // （视运行时序列化），统一拷成 ArrayBuffer 当 BlobPart，规避 TS lib
          // 里 Uint8Array<ArrayBufferLike> 不能直接当 BlobPart 的类型坑。
          const view = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
          const buf = new ArrayBuffer(view.byteLength);
          new Uint8Array(buf).set(view);
          blob = new Blob([buf], { type: "image/*" });
        }
        if (revoked) return;
        url = URL.createObjectURL(blob);
        if (!revoked) setThumbSrc(url);
      } catch {
        if (!revoked) {
          setThumbSrc(null);
          setImgError(true);
        }
      }
    })();

    return () => {
      revoked = true;
      if (url) URL.revokeObjectURL(url);
    };
  }, [attachment, isImage]);

  // 缩略图未就绪或加载失败时退回文件类型图标，避免显示空白/破图。
  const showThumb = isImage && thumbSrc != null && !imgError;

  const title =
    attachment.kind === "path" ? attachment.path : `${attachment.name}（发送时落盘）`;

  function handleThumbClick() {
    if (thumbSrc) setPreviewSrc(thumbSrc);
  }

  return (
    <>
      <span
        title={title}
        className="inline-flex items-center gap-2 pl-1.5 pr-1 py-1 rounded-md bg-elevated border border-border-subtle text-text-secondary max-w-[260px]"
      >
        {/* 左侧 32×32 图标 / 缩略图 */}
        {showThumb ? (
          <button
            type="button"
            aria-label={`预览 ${attachment.name}`}
            onClick={handleThumbClick}
            className="shrink-0 h-8 w-8 rounded overflow-hidden border border-border-subtle hover:opacity-80 transition-opacity focus-ring"
          >
            <img
              src={thumbSrc!}
              alt={attachment.name}
              className="h-full w-full object-cover"
              draggable={false}
              onError={() => setImgError(true)}
            />
          </button>
        ) : (
          <span className="shrink-0 h-8 w-8 flex items-center justify-center rounded bg-bg-base border border-border-subtle text-text-tertiary">
            <Icon icon={fileTypeIcon(attachment.name)} size={20} />
          </span>
        )}

        {/* 中间文件名 + 类型副标题 */}
        <span className="min-w-0 flex flex-col leading-tight">
          <span className="truncate text-xs text-text-primary">{attachment.name}</span>
          <span className="text-[10px] text-text-tertiary">
            {fileTypeLabel(attachment.name)}
          </span>
        </span>

        {/* 右侧 ✕ 移除（readOnly 时无） */}
        {!readOnly && (
          <button
            type="button"
            aria-label="移除附件"
            onClick={onRemove}
            className="shrink-0 h-5 w-5 flex items-center justify-center rounded text-text-tertiary hover:text-text-primary hover:bg-hover transition-colors"
          >
            <Icon icon={CloseIcon} size={11} />
          </button>
        )}
      </span>

      {previewSrc && (
        <ImageLightbox
          src={previewSrc}
          fileName={attachment.name}
          onClose={() => setPreviewSrc(null)}
        />
      )}
    </>
  );
}
