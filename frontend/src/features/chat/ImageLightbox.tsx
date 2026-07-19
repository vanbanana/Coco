import { useEffect } from "react";
import { Icon } from "@/shared/icons/Icon";
import { CloseIcon } from "@/shared/icons/set";

interface ImageLightboxProps {
  /** 图片 URL（convertFileSrc(path) 或 URL.createObjectURL(blob)）。 */
  src: string;
  /** 文件名，显示在底部。 */
  fileName: string;
  onClose: () => void;
}

/**
 * 图片放大预览 - 全屏 lightbox.
 *
 * 自绘遮罩（与 Dialog 同款 `fixed inset-0 z-50 animate-fade-in`），不复用
 * Dialog 面板，因为 Dialog 面板硬编码了 `max-w-2xl max-h-[80vh]`，与全屏预览
 * 冲突且 cn() 不做 tailwind-merge 无法可靠覆盖。ESC / 点遮罩关闭；点图片本身
 * 不关闭（stopPropagation），避免查看大图时误触。
 */
export function ImageLightbox({ src, fileName, onClose }: ImageLightboxProps) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-6 animate-fade-in"
      style={{ backgroundColor: "rgba(0, 0, 0, 0.92)" }}
      onClick={onClose}
    >
      {/* 右上角关闭按钮 - 点它关闭（不冒泡到遮罩，避免重复） */}
      <button
        type="button"
        aria-label="关闭预览"
        onClick={(e) => {
          e.stopPropagation();
          onClose();
        }}
        className="absolute top-3 right-3 z-10 h-9 w-9 flex items-center justify-center rounded-md bg-white/10 text-white/80 hover:text-white hover:bg-white/20 transition-colors"
      >
        <Icon icon={CloseIcon} size={18} />
      </button>

      {/* 图片 - 点图片不关闭 */}
      <img
        src={src}
        alt={fileName}
        onClick={(e) => e.stopPropagation()}
        className="max-w-[90vw] max-h-[82vh] object-contain select-none rounded-md shadow-2xl"
        style={{ display: "block" }}
      />

      {/* 底部文件名 */}
      <div
        className="absolute bottom-4 left-0 right-0 px-6 text-center text-xs text-white/60 truncate pointer-events-none"
      >
        {fileName}
      </div>
    </div>
  );
}
