import React, { useMemo } from 'react';
import { Box, Text } from 'ink';
import { theme } from './theme.js';

interface DiffRow {
  type: ' ' | '+' | '-' | '@';
  text: string;
  oldLine?: number;
  newLine?: number;
}

export function DiffView({
  diff,
  maxLines = 16,
  offset = 0,
  wordHighlight = true,
}: {
  diff: string;
  maxLines?: number;
  offset?: number;
  /** Highlight the changed words inside paired -/+ lines. */
  wordHighlight?: boolean;
}): React.JSX.Element {
  const rows = useMemo(() => parseDiff(diff), [diff]);
  const paired: Paired[] = useMemo(
    () => (wordHighlight ? pairChanges(rows) : rows.map((row) => ({ row }))),
    [rows, wordHighlight],
  );
  const visible = paired.slice(offset, offset + maxLines);
  const hidden = Math.max(0, paired.length - offset - visible.length);
  const nums = rows.flatMap((row) => [row.oldLine ?? 0, row.newLine ?? 0]);
  const width = Math.max(3, String(Math.max(...nums, 1)).length);

  return (
    <Box flexDirection="column">
      {offset > 0 ? <Text color={theme.faint}>↑ {offset} more lines</Text> : null}
      {visible.map((entry, index) => {
        const { row } = entry;
        if (row.type === '@') {
          return (
            <Text key={index} color={theme.faint} wrap="truncate">
              {row.text}
            </Text>
          );
        }
        const color = row.type === '+' ? theme.green : row.type === '-' ? theme.red : theme.muted;
        const oldLabel = row.oldLine ? String(row.oldLine).padStart(width) : ' '.repeat(width);
        const newLabel = row.newLine ? String(row.newLine).padStart(width) : ' '.repeat(width);
        return (
          <Box key={index}>
            <Text color={theme.faint}>
              {oldLabel} {newLabel}{' '}
            </Text>
            <Text color={color} wrap="truncate">
              {row.type === ' ' ? ' ' : row.type}
              {renderText(row.text, entry.old)}
            </Text>
          </Box>
        );
      })}
      {hidden > 0 ? (
        <Text color={theme.faint}>
          [+] {hidden} more line{hidden === 1 ? '' : 's'}
        </Text>
      ) : null}
    </Box>
  );
}

interface Paired {
  row: DiffRow;
  /** The unchanged 3-part split for word highlighting; middle part is emphasized. */
  old?: string;
}

function pairChanges(rows: DiffRow[]): Paired[] {
  const out: Paired[] = [];
  let i = 0;
  while (i < rows.length) {
    const row = rows[i]!;
    if (row.type === '-') {
      // Collect a run of removals followed by a run of additions and pair them.
      const removed: DiffRow[] = [];
      while (i < rows.length && rows[i]!.type === '-') {
        removed.push(rows[i]!);
        i += 1;
      }
      const added: DiffRow[] = [];
      while (i < rows.length && rows[i]!.type === '+') {
        added.push(rows[i]!);
        i += 1;
      }
      const pairs = Math.min(removed.length, added.length);
      for (let k = 0; k < pairs; k += 1) {
        const r = removed[k]!;
        const a = added[k]!;
        out.push({ row: r, old: changedMiddle(r.text, a.text) });
        out.push({ row: a, old: changedMiddle(a.text, r.text) });
      }
      for (let k = pairs; k < removed.length; k += 1) out.push({ row: removed[k]! });
      for (let k = pairs; k < added.length; k += 1) out.push({ row: added[k]! });
    } else {
      out.push({ row });
      i += 1;
    }
  }
  return out;
}

/** Return the middle (changed) slice of `text` relative to `other`, or undefined. */
function changedMiddle(text: string, other: string): string | undefined {
  let prefix = 0;
  const maxPrefix = Math.min(text.length, other.length);
  while (prefix < maxPrefix && text[prefix] === other[prefix]) prefix += 1;
  let suffix = 0;
  while (
    suffix < text.length - prefix &&
    suffix < other.length - prefix &&
    text[text.length - 1 - suffix] === other[other.length - 1 - suffix]
  ) {
    suffix += 1;
  }
  if (prefix === 0 && suffix === 0) return undefined;
  const middle = text.slice(prefix, text.length - suffix);
  if (middle.length === 0 || middle.length === text.length) return undefined;
  return middle;
}

function renderText(full: string, middle: string | undefined): React.ReactNode {
  if (!middle) return full;
  const start = full.indexOf(middle);
  if (start === -1) return full;
  return (
    <>
      {full.slice(0, start)}
      <Text inverse>{middle}</Text>
      {full.slice(start + middle.length)}
    </>
  );
}

export function diffRowCount(diff: string): number {
  return parseDiff(diff).length;
}

function parseDiff(diff: string): DiffRow[] {
  const rows: DiffRow[] = [];
  let oldLine = 0;
  let newLine = 0;

  for (const line of diff.replace(/\r/g, '').split('\n')) {
    if (line.startsWith('--- ') || line.startsWith('+++ ') || line.startsWith('\\ No newline')) continue;
    const hunk = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(line);
    if (hunk) {
      oldLine = Number(hunk[1]);
      newLine = Number(hunk[2]);
      rows.push({ type: '@', text: line });
      continue;
    }
    if (line.startsWith('+')) {
      rows.push({ type: '+', text: line.slice(1), newLine });
      newLine += 1;
    } else if (line.startsWith('-')) {
      rows.push({ type: '-', text: line.slice(1), oldLine });
      oldLine += 1;
    } else if (line.startsWith(' ')) {
      rows.push({ type: ' ', text: line.slice(1), oldLine, newLine });
      oldLine += 1;
      newLine += 1;
    } else if (line.length > 0) {
      rows.push({ type: ' ', text: line });
    }
  }

  return rows;
}
