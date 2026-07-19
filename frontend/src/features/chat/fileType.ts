/**
 * 附件文件类型工具 - 扩展名 -> 图标 / 类型名 / 是否图片.
 *
 * 用于 ComposeBar 与 UserMessage 的附件 tile 渲染：左侧按类型显示图标，图片
 * 文件改显示缩略图（见 AttachmentTile）。
 */
import type { Icon as PhosphorIcon } from "@phosphor-icons/react";
import {
  FileIcon,
  FileImageIcon,
  FileCodeIcon,
  FileTextIcon,
  FilePdfIcon,
  FileZipIcon,
  FileAudioIcon,
  FileVideoIcon,
  FileXlsIcon,
} from "@/shared/icons/set";

/** 文件类型图标组件类型（Phosphor Icon）。 */
type FileIconType = PhosphorIcon;
/** 图片扩展名（命中即用缩略图渲染，点击可放大预览）。 */
const IMAGE_EXTS = new Set([
  "png",
  "jpg",
  "jpeg",
  "gif",
  "webp",
  "svg",
  "bmp",
  "ico",
  "avif",
]);

const CODE_EXTS = new Set([
  "js",
  "mjs",
  "cjs",
  "ts",
  "tsx",
  "jsx",
  "py",
  "rs",
  "go",
  "java",
  "kt",
  "c",
  "h",
  "cpp",
  "cc",
  "hpp",
  "cs",
  "html",
  "htm",
  "css",
  "scss",
  "less",
  "vue",
  "svelte",
  "sql",
  "json",
  "json5",
  "toml",
  "yaml",
  "yml",
  "xml",
  "sh",
  "bash",
  "zsh",
  "ps1",
  "bat",
  "cmd",
  "rb",
  "php",
  "swift",
  "dart",
  "lua",
  "r",
  "scala",
  "clj",
  "ex",
  "exs",
  "elm",
  "gradle",
  "makefile",
  "dockerfile",
]);

const TEXT_EXTS = new Set([
  "txt",
  "md",
  "markdown",
  "mdx",
  "doc",
  "docx",
  "rtf",
  "log",
  "csv",
  "rst",
  "org",
  "tex",
]);

const PDF_EXTS = new Set(["pdf"]);

const ARCHIVE_EXTS = new Set([
  "zip",
  "rar",
  "7z",
  "tar",
  "gz",
  "tgz",
  "bz2",
  "xz",
  "zst",
]);

const AUDIO_EXTS = new Set(["mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "opus"]);

const VIDEO_EXTS = new Set(["mp4", "mov", "avi", "mkv", "webm", "flv", "wmv", "m4v"]);

const SHEET_EXTS = new Set(["xls", "xlsx", "xlsm", "ods"]);

/** 取文件名的小写扩展名（不含点）；无扩展名返回空串。 */
export function extOf(name: string): string {
  const i = name.lastIndexOf(".");
  if (i < 0 || i === name.length - 1) return "";
  return name.slice(i + 1).toLowerCase();
}

/** 是否图片文件（命中即用缩略图渲染 + 可点开放大预览）。 */
export function isImageFile(name: string): boolean {
  return IMAGE_EXTS.has(extOf(name));
}

/** 按扩展名映射到类型图标。 */
export function fileTypeIcon(name: string): FileIconType {
  const ext = extOf(name);
  if (CODE_EXTS.has(ext)) return FileCodeIcon;
  if (TEXT_EXTS.has(ext)) return FileTextIcon;
  if (PDF_EXTS.has(ext)) return FilePdfIcon;
  if (ARCHIVE_EXTS.has(ext)) return FileZipIcon;
  if (AUDIO_EXTS.has(ext)) return FileAudioIcon;
  if (VIDEO_EXTS.has(ext)) return FileVideoIcon;
  if (SHEET_EXTS.has(ext)) return FileXlsIcon;
  // 图片类型也兜底返回 FileImageIcon（实际渲染时图片走缩略图，这里仅 fallback）
  if (IMAGE_EXTS.has(ext)) return FileImageIcon;
  return FileIcon;
}

/** 类型名（中文，用于 tile 副标题与 a11y）。 */
export function fileTypeLabel(name: string): string {
  const ext = extOf(name);
  if (IMAGE_EXTS.has(ext)) return "图片";
  if (CODE_EXTS.has(ext)) return "代码";
  if (TEXT_EXTS.has(ext)) return "文档";
  if (PDF_EXTS.has(ext)) return "PDF";
  if (ARCHIVE_EXTS.has(ext)) return "压缩包";
  if (AUDIO_EXTS.has(ext)) return "音频";
  if (VIDEO_EXTS.has(ext)) return "视频";
  if (SHEET_EXTS.has(ext)) return "表格";
  return "文件";
}
