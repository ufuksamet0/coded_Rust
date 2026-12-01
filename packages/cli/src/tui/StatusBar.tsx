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
}): React.JSX.Element {
  const total = inputTokens + outputTokens;
  const modeColor = mode.id === 'plan' ? theme.warning : theme.success;

  if (busy) {
    const label =
      status === 'permission'
        ? 'Waiting for approval'
        : status === 'tool'
          ? (running?.summary ?? 'Running a tool')
          : status === 'streaming'
            ? 'Writing'
            : 'Thinking';
    return (
      <Box marginTop={1} justifyContent="space-between" flexWrap="wrap">
        <Box>
          <Text color={theme.accent}>{spinner} </Text>
          <Text color={theme.text}>{label}</Text>
          <Text color={theme.faint}> · {formatDuration(elapsedMs)}</Text>
          {tokPerSec !== undefined && tokPerSec > 0 ? (
            <Text color={theme.faint}> · {tokPerSec.toFixed(0)} tok/s</Text>
          ) : null}
        </Box>
        <Text color={theme.faint}>ctrl+c stop · ctrl+p pause</Text>
      </Box>
    );
  }

  if (compact) {
    return (
      <Box marginTop={1} justifyContent="space-between">
        <Box>
          <Text color={modeColor}>●</Text>
          <Text color={theme.text} bold>
            {' '}
            {mode.name}
          </Text>
          {total > 0 ? (
            <>
              <Text color={theme.faint}> · </Text>
              <Text color={theme.muted}>{formatTokens(total)}</Text>
            </>
          ) : null}
        </Box>
        <Text color={theme.faint}>/help</Text>
      </Box>
    );
  }

  return (
    <Box marginTop={1} justifyContent="space-between" flexWrap="wrap">
      <Box>
        <Text color={modeColor}>●</Text>
        <Text color={theme.text} bold>
          {' '}
          {mode.name}
        </Text>
        <Text color={theme.faint}> · </Text>
        <Text color={theme.muted}>{shortenPath(model, 32)}</Text>
        {total > 0 ? (
          <>
            <Text color={theme.faint}> · </Text>
            <Text color={theme.muted}>{formatTokens(total)} tokens</Text>
          </>
        ) : null}
        {contextBudget ? (
          <>
            <Text color={theme.faint}> · </Text>
            <Text color={theme.muted}>ctx {contextBar(total, contextBudget)}</Text>
          </>
        ) : null}
        {lastTool ? (
          <>
            <Text color={theme.faint}> · </Text>
            <Text color={theme.muted}>
              {lastTool.summary} {formatDuration(lastTool.durationMs)}
            </Text>
          </>
        ) : null}
      </Box>
      <Text color={theme.faint}>enter send · shift+tab mode · /help</Text>
    </Box>
  );
}

function contextBar(used: number, budget: number): string {
  const width = 8;
  const ratio = Math.max(0, Math.min(1, budget > 0 ? used / budget : 0));
  const filled = Math.round(ratio * width);
  const percent = Math.round(ratio * 100);
  return `${formatTokens(used)}/${formatTokens(budget)} ${'▓'.repeat(filled)}${'░'.repeat(width - filled)} ${percent}%`;
}
