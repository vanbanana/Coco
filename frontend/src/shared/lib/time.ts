/**
 * 把 ISO timestamp 列表按 "Today / Yesterday / This Week / This Month / Older"
 * 分组,用于 Sidebar 会话列表.
 */

export type TimeBucket = "today" | "yesterday" | "thisWeek" | "thisMonth" | "older";

export const BUCKET_LABELS: Record<TimeBucket, string> = {
  today: "今天",
  yesterday: "昨天",
  thisWeek: "本周",
  thisMonth: "本月",
  older: "更早",
};

const DAY_MS = 24 * 60 * 60 * 1000;

export function bucketOf(timestamp: string | number, now = Date.now()): TimeBucket {
  const t = typeof timestamp === "string" ? new Date(timestamp).getTime() : timestamp;
  const diff = now - t;
  const today0 = new Date(now);
  today0.setHours(0, 0, 0, 0);
  const t0 = today0.getTime();

  if (t >= t0) return "today";
  if (t >= t0 - DAY_MS) return "yesterday";
  if (diff <= 7 * DAY_MS) return "thisWeek";
  if (diff <= 30 * DAY_MS) return "thisMonth";
  return "older";
}

export function formatRelative(timestamp: string | number, now = Date.now()): string {
  const t = typeof timestamp === "string" ? new Date(timestamp).getTime() : timestamp;
  const diff = Math.max(0, now - t);
  const m = Math.floor(diff / 60_000);
  if (m < 1) return "刚刚";
  if (m < 60) return `${m} 分钟前`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h} 小时前`;
  const d = Math.floor(h / 24);
  if (d < 30) return `${d} 天前`;
  const date = new Date(t);
  return `${date.getMonth() + 1}/${date.getDate()}`;
}

/** 群组化 + 保持组内倒序 (新 -> 旧). */
export function groupByBucket<T extends { updatedAt: string }>(
  items: T[],
  now = Date.now(),
): Array<{ bucket: TimeBucket; items: T[] }> {
  const buckets: Record<TimeBucket, T[]> = {
    today: [],
    yesterday: [],
    thisWeek: [],
    thisMonth: [],
    older: [],
  };
  for (const it of items) {
    buckets[bucketOf(it.updatedAt, now)].push(it);
  }
  const order: TimeBucket[] = ["today", "yesterday", "thisWeek", "thisMonth", "older"];
  return order
    .map((b) => ({ bucket: b, items: buckets[b] }))
    .filter((g) => g.items.length > 0);
}

/**
 * 按 `createdAt` 的本地日期 (YYYY-MM-DD) 分组,用于"无项目"会话列表的日期归组.
 *
 * 与 `groupByBucket` 的区别:
 *   - `groupByBucket` 用语义桶 (今天/昨天/本周...) + `updatedAt`, 适合"最近活动".
 *   - `groupByDate` 用字面日期 + `createdAt`, 适合"按天归档" - 一个会话的归属日
 *     不随每条消息变化, 稳定可靠.
 *
 * 组顺序: 日期倒序 (今天在最上). 组内保持传入顺序 (调用方应已按 updatedAt 倒序).
 */
export function groupByDate<T extends { createdAt: string }>(
  items: T[],
): Array<{ date: string; items: T[] }> {
  const groups = new Map<string, T[]>();
  for (const it of items) {
    const key = toDateKey(it.createdAt);
    const arr = groups.get(key);
    if (arr) arr.push(it);
    else groups.set(key, [it]);
  }
  return [...groups.entries()]
    .sort((a, b) => (a[0] < b[0] ? 1 : -1))
    .map(([date, groupItems]) => ({ date, items: groupItems }));
}

/**
 * 把 ISO 时间戳转成本地日期键 `YYYY-MM-DD` (零填充). 无效输入回退到今天.
 */
export function toDateKey(timestamp: string | number | Date): string {
  const d = new Date(timestamp);
  if (Number.isNaN(d.getTime())) {
    return new Date().toISOString().slice(0, 10);
  }
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

/**
 * 日期键是否是"今天" (本地时区). 用于侧栏给今天的分组加"今天"标注.
 */
export function isTodayKey(dateKey: string, now: Date = new Date()): boolean {
  return dateKey === toDateKey(now);
}
