import React, { useEffect, useMemo, useState } from 'react';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { Box, Text } from 'ink';
import type { ModeDefinition } from '@coded/core';
import { theme } from './theme.js';
import { formatTokens, shortenPath } from './format.js';
import { getGitBranch } from './Transcript.js';

interface Technology {
  name: string;
  version: string;
}

export interface ProjectInfo {
  name: string;
  version: string;
  kind: string;
  framework: string;
  branch?: string;
  technologies: Technology[];
}

interface Resources {
  cores: number;
  load: number;
  usedGb: number;
  totalGb: number;
  rssMb: number;
}

const ALL_TOOLS: Array<{ id: string; label: string }> = [
  { id: 'read_file', label: 'read_file' },
  { id: 'write_file', label: 'write_file' },
  { id: 'edit_file', label: 'edit_file' },
  { id: 'list_dir', label: 'list_dir' },
  { id: 'glob', label: 'glob' },
  { id: 'grep', label: 'grep' },
  { id: 'run_command', label: 'run_command' },
];

/** Sidebar data derived from the workspace itself — no hard-coded demo values. */
export function useDashboardData(workspace: string): { info: ProjectInfo; resources: Resources } {
  const [info, setInfo] = useState<ProjectInfo>(() => readProject(workspace));
  const [resources, setResources] = useState<Resources>(readResources);

  useEffect(() => {
    setInfo(readProject(workspace));
  }, [workspace]);

  useEffect(() => {
    const timer = setInterval(() => setResources(readResources()), 2000);
    return () => clearInterval(timer);
  }, []);

  return { info, resources };
}

export function Sidebar({
  info,
  resources,
  mode,
  model,
  inputTokens,
  outputTokens,
  contextBudget,
  height,
}: {
  info: ProjectInfo;
  resources: Resources;
  mode: ModeDefinition;
  model: string;
  inputTokens: number;
  outputTokens: number;
  contextBudget: number;
  height: number;
}): React.JSX.Element {
  const dense = height < 40;
  const itemLimit = dense ? 4 : 5;
  const techLimit = dense ? 3 : 5;
  const compactProject = dense;
  const enabled = useMemo(
    () => new Set(mode.tools === '*' ? ALL_TOOLS.map((tool) => tool.id) : mode.tools),
    [mode.tools],
  );
  const tools = ALL_TOOLS.slice(0, itemLimit);
  const total = inputTokens + outputTokens;

  // Every panel costs its content rows, a title row, two border rows and a gap row.
  const projectRows = compactProject ? 3 : 4;
  const costs = {
    tools: itemLimit + 4,
    tech: techLimit + 4,
    project: projectRows + 4,
    context: 6,
    resources: 6,
  };
  // Display order is fixed; inclusion follows usefulness when the rail is short.
  const keep = new Set<string>();
  let used = 0;
  for (const id of ['tools', 'project', 'resources', 'context', 'tech'] as const) {
    const cost = costs[id];
    if (keep.size === 0 || used + cost <= height) {
      keep.add(id);
      used += cost;
    }
  }

  const displayOrder = ['tools', 'tech', 'project', 'context', 'resources'] as const;
  const lastKept = [...displayOrder].reverse().find((id) => keep.has(id));

  return (
    <Box flexDirection="column" width={SIDEBAR_WIDTH} marginLeft={1}>
      {keep.has('tools') ? (
        <Panel
          title="Araçlar"
          right={`${enabled.size}/${ALL_TOOLS.length}`}
          dot={enabled.size === ALL_TOOLS.length}
          gap={lastKept !== 'tools'}
        >
          {tools.map((tool) => {
            const allowed = enabled.has(tool.id);
            return (
              <Box key={tool.id} justifyContent="space-between">
                <Box>
                  <Text color={allowed ? theme.success : theme.faint}>● </Text>
                  <Text color={allowed ? theme.muted : theme.faint}>{tool.label}</Text>
                </Box>
                <Text color={allowed ? theme.success : theme.faint}>{allowed ? '✓' : '—'}</Text>
              </Box>
            );
          })}
        </Panel>
      ) : null}

      {keep.has('tech') ? (
        <Panel title="Teknolojiler" right={info.framework} gap={lastKept !== 'tech'}>
          {info.technologies.slice(0, techLimit).map((tech) => (
            <Box key={tech.name} justifyContent="space-between">
              <Text color={theme.muted}>{tech.name}</Text>
              <Text color={theme.faint}>{tech.version}</Text>
            </Box>
          ))}
        </Panel>
      ) : null}

      {keep.has('project') ? (
        <Panel
          title="Proje Bilgisi"
          right={info.branch ? `⑂ ${info.branch}` : undefined}
          gap={lastKept !== 'project'}
        >
          <Row label="Ad" value={info.name} />
          {compactProject ? null : <Row label="Tür" value={info.kind} />}
          <Row label="Çerçeve" value={info.framework} />
          <Row label="Model" value={shortenPath(model, 18)} />
        </Panel>
      ) : null}

      {keep.has('context') ? (
        <Panel
          title="Bağlam"
          right={`${percentage(total, contextBudget)}%`}
          gap={lastKept !== 'context'}
        >
          <Bar ratio={contextBudget > 0 ? total / contextBudget : 0} color={theme.accent} />
          <Box justifyContent="space-between">
            <Text color={theme.faint}>
              {formatTokens(total)} / {formatTokens(contextBudget)}
            </Text>
            <Text color={theme.faint}>{mode.name}</Text>
          </Box>
        </Panel>
      ) : null}

      {keep.has('resources') ? (
        <Panel
          title="Kaynaklar"
          right={`${resources.cores} CPU`}
          gap={lastKept !== 'resources'}
        >
          <Meter label="CPU" value={cpuLabel(resources)} ratio={resources.load} color={theme.accent} />
          <Meter
            label="RAM"
            value={`${resources.usedGb.toFixed(1)}/${resources.totalGb.toFixed(0)} GB`}
            ratio={resources.totalGb > 0 ? resources.usedGb / resources.totalGb : 0}
            color={theme.success}
          />
          <Box justifyContent="space-between">
            <Text color={theme.faint}>Süreç</Text>
            <Text color={theme.faint}>{resources.rssMb} MB</Text>
          </Box>
        </Panel>
      ) : null}
    </Box>
  );
}

