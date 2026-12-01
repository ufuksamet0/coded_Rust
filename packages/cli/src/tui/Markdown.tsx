import React, { useMemo, type ReactNode } from 'react';
import { Box, Text } from 'ink';
import { highlight } from 'cli-highlight';
import { theme } from './theme.js';

type Block =
  | { kind: 'code'; lang: string; lines: string[] }
  | { kind: 'heading'; level: number; text: string }
  | { kind: 'bullet'; marker: string; depth: number; text: string; task?: 'todo' | 'done' }
  | { kind: 'quote'; text: string }
  | { kind: 'rule' }
  | { kind: 'table'; headers: string[]; rows: string[][] }
  | { kind: 'para'; lines: string[] }
  | { kind: 'blank' };

function isSpecial(line: string): boolean {
  return (
    line.trimStart().startsWith('```') ||
    /^#{1,6}\s/.test(line) ||
    /^\s*([-*+]|\d+[.)])\s+/.test(line) ||
    /^>\s?/.test(line) ||
    /^\s*([-*_])\1{2,}\s*$/.test(line) ||
    isTableRow(line)
  );
}

function isTableRow(line: string): boolean {
  const trimmed = line.trim();
  return trimmed.startsWith('|') && trimmed.endsWith('|') && trimmed.includes('|', 1);
}

function isTableDelimiter(line: string): boolean {
  const trimmed = line.trim();
  if (!isTableRow(trimmed)) return false;
  return trimmed
    .split('|')
    .slice(1, -1)
    .every((cell) => /^:?-+:?$/.test(cell.trim()));
}

function splitTableRow(line: string): string[] {
  return line
    .trim()
    .split('|')
    .slice(1, -1)
    .map((cell) => cell.trim());
}

export function Markdown({ text }: { text: string }): React.JSX.Element {
  const blocks = useMemo(() => parseBlocks(text), [text]);
  return (
    <Box flexDirection="column">
      {blocks.map((block, index) => renderBlock(block, index))}
    </Box>
  );
}

function parseBlocks(input: string): Block[] {
  const lines = input.replace(/\r\n/g, '\n').split('\n');
  const blocks: Block[] = [];
  let i = 0;

  while (i < lines.length) {
    const line = lines[i]!;

    if (line.trimStart().startsWith('```')) {
      const lang = line.trim().slice(3).trim();
      const code: string[] = [];
      i += 1;
      while (i < lines.length && !lines[i]!.trimStart().startsWith('```')) {
        code.push(lines[i]!);
        i += 1;
      }
      i += 1;
      blocks.push({ kind: 'code', lang, lines: code });
      continue;
    }

    if (line.trim() === '') {
      blocks.push({ kind: 'blank' });
      i += 1;
      continue;
    }

    const heading = /^(#{1,6})\s+(.*)$/.exec(line);
    if (heading) {
      blocks.push({ kind: 'heading', level: heading[1]!.length, text: heading[2]! });
      i += 1;
      continue;
    }

    if (/^\s*([-*_])\1{2,}\s*$/.test(line)) {
      blocks.push({ kind: 'rule' });
      i += 1;
      continue;
    }

    const bullet = /^(\s*)([-*+]|\d+[.)])\s+(.*)$/.exec(line);
    if (bullet) {
      const body = bullet[3]!;
      const task = /^\[ \]\s+/.test(body) ? 'todo' : /^\[[xX]\]\s+/.test(body) ? 'done' : undefined;
      const text = task ? body.replace(/^\[[ xX]\]\s+/, '') : body;
      blocks.push({
        kind: 'bullet',
        marker: bullet[2]!,
        depth: Math.floor(bullet[1]!.length / 2),
        text,
        ...(task ? { task } : {}),
      });
      i += 1;
      continue;
    }

    if (isTableRow(line) && i + 1 < lines.length && isTableDelimiter(lines[i + 1]!)) {
      const headers = splitTableRow(line);
      i += 2;
      const rows: string[][] = [];
      while (i < lines.length && isTableRow(lines[i]!)) {
        rows.push(splitTableRow(lines[i]!));
        i += 1;
      }
      blocks.push({ kind: 'table', headers, rows });
      continue;
    }

    const quote = /^>\s?(.*)$/.exec(line);
    if (quote) {
      const quoteLines = [quote[1]!];
      i += 1;
      while (i < lines.length && /^>\s?/.test(lines[i]!)) {
        quoteLines.push(lines[i]!.replace(/^>\s?/, ''));
        i += 1;
      }
      blocks.push({ kind: 'quote', text: quoteLines.join('\n') });
      continue;
    }

    const paragraph: string[] = [line];
    i += 1;
    while (i < lines.length && lines[i]!.trim() !== '' && !isSpecial(lines[i]!)) {
      paragraph.push(lines[i]!);
      i += 1;
    }
    blocks.push({ kind: 'para', lines: paragraph });
  }

  return blocks;
}

