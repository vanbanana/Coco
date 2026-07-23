import { PanelTitle, Section } from "./_shared";

/**
 * 快捷键参考 - 只列出实际在 App.tsx 注册的全局快捷键.
 * 本面板为只读参考, 不可配置.
 */
const SHORTCUTS = [
  { label: "搜索对话", binding: "Ctrl+K" },
  { label: "折叠侧栏", binding: "Ctrl+B" },
  { label: "切换右侧面板", binding: "Ctrl+Alt+B" },
  { label: "切换底部面板", binding: "Ctrl+J" },
  { label: "打开开发者面板", binding: "Ctrl+Shift+D" },
  { label: "停止生成 / 关闭弹窗", binding: "Esc" },
];

export function ShortcutsPanel() {
  return (
    <div>
      <PanelTitle title="快捷键" description="常用操作的键盘绑定 (只读参考)" />

      <Section>
        {SHORTCUTS.map((s) => (
          <div
            key={s.label}
            className="px-4 py-3 flex items-center justify-between"
          >
            <span className="text-sm text-text-primary">{s.label}</span>
            <Kbd>{s.binding}</Kbd>
          </div>
        ))}
      </Section>
    </div>
  );
}

function Kbd({ children }: { children: React.ReactNode }) {
  return (
    <kbd className="inline-flex items-center px-2 h-6 rounded-md text-xs font-mono bg-canvas border border-border-default text-text-secondary">
      {children}
    </kbd>
  );
}
