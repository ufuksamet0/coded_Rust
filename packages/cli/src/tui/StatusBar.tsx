import React from 'react';
import { Box, Text } from 'ink';
import type { ModeDefinition } from '@coded/core';
import { theme } from './theme.js';
import { formatDuration, formatTokens, shortenPath } from './format.js';
import type { RunningTool } from './types.js';

export function StatusBar({
  mode,
  model,
  inputTokens,
  outputTokens,
  busy,
  status,
  running,
  elapsedMs,
  spinner,
  tokPerSec,
  contextBudget,
  lastTool,
  compact,
  projectName,
  stackLabel,
  columns,
}: {
  mode: ModeDefinition;
  model: string;
  inputTokens: number;
  outputTokens: number;
  busy: boolean;
  status: 'idle' | 'thinking' | 'streaming' | 'tool' | 'permission';
  running?: RunningTool;
  elapsedMs: number;
  spinner: string;
  /** Tokens/second measured for the current turn. */
  tokPerSec?: number;
  /** Context window size for the usage bar. */
  contextBudget?: number;
  /** Last finished tool, for its duration. */
  lastTool?: { summary: string; durationMs: number };
  /** Narrow terminals (<80 cols): hide secondary hints. */
  compact?: boolean;
  projectName?: string;
  stackLabel?: string;
  columns?: number;
}): React.JSX.Element {
  const total = inputTokens + outputTokens;
  const width = columns ?? 120;
  const showStack = width >= 116;
  const showLastTool = width >= 150;
  const showHints = width >= 104;

  if (busy) {
    const label =
      status === 'permission'
        ? 'Onay bekliyor'
        : status === 'tool'
          ? shortenPath((running?.summary ?? 'Araç çalışıyor'), 26)
          : status === 'streaming'
            ? 'Yazıyor'
            : 'Düşünüyor';
    return (
      <Box justifyContent="space-between" paddingX={1} height={1}>
        <Box>
          <Text backgroundColor={theme.accent} color={theme.panel} bold>
            {' '}
            {spinner} {label}{' '}
          </Text>
          <Text color={theme.faint}> {formatDuration(elapsedMs)}</Text>
          {tokPerSec !== undefined && tokPerSec > 0 ? (
            <Text color={theme.accent}> · {tokPerSec.toFixed(0)} tok/s</Text>
          ) : null}
          {total > 0 ? <Text color={theme.faint}> · {formatTokens(total)} token</Text> : null}
        </Box>
        <Text color={theme.faint}>ctrl+c durdur · ctrl+p duraklat</Text>
      </Box>
    );
  }

  if (compact) {
    return (
      <Box justifyContent="space-between" paddingX={1} height={1}>
        <Box>
          <Text backgroundColor={theme.success} color={theme.panel} bold>
            {' '}
            Hazır{' '}
          </Text>
          <Text color={theme.text}> {mode.name}</Text>
          {total > 0 ? <Text color={theme.faint}> · {formatTokens(total)}</Text> : null}
        </Box>
        <Text color={theme.faint}>/help</Text>
      </Box>
    );
  }

  return (
    <Box justifyContent="space-between" paddingX={1} height={1} overflow="hidden">
      <Box>
        <Text backgroundColor={theme.success} color={theme.panel} bold>
          {' '}
          ● Hazır{' '}
        </Text>
        {projectName ? (
          <>
            <Text color={theme.faint}> │ </Text>
            <Text color={theme.text} wrap="truncate">
              {shortenPath(projectName, 18)}
            </Text>
          </>
        ) : null}
        <Text color={theme.faint}> │ </Text>
        <Text color={mode.id === 'plan' ? theme.warning : theme.accent} bold>
          {mode.name}
        </Text>
        {showStack && stackLabel ? (
          <>
            <Text color={theme.faint}> │ </Text>
            <Text color={theme.muted} wrap="truncate">
              {stackLabel}
            </Text>
          </>
        ) : null}
        {contextBudget ? (
          <>
            <Text color={theme.faint}> │ </Text>
            <Text color={theme.muted}>
              ctx {formatTokens(total)}/{formatTokens(contextBudget)}
            </Text>
            <Text color={theme.accent}> {contextBar(total, contextBudget, 6)}</Text>
          </>
        ) : null}
        {showLastTool && lastTool ? (
          <>
            <Text color={theme.faint}> │ </Text>
            <Text color={theme.muted} wrap="truncate">
              {shortenPath(lastTool.summary, 22)} {formatDuration(lastTool.durationMs)}
            </Text>
          </>
        ) : null}
      </Box>
      <Text color={theme.faint} wrap="truncate">
        {showHints ? '/ komutlar · @ dosya · shift+tab mod' : '/help'}
      </Text>
    </Box>
  );
}

function contextBar(used: number, budget: number, width: number): string {
  const ratio = Math.max(0, Math.min(1, budget > 0 ? used / budget : 0));
  const filled = Math.round(ratio * width);
  return `${'▰'.repeat(filled)}${'▱'.repeat(Math.max(0, width - filled))}`;
}
