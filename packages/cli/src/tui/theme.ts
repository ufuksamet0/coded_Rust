import { darkThemeTokens, lightThemeTokens, type ThemeTokens } from '@coded/core';

type ExtraKeys = 'code' | 'blue' | 'purple' | 'green' | 'red' | 'yellow' | 'cyan';

const darkExtras: Record<ExtraKeys, string> = {
  code: '#c9d1f0',
  blue: '#79c0ff',
  purple: '#d2a8ff',
  green: '#7ee787',
  red: '#ff7b72',
  yellow: '#e3b341',
  cyan: '#56d4dd',
};

const lightExtras: Record<ExtraKeys, string> = {
  code: '#24292f',
  blue: '#0969da',
  purple: '#8250df',
  green: '#116329',
  red: '#cf222e',
  yellow: '#7a5c00',
  cyan: '#0a7ea4',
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
