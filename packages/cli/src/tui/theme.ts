const darkTheme = {
  accent: '#8b7cff',
  accentSoft: '#b8afff',
  success: '#5ee6a8',
  warning: '#ffcc66',
  error: '#ff6b81',
  text: '#e6edf3',
  muted: '#7d8590',
  faint: '#4d5560',
  border: '#30363d',
  code: '#c9d1f0',
  codeBg: '#161b22',
  blue: '#79c0ff',
  purple: '#d2a8ff',
  green: '#7ee787',
  red: '#ff7b72',
  yellow: '#e3b341',
  cyan: '#56d4dd',
} as const;

const lightTheme: Record<keyof typeof darkTheme, string> = {
  accent: '#5b4bd6',
  accentSoft: '#4538b8',
  success: '#1a7f37',
  warning: '#9a6700',
  error: '#d1242f',
  text: '#1f2328',
  muted: '#59636e',
  faint: '#959da5',
  border: '#d0d7de',
  code: '#24292f',
  codeBg: '#f6f8fa',
  blue: '#0969da',
  purple: '#8250df',
  green: '#116329',
  red: '#cf222e',
  yellow: '#7a5c00',
  cyan: '#0a7ea4',
};

/**
 * The palette is a mutable singleton so every component that imports
 * { theme } picks up the change without prop drilling. Call applyTheme()
 * whenever the config theme changes.
 */
export const theme: Record<keyof typeof darkTheme, string> = { ...darkTheme };

export function applyTheme(name: 'dark' | 'light' | 'auto' | undefined): void {
  const palette = name === 'light' ? lightTheme : darkTheme;
  for (const key of Object.keys(darkTheme) as Array<keyof typeof darkTheme>) {
    theme[key] = palette[key];
  }
}

export const spinnerFrames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
