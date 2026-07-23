import { PanelHeader } from "../PanelHeader";
import { Icon } from "@/shared/icons/Icon";
import { GlobeIcon } from "@/shared/icons/set";

export interface BrowserViewProps {
  slot: "right" | "bottom";
}

/**
 * BrowserView - 内嵌网页浏览面板.
 *
 * 当前状态: 暂未规划实装. 保留面板入口与占位说明, 不渲染任何假控件
 * (地址栏/刷新/打开按钮已移除, 避免误导用户以为可交互).
 *
 * 若未来实装, 参考 Tauri webview 或 shell 插件方案.
 */
export function BrowserView({ slot }: BrowserViewProps) {
  return (
    <div className="h-full flex flex-col">
      <PanelHeader slot={slot} kind="browser" />
      <div className="flex-1 min-h-0 flex items-center justify-center text-text-tertiary text-sm">
        <div className="flex flex-col items-center gap-2 px-6 text-center">
          <Icon icon={GlobeIcon} size={32} weight="duotone" className="opacity-40" />
          <span>网页浏览面板暂未规划</span>
          <span className="text-xs text-text-tertiary">
            如需浏览网页,请在对话中让 Agent 使用 web_search / web_fetch 工具
          </span>
        </div>
      </div>
    </div>
  );
}
