import { darkThemeTokens, lightThemeTokens, type ThemeTokens } from '@coded/core';

type ExtraKeys =
  | 'code'
  | 'blue'
  | 'purple'
  | 'green'
  | 'red'
  | 'yellow'
  | 'cyan'
  | 'panel'
  | 'panelAlt'
  | 'line'
  | 'accentDim';

const darkExtras: Record<ExtraKeys, string> = {
  code: '#cfc9e8',
  blue: '#8ab4ff',
  purple: '#d8b4fe',
  green: '#6ee7b7',
  red: '#fda4af',
  yellow: '#fcd34d',
  cyan: '#67e8f9',
  panel: '#12111f',
  panelAlt: '#171528',
  line: '#2a2347',
  accentDim: '#2b2150',
};

const lightExtras: Record<ExtraKeys, string> = {
  code: '#2a2440',
  blue: '#1d4ed8',
  purple: '#7c3aed',
  green: '#047857',
  red: '#be123c',
  yellow: '#a16207',
  cyan: '#0e7490',
  panel: '#f7f5ff',
  panelAlt: '#efecff',
  line: '#e4defb',
  accentDim: '#ede9fe',
};

export type Theme = ThemeTokens & Record<ExtraKeys, string>;

const darkTheme: Theme = { ...darkThemeTokens, ...darkExtras };
const lightTheme: Theme = { ...lightThemeTokens, ...lightExtras };

/**
 * The palette is a mutable singleton so every component that imports
 * { theme } picks up the change without prop drilling. Call applyTheme()
 * whenever the config theme changes.
 */
export const theme: Theme = { ...darkTheme };

export function applyTheme(name: 'dark' | 'light' | 'auto' | undefined): void {
  const palette = name === 'light' ? lightTheme : darkTheme;
  (Object.keys(darkTheme) as Array<keyof Theme>).forEach((key) => {
    theme[key] = palette[key];
  });
}

export const spinnerFrames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
