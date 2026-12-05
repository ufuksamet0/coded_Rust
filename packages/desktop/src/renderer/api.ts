/** Events sent from the main process to the renderer. Snake_case by IPC convention. */
export type DesktopAgentEvent =
  | { type: 'turn_start' }
  | { type: 'assistant_start' }
  | { type: 'text'; delta?: string }
  | { type: 'assistant_end'; content?: string }
  | { type: 'tool_start'; id?: string; name?: string; input?: Record<string, unknown> }
  | {
      type: 'tool_end';
      id?: string;
      name?: string;
      content?: string;
      isError?: boolean;
      metadata?: Record<string, unknown>;
      input?: Record<string, unknown>;
    }
  | { type: 'turn_end'; usage?: { inputTokens?: number; outputTokens?: number } }
  | { type: 'error'; error?: string; code?: string }
  | {
      type: 'permission';
      request: {
        tool: string;
        category: string;
        input: Record<string, unknown>;
        summary: string;
        diff?: string;
        reason?: string;
        warning?: string;
      };
    };

export interface SessionListItem {
  id: string;
  title: string;
  updatedAt: string;
  createdAt: string;
  model: string;
  mode: string;
  workspace: string;
}

declare global {
  interface Window {
    api: {
      getVersion: () => Promise<string>;
      getConfigDir: () => Promise<string>;
      loadConfig: (workspace: string) => Promise<any>;
      getRecentWorkspaces: () => Promise<string[]>;
      addRecentWorkspace: (workspace: string) => Promise<void>;
      pickWorkspace: () => Promise<string | null>;
      encrypt: (data: string) => Promise<string>;
      decrypt: (encryptedBase64: string) => Promise<string>;
      saveProvider: (providerId: string, setup: { apiKey?: string; baseURL?: string; enabled?: boolean }) => Promise<void>;
      saveTheme: (theme: 'dark' | 'light') => Promise<void>;
      listModels: (workspace: string) => Promise<Array<{ id: string; provider: string; label: string; contextWindow: number; maxOutput?: number; recommended?: boolean; local?: boolean }>>;
      listSessions: (workspace: string) => Promise<SessionListItem[]>;
      loadSession: (workspace: string, id: string) => Promise<any>;
      agent: {
        create: (options: any) => Promise<{ id: number }>;
        run: (id: number, input: string) => Promise<void>;
        abort: (id: number) => void;
        destroy: (id: number) => Promise<void>;
        getMessages: (id: number) => Promise<any[]>;
        updateMode: (id: number, mode: unknown) => Promise<void>;
        onEvent: (id: number, callback: (event: DesktopAgentEvent) => void) => () => void;
        answerPermission: (id: number, answer: 'allow' | 'always' | 'deny') => void;
      };
      fs: {
        read: (workspace: string, path: string) => Promise<string>;
        write: (workspace: string, path: string, content: string) => Promise<void>;
        list: (workspace: string, path: string) => Promise<Array<{ name: string; isDirectory: boolean; isFile: boolean }>>;
      };
      shell: {
        execute: (workspace: string, command: string, args: string[]) => Promise<{ code: number; stdout: string; stderr: string }>;
      };
    };
  }
}

export const api = window.api;
