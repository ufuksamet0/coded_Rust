import React from 'react';
import { execFileSync } from 'node:child_process';
import { Box, Text } from 'ink';
import type { TranscriptItem } from './types.js';
import { Markdown } from './Markdown.js';
import { DiffView } from './DiffView.js';
import { theme } from './theme.js';
import { formatDuration, shortenPath, shortenWorkspace } from './format.js';

export function TranscriptEntry({
  item,
  verbose = false,
}: {
  item: TranscriptItem;
  verbose?: boolean;
}): React.JSX.Element | null {
  switch (item.type) {
    case 'banner':
      return <Banner workspace={item.workspace} model={item.model} version={item.version} />;
    case 'user':
      return (
        <Box flexDirection="column" marginTop={1}>
          <Box>
            <Text color={theme.accent} bold>
              ▣{' '}
            </Text>
            <Text color={theme.text} bold>
              Sen
            </Text>
            <Text color={theme.faint}> {formatClock(item.at)}</Text>
          </Box>
          <Box
            borderStyle="round"
            borderColor={theme.border}
            paddingX={1}
            marginTop={0}
            flexDirection="column"
          >
            <Text color={theme.text}>{item.text}</Text>
          </Box>
        </Box>
      );
    case 'assistant':
      return (
        <Box marginTop={1} flexDirection="column">
          <Box>
            <Text color={theme.accent} bold>
              ◈{' '}
            </Text>
            <Text color={theme.text} bold>
              Coded
            </Text>
            <Text color={theme.faint}> {formatClock(item.at)}</Text>
          </Box>
          <Markdown text={item.text} />
        </Box>
      );
    case 'tool':
      return <ToolEntry item={item} verbose={verbose} />;
    case 'notice': {
      const color =
        item.tone === 'success' ? theme.success : item.tone === 'warning' ? theme.warning : theme.muted;
      return (
        <Box marginTop={1} paddingLeft={1}>
          <Text color={color}>ℹ {item.text}</Text>
        </Box>
      );
    }
    case 'error':
      return (
        <Box
          marginTop={1}
          flexDirection="column"
          borderStyle="round"
          borderColor={theme.error}
          paddingX={1}
        >
          <Text color={theme.error} bold>
            Hata
          </Text>
          <Text color={theme.text}>{item.text}</Text>
          {item.hint ? <Text color={theme.muted}>{item.hint}</Text> : null}
        </Box>
      );
    default:
      return null;
  }
}

function ToolEntry({
  item,
  verbose,
}: {
  item: Extract<TranscriptItem, { type: 'tool' }>;
  verbose: boolean;
}): React.JSX.Element {
  const icon = item.status === 'error' ? '✗' : '✓';
  const iconColor = item.status === 'error' ? theme.error : theme.success;
  const showDiff = Boolean(item.diff);
  const output = item.output?.trim() ? item.output : undefined;
  // run_command output keeps its $ header stripped; read tools show numbered lines.
  const errorOutput = item.status === 'error' ? output : undefined;
  const displayOutput =
    !showDiff && !errorOutput && output
      ? item.name === 'run_command'
        ? stripCommandHeader(output)
        : output
      : undefined;
  const detailLines = verbose ? 200 : 4;
  const errorBlock = errorOutput ? clipLines(errorOutput, detailLines) : undefined;
  const outputBlock = displayOutput ? clipLines(displayOutput, detailLines) : undefined;

  return (
    <Box marginTop={1} flexDirection="column">
      <Box>
        <Text color={iconColor}>{icon} </Text>
        <Text color={theme.text}>{item.summary}</Text>
        {item.stats ? <Text color={theme.faint}> · {item.stats}</Text> : null}
        {item.durationMs !== undefined ? (
          <Text color={theme.faint}> · {formatDuration(item.durationMs)}</Text>
        ) : null}
        <Text color={theme.faint}> {formatClock(item.at)}</Text>
      </Box>
      {item.diff ? (
        <Box marginTop={0} paddingLeft={2}>
          <DiffView diff={item.diff} maxLines={verbose ? 200 : 10} />
        </Box>
      ) : null}
      {errorBlock ? (
        <Box marginTop={0} paddingLeft={2} flexDirection="column">
          <Text color={theme.error}>{errorBlock.text}</Text>
          {errorBlock.hidden > 0 ? (
            <Text color={theme.faint}>… {errorBlock.hidden} satır daha · alt+d</Text>
          ) : null}
        </Box>
      ) : null}
      {outputBlock ? (
        <Box marginTop={0} paddingLeft={2} flexDirection="column">
          <Text color={theme.muted}>{outputBlock.text}</Text>
          {outputBlock.hidden > 0 ? (
            <Text color={theme.faint}>… {outputBlock.hidden} satır daha · alt+d</Text>
          ) : null}
        </Box>
      ) : null}
    </Box>
  );
}

/** Take the first `limit` lines and report how many were left out. */
function clipLines(text: string, limit: number): { text: string; hidden: number } {
  const lines = text.replace(/\r/g, '').split('\n');
  if (lines.length <= limit) return { text: lines.join('\n'), hidden: 0 };
  return { text: lines.slice(0, limit).join('\n'), hidden: lines.length - limit };
}

function stripCommandHeader(output: string): string {
  const lines = output.split('\n');
  if (lines[0]?.startsWith('$ ')) lines.shift();
  if (lines[0]?.startsWith('exit code:')) lines.shift();
  while (lines[0] === '') lines.shift();
  return lines.join('\n');
}

export function Banner({
  workspace,
  model,
  version,
}: {
  workspace: string;
  model: string;
  version: string;
}): React.JSX.Element {
  const branch = getGitBranch(workspace);
  return (
    <Box flexDirection="column" marginBottom={1}>
      <Box>
        <Text color={theme.accent} bold>
          ◆ coded
        </Text>
        <Text color={theme.faint}> v{version}</Text>
        <Text color={theme.faint}> · </Text>
        <Text color={theme.muted}>{shortenWorkspace(workspace)}</Text>
        {branch ? (
          <>
            <Text color={theme.faint}> · </Text>
            <Text color={theme.cyan}>⑂ {branch}</Text>
          </>
        ) : null}
      </Box>
      <Text color={theme.faint}>
        Ne geliştirmek istiyorsun? · <Text color={theme.muted}>/</Text> komutlar ·{' '}
        <Text color={theme.muted}>@</Text> dosya · <Text color={theme.muted}>shift+tab</Text> mod
      </Text>
      <Text color={theme.faint}>
        Model: <Text color={theme.muted}>{shortenPath(model, 44)}</Text>
      </Text>
    </Box>
  );
}

export function formatClock(at?: number): string {
  const date = at ? new Date(at) : new Date();
  return `${String(date.getHours()).padStart(2, '0')}:${String(date.getMinutes()).padStart(2, '0')}`;
}

let cachedBranch: { workspace: string; branch: string | undefined } | undefined;

export function getGitBranch(workspace: string): string | undefined {
  if (cachedBranch?.workspace === workspace) return cachedBranch.branch;
  let branch: string | undefined;
  try {
    // Synchronous one-shot; runs once per workspace.
    branch =
      execFileSync('git', ['rev-parse', '--abbrev-ref', 'HEAD'], {
        cwd: workspace,
        encoding: 'utf8',
        timeout: 2000,
        stdio: ['ignore', 'pipe', 'ignore'],
      })
        .trim()
        .slice(0, 40) || undefined;
    if (branch === 'HEAD') branch = undefined;
  } catch {
    branch = undefined;
  }
  cachedBranch = { workspace, branch };
  return branch;
}
