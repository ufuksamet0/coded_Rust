/**
 * Shared design tokens for every Coded frontend (terminal TUI and desktop).
 * Hex values are the single source of truth — see
 * packages/cli/src/tui/theme.ts and packages/desktop/src/renderer/styles.css.
 */
export interface ThemeTokens {
  accent: string;
  accentSoft: string;
  success: string;
  warning: string;
  error: string;
  text: string;
  muted: string;
  faint: string;
  border: string;
  codeBg: string;
}

export const darkThemeTokens: ThemeTokens = {
  accent: '#8b7cff',
  accentSoft: '#b8afff',
  success: '#5ee6a8',
  warning: '#ffcc66',
  error: '#ff6b81',
  text: '#e6edf3',
  muted: '#7d8590',
  faint: '#4d5560',
  border: '#30363d',
  codeBg: '#161b22',
};

export const lightThemeTokens: ThemeTokens = {
  accent: '#5b4bd6',
  accentSoft: '#4538b8',
  success: '#1a7f37',
  warning: '#9a6700',
  error: '#d1242f',
  text: '#1f2328',
  muted: '#59636e',
  faint: '#959da5',
  border: '#d0d7de',
  codeBg: '#f6f8fa',
};

export type ThemeName = 'dark' | 'light';
