import React from 'react';
import { Box, Text } from 'ink';
import type { ModeDefinition } from '@coded/core';
import { theme } from './theme.js';
import { shortenPath } from './format.js';

/** Top chrome: brand, section tabs and the active model/status. */
export function Header({
  version,
  model,
  mode,
  busy,
  compact,
  columns,
}: {
  version: string;
  model: string;
  mode: ModeDefinition;
  busy: boolean;
  compact: boolean;
  columns: number;
}): React.JSX.Element {
  const modeColor = mode.id === 'plan' ? theme.warning : theme.success;
  const showTabs = columns >= 100;
  const modelWidth = columns >= 120 ? 34 : 22;
  return (
    <Box
      flexDirection="row"
      justifyContent="space-between"
      alignItems="center"
      borderStyle="round"
      borderColor={theme.border}
      paddingX={1}
      height={3}
    >
      <Box flexDirection="row" alignItems="center">
        <Text color={theme.accent} bold>
          ◈
        </Text>
        <Text color={theme.text} bold>
          {' '}
          Coded
        </Text>
        <Text color={theme.faint}> v{version}</Text>
        {compact ? null : (
          <Box marginLeft={2} flexDirection="row">
            {showTabs ? (
              <>
                <Tab label="Sohbet" active />
                <Tab label="Modeller" />
                <Tab label="Oturumlar" />
                <Tab label="Yardım" />
              </>
            ) : null}
          </Box>
        )}
      </Box>
      <Box flexDirection="row" alignItems="center">
        <Text color={busy ? theme.accent : theme.success}>●</Text>
        <Text color={theme.text} wrap="truncate">
          {' '}
          {shortenPath(model, modelWidth)}
        </Text>
        <Text color={theme.faint}> · </Text>
        <Text color={modeColor} bold>
          {mode.name}
        </Text>
        {busy ? <Text color={theme.accent}> {busyGlyph()}</Text> : null}
      </Box>
    </Box>
  );
}

function Tab({ label, active }: { label: string; active?: boolean }): React.JSX.Element {
  return active ? (
    <Text backgroundColor={theme.accent} color={theme.panel} bold>
      {' '}
      {label}{' '}
    </Text>
  ) : (
    <Text color={theme.muted}> {label} </Text>
  );
}

function busyGlyph(): string {
  const frames = '⣾⣽⣻⢿⡿⣟⣯⣷';
  return frames[Math.floor(Date.now() / 120) % frames.length]!;
}
