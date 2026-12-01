/**
 * Applies the shared Coded palette (packages/core/src/theme.ts) to the
 * desktop renderer as CSS custom properties. The terminal TUI reads the very
 * same tokens, so a colour change only ever happens in one place.
 */
import { darkThemeTokens, lightThemeTokens, type ThemeTokens } from '@coded/core/theme.js';

type ThemeName = 'dark' | 'light' | 'auto';

/** Token name -> CSS custom property. */
const TOKEN_VARS: Record<keyof ThemeTokens, string> = {
  accent: '--accent',
  accentSoft: '--accent-hover',
  success: '--success',
  warning: '--warning',
  error: '--error',
  text: '--text-primary',
  muted: '--text-secondary',
  faint: '--text-muted',
  border: '--border-color',
  codeBg: '--bg-secondary',
};

/** Derived shades that the tokens do not carry directly. */
function derived(tokens: ThemeTokens, dark: boolean): Record<string, string> {
  return {
    '--bg-primary': dark ? '#0d1117' : '#ffffff',
    '--bg-tertiary': dark ? '#21262d' : '#eaeef2',
    '--bg-hover': dark ? '#30363d' : '#e6eaef',
    '--border-bright': dark ? '#484f58' : '#afb8c1',
    '--accent-muted': hexToRgba(tokens.accent, dark ? 0.22 : 0.14),
    '--success-muted': hexToRgba(tokens.success, dark ? 0.16 : 0.12),
    '--warning-muted': hexToRgba(tokens.warning, dark ? 0.16 : 0.14),
    '--error-muted': hexToRgba(tokens.error, dark ? 0.16 : 0.12),
    '--code': tokens.text,
  };
}

function hexToRgba(hex: string, alpha: number): string {
  const value = hex.replace('#', '');
  const full = value.length === 3 ? value.split('').map((c) => c + c).join('') : value;
  const r = parseInt(full.slice(0, 2), 16);
  const g = parseInt(full.slice(2, 4), 16);
  const b = parseInt(full.slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

export function applyDocumentTheme(name: ThemeName | undefined): void {
  const dark = name !== 'light';
  const tokens = dark ? darkThemeTokens : lightThemeTokens;
  const root = document.documentElement;
  for (const [key, cssVar] of Object.entries(TOKEN_VARS) as Array<[keyof ThemeTokens, string]>) {
    root.style.setProperty(cssVar, tokens[key]);
  }
  for (const [cssVar, value] of Object.entries(derived(tokens, dark))) {
    root.style.setProperty(cssVar, value);
  }
  document.body.dataset.theme = dark ? 'dark' : 'light';
}
