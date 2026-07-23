import { PanelTitle, Section, Row } from "./_shared";
import { Pill } from "@/shared/ui/Pill";
import { BrandLogo } from "@/shared/icons/BrandLogo";

const REPO_URL = "https://github.com/vanbanana/Coco";
const LICENSE_TEXT = `MIT License

Copyright (c) 2026 Coco contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`;

const DEPENDENCIES = [
  "React 18 · TypeScript · Vite 6",
  "Tauri 2 · Rust 2021",
  "Tailwind CSS · Phosphor Icons",
  "xterm.js · Zustand · @incremark",
  "portable-pty · rusqlite · rmcp",
];

export function AboutPanel() {
  return (
    <div>
      <PanelTitle title="关于" />

      <div className="rounded-lg border border-border-subtle bg-elevated p-6 mb-6 flex items-center gap-4">
        <span className="text-brand">
          <BrandLogo size={36} />
        </span>
        <div className="flex-1 min-w-0">
          <div className="text-base font-semibold text-text-primary">
            Coco
          </div>
          <div className="text-xs text-text-tertiary mt-0.5 font-mono">
            v1.0.0 · demo 1.0 · 2026-06-04
          </div>
        </div>
        <Pill tone="neutral">自动更新暂未规划</Pill>
      </div>

      <Section title="资源">
        <Row
          label="项目主页"
          description={REPO_URL}
          control={
            <CopyButton text={REPO_URL} label="复制链接" />
          }
        />
        <Row
          label="许可证"
          description="MIT License · 点击查看完整文本"
          control={
            <CopyButton text={LICENSE_TEXT} label="查看" />
          }
        />
        <Row
          label="第三方依赖"
          description={DEPENDENCIES.join(" · ")}
          control={<Pill tone="success">已列出</Pill>}
        />
      </Section>
    </div>
  );
}

function CopyButton({ text, label }: { text: string; label: string }) {
  return (
    <button
      onClick={() => {
        void navigator.clipboard.writeText(text).catch(() => {});
      }}
      className="h-8 px-3 rounded-md text-xs bg-input-bg border border-border-default text-text-secondary hover:bg-hover hover:text-text-primary transition-colors focus-ring"
    >
      {label}
    </button>
  );
}