const SIDEBAR_WIDTH = 36;

function Panel({
  title,
  right,
  dot,
  gap = true,
  children,
}: {
  title: string;
  right?: string;
  dot?: boolean;
  gap?: boolean;
  children: React.ReactNode;
}): React.JSX.Element {
  return (
    <Box
      flexDirection="column"
      borderStyle="round"
      borderColor={theme.border}
      paddingX={1}
      marginBottom={gap ? 1 : 0}
    >
      <Box justifyContent="space-between">
        <Box>
          <Text color={theme.accent} bold>
            ◈{' '}
          </Text>
          <Text color={theme.text} bold>
            {title}
          </Text>
          {dot ? <Text color={theme.success}> ●</Text> : null}
        </Box>
        {right ? <Text color={theme.faint}>{right}</Text> : null}
      </Box>
      {children}
    </Box>
  );
}

function Row({ label, value }: { label: string; value: string }): React.JSX.Element {
  return (
    <Box justifyContent="space-between">
      <Text color={theme.faint}>{label}</Text>
      <Text color={theme.muted}>{value}</Text>
    </Box>
  );
}

function Meter({
  label,
  value,
  ratio,
  color,
}: {
  label: string;
  value: string;
  ratio: number;
  color: string;
}): React.JSX.Element {
  return (
    <Box justifyContent="space-between">
      <Text color={theme.faint}>{label}</Text>
      <Text color={theme.muted}>{value}</Text>
      <Bar ratio={ratio} color={color} width={8} />
    </Box>
  );
}

function Bar({
  ratio,
  color,
  width = 12,
}: {
  ratio: number;
  color: string;
  width?: number;
}): React.JSX.Element {
  const clamped = Math.max(0, Math.min(1, Number.isFinite(ratio) ? ratio : 0));
  const filled = Math.round(clamped * width);
  return (
    <Text>
      <Text color={color}>{'▰'.repeat(filled)}</Text>
      <Text color={theme.line}>{'▱'.repeat(Math.max(0, width - filled))}</Text>
    </Text>
  );
}

function percentage(used: number, budget: number): number {
  if (!budget) return 0;
  return Math.round(Math.min(1, used / budget) * 100);
}

function cpuLabel(resources: Resources): string {
  return `${Math.round(Math.min(1, resources.load) * 100)}%`;
}

function readResources(): Resources {
  const total = os.totalmem();
  const free = os.freemem();
  return {
    cores: os.cpus().length,
    load: os.loadavg()[0]! / Math.max(1, os.cpus().length),
    usedGb: (total - free) / 1024 ** 3,
    totalGb: total / 1024 ** 3,
    rssMb: Math.round(process.memoryUsage().rss / 1024 ** 2),
  };
}

const TECH_ORDER = [
  'typescript',
  'ink',
  'react',
  'electron',
  'vite',
  'zod',
  'vitest',
  'fast-glob',
  'fuse.js',
  'cli-highlight',
];

const TECH_LABELS: Record<string, string> = {
  typescript: 'TypeScript',
  ink: 'Ink',
  react: 'React',
  'react-dom': 'React DOM',
  electron: 'Electron',
  vite: 'Vite',
  zod: 'Zod',
  vitest: 'Vitest',
  'fast-glob': 'fast-glob',
  'fuse.js': 'Fuse.js',
  'cli-highlight': 'cli-highlight',
};

let cachedProject: { workspace: string; info: ProjectInfo } | undefined;

function readProject(workspace: string): ProjectInfo {
  if (cachedProject?.workspace === workspace) return cachedProject.info;
  let pkg: { name?: string; version?: string; dependencies?: Record<string, string>; devDependencies?: Record<string, string> } = {};
  try {
    pkg = JSON.parse(fs.readFileSync(path.join(workspace, 'package.json'), 'utf8'));
  } catch {
    // A workspace without package.json still gets a panel.
  }
  const deps = { ...(pkg.dependencies ?? {}), ...(pkg.devDependencies ?? {}) };
  const names = Object.keys(deps);
  const ordered = [
    ...TECH_ORDER.filter((name) => names.includes(name)),
    ...names.filter((name) => !TECH_ORDER.includes(name)).sort(),
  ];
  const technologies = ordered.slice(0, 6).map((name) => ({
    name: TECH_LABELS[name] ?? name,
    version: `v${(deps[name] ?? '').replace(/^[~^]/, '') || '—'}`,
  }));
  const has = (name: string): boolean => names.includes(name);
  const kind = has('electron')
    ? 'TUI + Masaüstü'
    : has('ink')
      ? 'Terminal Uygulaması'
      : pkg.name
        ? 'Node.js'
        : 'Klasör';
  const framework = has('next')
    ? 'Next.js'
    : has('electron')
      ? 'Electron'
      : has('ink')
        ? 'Ink + React'
        : has('typescript')
          ? 'TypeScript'
          : '—';
  const info: ProjectInfo = {
    name: pkg.name ?? path.basename(workspace),
    version: pkg.version ?? '—',
    kind,
    framework,
    branch: getGitBranch(workspace),
    technologies,
  };
  cachedProject = { workspace, info };
  return info;
}
