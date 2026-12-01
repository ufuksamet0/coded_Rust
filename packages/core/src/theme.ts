/**
 * Shared design tokens for every Coded frontend (terminal TUI and desktop).
 * Hex values are the single source of truth — see
 * packages/cli/src/tui/theme.ts and packages/desktop/src/renderer/styles.css.
 *
 * The palette follows the "violet studio" look: near-black navy surfaces,
 * violet accents and mint-green status dots.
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
  accent: '#a78bfa',
  accentSoft: '#c4b5fd',
  success: '#34d399',
  warning: '#fbbf24',
  error: '#fb7185',
  text: '#ece9f7',
  muted: '#a79fc4',
  faint: '#6f6788',
  border: '#3a2f63',
  codeBg: '#141322',
};

export const lightThemeTokens: ThemeTokens = {
  accent: '#7c3aed',
  accentSoft: '#6d28d9',
  success: '#059669',
  warning: '#b45309',
  error: '#e11d48',
  text: '#1e1b2e',
  muted: '#5b5470',
  faint: '#8b849e',
  border: '#ddd6fe',
  codeBg: '#f5f3ff',
};

export type ThemeName = 'dark' | 'light';
