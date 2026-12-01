import React, { useEffect, useState } from 'react';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { Box, Text, useInput, useStdin } from 'ink';
import type { PermissionAnswer, PermissionRequest } from '@coded/core';
import { DiffView, diffRowCount } from './DiffView.js';
import { localizeReason, localizeSummary, localizeWarning } from './format.js';
import { theme } from './theme.js';

const WINDOW = 12;
const CONFIRM_WORDS = ['evet', 'yes'];

export function PermissionPrompt({
  request,
  onAnswer,
}: {
  request: PermissionRequest;
  onAnswer: (answer: PermissionAnswer) => void;
}): React.JSX.Element {
  const [offset, setOffset] = useState(0);
  const [expanded, setExpanded] = useState(false);
  const [typed, setTyped] = useState('');
  const { stdin, setRawMode } = useStdin();
  const rows = request.diff ? diffRowCount(request.diff) : 0;
  const maxOffset = Math.max(0, rows - WINDOW);
  const dangerous = Boolean(request.warning);
  const filePath = typeof request.input.path === 'string' ? request.input.path : undefined;
  const canPreview = Boolean(request.diff) || Object.keys(request.input).length > 0;

  /** Open the pending action in $EDITOR (read-only review) and come back. */
  const openEditor = () => {
    if (!canPreview) return;
    const body =
      request.diff ??
      `${request.summary}\n\n${JSON.stringify(request.input, null, 2)}\n`;
    const temp = path.join(os.tmpdir(), `coded-review-${process.pid}-${Date.now()}.diff`);
    try {
      fs.writeFileSync(temp, body, 'utf8');
      const editor = process.env.VISUAL || process.env.EDITOR || (process.platform === 'win32' ? 'notepad' : 'vi');
      setRawMode(false);
      spawnSync(editor, [temp], { stdio: 'inherit', shell: process.platform === 'win32' });
      setRawMode(true);
    } catch {
      // An editor that cannot start must never swallow the approval prompt.
      try { setRawMode(true); } catch { /* ignore */ }
    } finally {
      try { fs.unlinkSync(temp); } catch { /* ignore */ }
    }
  };

  useEffect(() => {
    setOffset(0);
    setExpanded(false);
    setTyped('');
  }, [request]);

  useInput((input, key) => {
    if (key.escape) {
      onAnswer('deny');
      return;
    }
    if (key.ctrl && input === 'c') {
      onAnswer('deny');
      return;
    }
    if (input === 'd' || input === 'D') {
      setExpanded((current) => !current);
      return;
    }
    if (key.ctrl && input === 'e') {
      openEditor();
      return;
    }
    if (dangerous) {
      // Destructive actions need a typed confirmation, not a single keypress.
      if (key.return) {
        if (CONFIRM_WORDS.includes(typed.trim().toLowerCase())) onAnswer('allow');
        else setTyped('');
        return;
      }
      if (key.backspace || key.delete) {
        setTyped((current) => current.slice(0, -1));
        return;
      }
      if (input && !key.ctrl && !key.meta && !key.tab) {
        const printable = input.replace(/\r/g, '');
        if ([...printable].every((char) => char >= ' ')) setTyped((current) => (current + printable).slice(0, 12));
      }
      if (input === 'n' || input === 'N') {
        onAnswer('deny');
      }
      return;
    }
    if (key.upArrow) {
      setOffset((current) => Math.max(0, current - 1));
      return;
    }
    if (key.downArrow) {
      setOffset((current) => Math.min(maxOffset, current + 1));
      return;
    }
    if (key.pageUp) {
      setOffset((current) => Math.max(0, current - WINDOW));
      return;
    }
    if (key.pageDown) {
      setOffset((current) => Math.min(maxOffset + WINDOW, current + WINDOW));
      return;
    }
    if (input === 'e' || input === 'E') {
      openEditor();
      return;
    }
    if (input === 'y' || input === 'Y' || key.return) {
      onAnswer('allow');
      return;
    }
    if (input === 'a' || input === 'A') {
      onAnswer('always');
      return;
    }
    if (input === 'n' || input === 'N') {
      onAnswer('deny');
    }
  });

  return (
    <Box
      marginTop={1}
      flexDirection="column"
      borderStyle="round"
      borderColor={dangerous ? theme.error : theme.warning}
      paddingX={1}
    >
      <Box>
        <Text color={dangerous ? theme.error : theme.warning} bold>
          {dangerous ? 'Tehlikeli işlem' : 'Onay gerekli'}
        </Text>
        <Text color={theme.faint}> · {request.tool}</Text>
      </Box>
      <Box marginTop={1}>
        <Text color={theme.text}>{localizeSummary(request.summary)}</Text>
      </Box>
      {filePath ? <Text color={theme.muted}>{filePath}</Text> : null}
      {request.reason ? <Text color={theme.muted}>{localizeReason(request.reason)}</Text> : null}
      {request.warning ? (
        <Box marginTop={1}>
          <Text color={theme.error}>⚠ {localizeWarning(request.warning)}</Text>
        </Box>
      ) : null}
      {request.diff ? (
        <Box marginTop={1} flexDirection="column">
          <DiffView diff={request.diff} maxLines={expanded ? 200 : WINDOW} offset={expanded ? 0 : offset} />
          {rows > WINDOW && !expanded ? (
            <Text color={theme.faint}>↑/↓ kaydır · d genişlet ({rows} satır)</Text>
          ) : null}
          {expanded ? <Text color={theme.faint}>d daralt</Text> : null}
        </Box>
      ) : null}
      {dangerous ? (
        <Box marginTop={1} flexDirection="column">
          <Text color={theme.text}>
            İzin vermek için <Text bold>evet</Text> yaz + Enter, reddetmek için{' '}
            <Text bold>n</Text> veya Esc.
          </Text>
          <Text color={theme.faint}>Ctrl+E bunu incelemek üzere $EDITOR'de açar.</Text>
          <Box>
            <Text color={theme.accent}>❯ </Text>
            <Text color={theme.text}>{typed}</Text>
            <Text inverse> </Text>
          </Box>
        </Box>
      ) : (
        <Box marginTop={1}>
          <Text>
            <Text color={theme.success} bold>
              y
            </Text>
            <Text color={theme.muted}> izin ver · </Text>
            <Text color={theme.accent} bold>
              a
            </Text>
            <Text color={theme.muted}> oturum boyunca · </Text>
            <Text color={theme.error} bold>
              n
            </Text>
            <Text color={theme.muted}> reddet · </Text>
            <Text color={theme.muted}>d diff · e editör</Text>
          </Text>
        </Box>
      )}
    </Box>
  );
}
