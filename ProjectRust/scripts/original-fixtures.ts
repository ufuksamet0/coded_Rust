// Development-only differential oracle. Production application code is entirely Rust.
import fs from 'node:fs';
import path from 'node:path';
import { projectKey } from '../../packages/core/src/utils/paths.ts';
import { sessionTitle } from '../../packages/core/src/agent/session.ts';
import { parseModelRef } from '../../packages/core/src/models.ts';
import { diffLines, diffStat, unifiedDiff } from '../../packages/core/src/utils/diff.ts';
import { mapOpenRouterModel } from '../../packages/core/src/providers/openrouter.ts';
import { PROVIDER_PRESETS } from '../../packages/core/src/providers/presets.ts';
const paths = ['/tmp/project', '/tmp/proje-İstanbul', '/tmp/😀', '/', '/tmp/a b', 'C:\\Users\\User\\project', '.', '..', '/tmp/project/.', '/tmp/project/..', 'C:\\', 'C:relative', '\\\\server\\share\\project\\', 'C:\\proje-😀\\'];
const titles = ['', '  hello\n\t world  ', 'x'.repeat(65), 'İstanbul 😀 '.repeat(9)];
const refs = ['openrouter/anthropic/claude-sonnet-4.5','claude-test','gpt-5','gemini-2.5-pro','qwen:7b','/test',''];
const diffs = [['a\nb\nc','a\nB\nc'],['','hello\nworld\n'],['a\r\nb\n','a\nb'],['a\nb',''],['a\nb\na','b\na\nb']];
const openRouterInputs = [
  { id: 'vendor/CODER', name: 'Coder', context_length: 1, top_provider: { context_length: 65536, max_completion_tokens: 8192 } },
  { id: 'vendor/plain', name: 'Plain', context_length: 32000, top_provider: null },
  { id: 'vendor/zero', name: 'Zero', context_length: 99, top_provider: { context_length: 0, max_completion_tokens: 0 } },
  { id: 'vendor/fallback', name: 'Fallback' },
];
// Execute the unchanged original function with each Node platform's basename.
// The UTF-16 hash still comes from the original implementation in both cases.
const nativeBasename = path.basename;
const posixBasename = path.posix.basename;
const windowsBasename = path.win32.basename;
let projectKeysWindows;
let projectKeysPosix;
try {
  path.basename = windowsBasename;
  projectKeysWindows = paths.map(input=>({input,output:projectKey(input)}));
  path.basename = posixBasename;
  projectKeysPosix = paths.map(input=>({input,output:projectKey(input)}));
} finally {
  path.basename = nativeBasename;
}
const result = {
  projectKeysWindows,
  openRouterModels: openRouterInputs.map(input=>({input,output:mapOpenRouterModel(input as Parameters<typeof mapOpenRouterModel>[0])})),
  projectKeys: projectKeysPosix,
  titles: titles.map(input=>({input,output:sessionTitle(input)})),
  modelRefs: refs.map(input=>({input,output:parseModelRef(input)})),
  diffs: diffs.map(([before,after])=>({before,after,lines:diffLines(before,after),stat:diffStat(before,after),unified:unifiedDiff(before,after)})),
  providerIds: PROVIDER_PRESETS.map(p=>p.id),
  models: PROVIDER_PRESETS.flatMap(p=>p.models.map(model=>({...model,provider:p.id,...(p.local?{local:true}:{})})))
};
fs.writeFileSync(new URL('../crates/coded-core/tests/original-fixtures.json',import.meta.url),JSON.stringify(result,null,2)+'\n');
console.log(`Captured ${paths.length} project keys, ${titles.length} titles, ${refs.length} model refs, ${diffs.length} diffs and ${result.models.length} models.`);
