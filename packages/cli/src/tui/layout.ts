import type { TranscriptItem } from './types.js';

/**
 * Rough terminal-row estimate for a transcript item. Ink cannot measure a
 * component before rendering it, so the dashboard uses this to decide how
 * much history fits in the pane. Over-estimating is safe: it only trims a
 * line from the top.
 */
export function estimateHeight(item: TranscriptItem, width: number): number {
  const usable = Math.max(16, width);
  switch (item.type) {
    case 'banner':
      return 6;
    case 'user':
      return 4 + wrapCount(item.text, usable - 6);
    case 'assistant':
      return 3 + wrapCount(item.text, usable - 4);
    case 'tool': {
      const outputLines = item.output ? item.output.replace(/\r/g, '').split('\n').length : 0;
      const diffLines = item.diff ? item.diff.replace(/\r/g, '').split('\n').length : 0;
      return 2 + Math.min(4, outputLines) + (diffLines > 0 ? Math.min(10, diffLines) + 1 : 0);
    }
    case 'notice':
      return 2 + wrapCount(item.text, usable - 4);
    case 'error':
      return 4 + wrapCount(item.text, usable - 6);
    default:
      return 3;
  }
}

/** Number of rows the tail of the transcript needs. */
export function estimateTailHeight(
  items: TranscriptItem[],
  width: number,
  limit: number,
): number {
  let used = 0;
  for (let index = items.length - 1; index >= 0 && used < limit; index -= 1) {
    used += estimateHeight(items[index]!, width);
  }
  return used;
}

/**
 * Pick the newest items that fit in `height` rows, optionally leaving
 * `scrollBack` items out of the view. Newest content always sits at the
 * bottom of the pane.
 */
export function windowItems(
  items: TranscriptItem[],
  width: number,
  height: number,
  scrollBack: number,
): { visible: TranscriptItem[]; hiddenAbove: number; scrolled: boolean } {
  const end = Math.max(0, items.length - Math.max(0, scrollBack));
  if (end === 0) return { visible: [], hiddenAbove: 0, scrolled: false };
  let used = 0;
  let start = end;
  while (start > 0) {
    const next = estimateHeight(items[start - 1]!, width);
    if (used + next > height && start < end) break;
    used += next;
    start -= 1;
  }
  return {
    visible: items.slice(start, end),
    hiddenAbove: start,
    scrolled: end < items.length,
  };
}

function wrapCount(text: string, width: number): number {
  const columns = Math.max(8, width);
  return text.split('\n').reduce((total, line) => {
    const length = line.replace(/\u001b\[[0-9;?]*[A-Za-z]/g, '').length;
    return total + Math.max(1, Math.ceil(length / columns));
  }, 0);
}
