// Development-only bridge. Imports the unchanged original session store.
import fs from 'node:fs';
import path from 'node:path';
import { SessionStore } from '../../packages/core/src/agent/session.ts';

async function run() {
  const root = fs.realpathSync(process.env.CODED_SESSION_TEST_ROOT ?? '');
  const home = fs.realpathSync(process.env.CODED_HOME ?? '');
  const workspace = fs.realpathSync(process.argv[2] ?? '');
  for (const child of [home, workspace]) {
    const rel = path.relative(root, child);
    if (!rel || rel.startsWith('..') || path.isAbsolute(rel)) throw new Error('isolated test paths required');
  }
  const request = JSON.parse(fs.readFileSync(0, 'utf8'));
  const store = new SessionStore(workspace);
  switch (request.op) {
    case 'path': return store.path;
    case 'list': return store.list();
    case 'latest': return (await store.latest()) ?? null;
    case 'load': return store.load(request.id);
    case 'delete': await store.delete(request.id); return null;
    case 'save': return store.save(request.messages, { ...request.meta, usage: request.usage });
    default: throw new Error('unknown session operation');
  }
}
try {
  console.log(JSON.stringify({ ok: true, value: await run() }));
} catch (error) {
  console.log(JSON.stringify({ ok: false, error: String(error) }));
}