function renderBlock(block: Block, index: number): ReactNode {
  switch (block.kind) {
    case 'blank':
      return <Box key={index} height={1} />;
    case 'rule':
      return (
        <Text key={index} color={theme.faint}>
          {'─'.repeat(36)}
        </Text>
      );
    case 'heading': {
      const color = block.level === 1 ? theme.accentSoft : block.level === 2 ? theme.text : theme.muted;
      return (
        <Box key={index} marginTop={block.level <= 2 ? 1 : 0}>
          <Text bold color={color}>
            {block.text}
          </Text>
        </Box>
      );
    }
    case 'bullet': {
      const marker =
        block.task === 'done' ? '☑' : block.task === 'todo' ? '☐' : block.marker === '-' || block.marker === '*' || block.marker === '+' ? '•' : block.marker;
      return (
        <Box key={index} paddingLeft={block.depth * 2}>
          <Text color={block.task ? theme.success : theme.accent}>{marker} </Text>
          <Text color={block.task === 'done' ? theme.muted : theme.text}>{renderInline(block.text, `${index}`)}</Text>
        </Box>
      );
    }
    case 'quote':
      return (
        <Box key={index} borderStyle="single" borderTop={false} borderBottom={false} borderRight={false} borderLeftColor={theme.faint} paddingLeft={1}>
          <Text color={theme.muted} italic>
            {renderInline(block.text, `${index}`)}
          </Text>
        </Box>
      );
    case 'table':
      return <TableBlock key={index} headers={block.headers} rows={block.rows} />;
    case 'code': {
      const highlighted = highlightCode(block.lines.join('\n'), block.lang);
      return (
        <Box
          key={index}
          flexDirection="column"
          borderStyle="single"
          borderTop={false}
          borderBottom={false}
          borderRight={false}
          borderLeftColor={theme.border}
          paddingLeft={1}
          marginY={1}
        >
          {block.lang ? (
            <Text color={theme.faint} dimColor>
              {block.lang}
            </Text>
          ) : null}
          {highlighted.split('\n').map((line, lineIndex) => (
            <Text key={lineIndex} wrap="truncate">
              {line}
            </Text>
          ))}
        </Box>
      );
    }
    case 'para':
      return (
        <Text key={index} color={theme.text}>
          {renderInline(block.lines.join('\n'), `${index}`)}
        </Text>
      );
    default:
      return null;
  }
}

export function renderInline(text: string, keyPrefix = 'in'): ReactNode[] {
  const pattern = /(`[^`\n]+`|\*\*[^*\n]+\*\*|__[^_\n]+__|\*[^*\n]+\*|_[^_\n]+_|\[[^\]\n]+\]\([^)\n]+\))/g;
  const nodes: ReactNode[] = [];
  let last = 0;
  let match: RegExpExecArray | null;
  let index = 0;

  while ((match = pattern.exec(text)) !== null) {
    if (match.index > last) nodes.push(text.slice(last, match.index));
    const token = match[0]!;
    const key = `${keyPrefix}-${index}`;
    index += 1;

    if (token.startsWith('`')) {
      nodes.push(
        <Text key={key} color={theme.cyan}>
          {token.slice(1, -1)}
        </Text>,
      );
    } else if (token.startsWith('**') || token.startsWith('__')) {
      nodes.push(
        <Text key={key} bold>
          {token.slice(2, -2)}
        </Text>,
      );
    } else if (token.startsWith('[')) {
      const link = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(token);
      nodes.push(
        <Text key={key}>
          <Text color={theme.blue} underline>
            {link?.[1] ?? token}
          </Text>
          <Text color={theme.faint}> ({link?.[2] ?? ''})</Text>
        </Text>,
      );
    } else {
      nodes.push(
        <Text key={key} italic>
          {token.slice(1, -1)}
        </Text>,
      );
    }
    last = match.index + token.length;
  }

  if (last < text.length) nodes.push(text.slice(last));
  return nodes;
}

function TableBlock({ headers, rows }: { headers: string[]; rows: string[][] }): ReactNode {
  const columns = headers.length;
  const widths = headers.map((header, index) => {
    let max = header.length;
    for (const row of rows) max = Math.max(max, (row[index] ?? '').length);
    return Math.min(max, 40);
  });
  const seg = (left: string, join: string, right: string): string =>
    `${left}${widths.map((width) => '─'.repeat(width + 2)).join(join)}${right}`;
  const top = seg('┌', '┬', '┐');
  const mid = seg('├', '┼', '┤');
  const bottom = seg('└', '┴', '┘');
  const formatRow = (cells: string[]): string =>
    `│ ${cells
      .map((cell, index) => (cell ?? '').slice(0, widths[index]).padEnd(widths[index]!))
      .join(' │ ')} │`;

  return (
    <Box flexDirection="column" marginY={1}>
      <Text color={theme.line}>{top}</Text>
      <Text>
        <Text color={theme.accentSoft} bold>
          {formatRow(headers)}
        </Text>
      </Text>
      <Text color={theme.line}>{mid}</Text>
      {rows.slice(0, 20).map((row, index) => (
        <Text key={index} color={theme.text}>
          {formatRow(Array.from({ length: columns }, (_, i) => row[i] ?? ''))}
        </Text>
      ))}
      {rows.length > 20 ? (
        <Text color={theme.faint}>
          … {rows.length - 20} satır daha
        </Text>
      ) : null}
      <Text color={theme.line}>{bottom}</Text>
    </Box>
  );
}

/** Syntax-highlight a code fence; falls back to plain text on any failure. */
function highlightCode(source: string, lang: string): string {
  if (!source.trim()) return source;
  if (process.env.NO_COLOR) return source;
  try {
    return highlight(source, { language: lang || 'plaintext', ignoreIllegals: true });
  } catch {
    return source;
  }
}
