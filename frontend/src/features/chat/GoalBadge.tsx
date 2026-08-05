import { useChatStore } from "@/stores/chatStore";
import { Icon } from "@/shared/icons/Icon";
import { TargetIcon, CloseIcon } from "@/shared/icons/set";
import { cn } from "@/shared/lib/cn";

/**
 * Goal 胶囊 - 显示在 ChatPage 顶栏,当前 thread 有 active goal 时出现。
 * 展示目标文本(截断)、轮次、状态色。点 ✕ 清除 goal。
 */
export function GoalBadge({ threadId }: { threadId: string }) {
  const goal = useChatStore((s) => s.goalByThread[threadId]);
  const clearGoal = useChatStore((s) => s.clearGoal);

  if (!goal || goal.status !== "active") return null;

  const objective =
    goal.objective.length > 60
      ? goal.objective.slice(0, 57) + "…"
      : goal.objective;

  return (
    <div
      data-testid="goal-badge"
      className={cn(
        "inline-flex items-center gap-1.5 h-7 px-2.5 rounded-full",
        "bg-brand-soft border border-brand/30 text-xs",
        "shrink-0 max-w-[400px]",
      )}
      title={goal.objective}
    >
      <Icon icon={TargetIcon} size={12} className="text-brand shrink-0" />
      <span className="text-text-primary font-medium truncate">{objective}</span>
      <span className="text-text-tertiary shrink-0 tabular-nums">
        T{goal.turnsElapsed}
      </span>
      <button
        onClick={() => clearGoal(threadId)}
        title="取消目标"
        className="shrink-0 ml-0.5 rounded-full p-0.5 text-text-tertiary hover:text-danger hover:bg-danger/10 transition-colors"
      >
        <Icon icon={CloseIcon} size={11} />
      </button>
    </div>
  );
}
