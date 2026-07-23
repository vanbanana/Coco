import { PanelHeader } from "../PanelHeader";
import { Icon } from "@/shared/icons/Icon";
import { FileIcon } from "@/shared/icons/set";

export interface ReviewViewProps {
  slot: "right" | "bottom";
}

/**
 * ReviewView - 文件改动审查面板.
 *
 * 当前状态: 暂未规划实装. 后端 ToolCallDto.diff 尚未产出 (events.rs 标注
 * file-edit diff support 为后续工作), 故本面板无真实数据源.
 *
 * 已移除硬编码的 MOCK_CHANGES 假 diff, 避免误导用户以为有真实改动数据.
 * 若未来实装, 由 edit_file/write_file 工具产出 diff 字段, 本面板聚合
 * 当前线程的 file_history 展示.
 */
export function ReviewView({ slot }: ReviewViewProps) {
  return (
    <div className="h-full flex flex-col">
      <PanelHeader slot={slot} kind="review" />
      <div className="flex-1 min-h-0 flex items-center justify-center text-text-tertiary text-sm">
        <div className="flex flex-col items-center gap-2 px-6 text-center">
          <Icon icon={FileIcon} size={32} weight="duotone" className="opacity-40" />
          <span>改动审查面板暂未规划</span>
          <span className="text-xs text-text-tertiary">
            对话中的文件编辑会以工具卡片形式展示 diff,无需单独审查面板
          </span>
        </div>
      </div>
    </div>
  );
}
