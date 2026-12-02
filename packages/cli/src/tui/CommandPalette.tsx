import React from 'react';
import { Box, Text, useStdout } from 'ink';
import type { CommandCategory, SlashCommand } from './commands.js';
import { theme } from './theme.js';

function categoryColor(category: CommandCategory): string {
  switch (category) {
    case 'Model':
      return theme.blue;
    case 'Ajan':
      return theme.purple;
    case 'Sohbet':
      return theme.green;
    case 'Oturum':
      return theme.cyan;
    case 'Proje':
      return theme.yellow;
    case 'Görünüm':
      return theme.muted;
    case 'Sistem':
      return theme.red;
  }
}

const NAME_WIDTH = 11;
const ARGS_WIDTH = 18;

/**
 * The `/` command palette. Renders above the composer as a bordered panel,
 * keeps the highlighted row in view, and adapts to narrow or short terminals.
 */
export function CommandPalette({
  commands,
  query,
  selected,
}: {
  commands: SlashCommand[];
  query: string;
  selected: number;
}): React.JSX.Element {
  const { stdout } = useStdout();
  const dims = stdout as unknown as { columns?: number; rows?: number };
  const columns = dims.columns ?? 100;
  const rows = dims.rows ?? 40;
  const maxVisible = Math.max(4, Math.min(10, rows - 26));
  const showArgs = columns >= 74;
  const showCategory = columns >= 104;
  const compactHint = columns < 86;

  const total = commands.length;
  const windowStart = Math.max(
    0,
    Math.min(selected - Math.floor(maxVisible / 2), total - maxVisible),
  );
  const visible = commands.slice(windowStart, windowStart + maxVisible);
  const active = Math.min(selected, Math.max(0, total - 1));

  return (
    <Box
      flexDirection="column"
      borderStyle="round"
      borderColor={theme.accentDim}
      backgroundColor={theme.panel}
      paddingX={1}
      marginBottom={1}
    >
      <Box justifyContent="space-between">
        <Box>
          <Text bold color={theme.accent}>
            ◈ Komutlar
          </Text>
          <Text color={theme.faint}>
            {' '}
            {total > 0 ? `${total} sonuç` : 'sonuç yok'}
          </Text>
        </Box>
        <Text color={query ? theme.accentSoft : theme.faint}>
          {query ? `/${query}` : 'tümü'}
        </Text>
      </Box>

      {total === 0 ? (
        <Box flexDirection="column" marginTop={1}>
          <Text color={theme.yellow}>Eşleşen komut yok.</Text>
          <Text color={theme.faint} wrap="truncate-end">
            {compactHint ? 'esc ile vazgeç' : `"${query}" için sonuç bulunamadı · esc ile vazgeç`}
          </Text>
        </Box>
      ) : (
        <Box flexDirection="column" marginTop={1}>
          {visible.map((command, index) => {
            const position = windowStart + index;
            const isActive = position === active;
            return (
              <Box key={command.name}>
                <Text color={isActive ? theme.accent : theme.faint}>{isActive ? '❯ ' : '  '}</Text>
                <Box width={NAME_WIDTH}>
                  <Text
                    bold={isActive}
                    color={isActive ? theme.accentSoft : theme.text}
                    wrap="truncate-end"
                  >
                    /{command.name}
                  </Text>
                </Box>
                {showArgs ? (
                  <Box width={ARGS_WIDTH}>
                    <Text color={theme.faint} wrap="truncate-end">
                      {command.args ?? ''}
                    </Text>
                  </Box>
                ) : null}
                <Box flexGrow={1}>
                  <Text
                    color={isActive ? theme.text : theme.muted}
                    wrap="truncate-end"
                  >
                    {command.description}
                  </Text>
                </Box>
                {showCategory ? (
                  <Text color={isActive ? categoryColor(command.category) : theme.faint}>
                    {'  '}
                    {command.category}
                  </Text>
                ) : null}
              </Box>
            );
          })}
        </Box>
      )}

      <Box justifyContent="space-between" marginTop={1}>
        <Text color={theme.faint} wrap="truncate-end">
          {total === 0
            ? '↑↓ gez · esc vazgeç'
            : compactHint
              ? '↑↓ gez · ⇥ tamamla · ⏎ çalıştır'
              : '↑↓ gez · ⇥ argüman · ⏎ çalıştır · esc vazgeç'}
        </Text>
        {total > 0 ? (
          <Text color={theme.faint}>
            {active + 1}/{total}
            {total > maxVisible ? ` · ↑↓` : ''}
          </Text>
        ) : null}
      </Box>
    </Box>
  );
}
