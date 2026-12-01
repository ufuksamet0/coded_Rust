import path from 'node:path';
import os from 'node:os';
import fs from 'node:fs';
import { CodedError } from '../errors.js';

export function expandHome(input: string): string {
  if (input === '~') return os.homedir();
  if (input.startsWith('~/')) return path.join(os.homedir(), input.slice(2));
  return input;
}

export function normalizeWorkspace(input: string): string {
  return path.resolve(expandHome(input));
}

export function toPosix(input: string): string {
  return input.split(path.sep).join('/');
}

export function isInside(parent: string, child: string): boolean {
  const rel = path.relative(parent, child);
  return rel === '' || (!rel.startsWith('..') && !path.isAbsolute(rel));
}

/**
 * Resolve a user/model supplied path against the workspace and refuse to escape
 * it. This is the single choke point for path traversal protection.
 */
export function resolveInside(workspace: string, input: string): string {
  if (typeof input !== 'string' || input.length === 0) {
    throw new CodedError('A non-empty path is required.', 'tool');
  }
  const expanded = expandHome(input);
  const resolved = path.isAbsolute(expanded) ? path.resolve(expanded) : path.resolve(workspace, expanded);
  if (!isInside(workspace, resolved)) {
    throw new CodedError(
      `Path "${input}" is outside the workspace (${workspace}). Refusing to access it.`,
      'permission',
    );
  }
  // A symlink inside the workspace could point outside of it. Compare the
  // real paths as well so tools cannot escape through symlinks.
  try {
    const realWorkspace = realpathIfExists(workspace);
    const realTarget = realpathIfExists(resolved);
    if (!isInside(realWorkspace, realTarget)) {
      throw new CodedError(
        `Path "${input}" resolves outside the workspace (${workspace}). Refusing to access it.`,
        'permission',
      );
    }
  } catch (error) {
    if (error instanceof CodedError) throw error;
    // If the filesystem cannot be inspected, fall back to the lexical check above.
  }
  return resolved;
}

/**
 * realpath, but tolerant of paths that do not exist yet (e.g. a file about
 * to be created): resolve the nearest existing ancestor instead.
 */
function realpathIfExists(candidate: string): string {
  try {
    return fs.realpathSync(candidate);
  } catch {
    // Not found or unreadable — walk up to the nearest existing ancestor.
  }
  let current = candidate;
  const remainder: string[] = [];
  for (;;) {
    const parent = path.dirname(current);
    if (parent === current) {
      // Filesystem root: nothing more to resolve.
      return path.resolve(candidate);
    }
    remainder.unshift(path.basename(current));
    try {
      return path.join(fs.realpathSync(parent), ...remainder);
    } catch {
      current = parent;
    }
  }
}

export function relativeDisplay(workspace: string, absolute: string): string {
  const rel = path.relative(workspace, absolute);
  return rel === '' ? '.' : toPosix(rel);
}

export function configDir(): string {
  return process.env.CODED_HOME ? expandHome(process.env.CODED_HOME) : path.join(os.homedir(), '.coded');
}

export function sessionsDir(): string {
  return path.join(configDir(), 'sessions');
}

export function projectKey(workspace: string): string {
  const base = path.basename(workspace).replace(/[^a-zA-Z0-9._-]/g, '-') || 'project';
  let hash = 0;
  for (let i = 0; i < workspace.length; i += 1) {
    hash = (hash * 31 + workspace.charCodeAt(i)) | 0;
  }
  return `${base}-${Math.abs(hash).toString(36)}`;
}
