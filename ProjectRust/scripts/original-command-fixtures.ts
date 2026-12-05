// Development-only oracle: execute original Fuse-based command filtering.
import fs from 'node:fs';
import { SLASH_COMMANDS, filterCommands, markUsed } from '../../packages/cli/src/tui/commands.ts';

const queries = new Set(['', '/', ' / ', '//mode', '\ufeff/MOD\ufeff', '\u0085model\u0085',
  'İ', 'I', 'İSTANBUL', 'mode'.repeat(20), 'x'.repeat(32), 'x'.repeat(33), '😀help',
  'sal', 'salt okunur', 'md', 'modle', 'provders', 'sessons', 'claud', 'yukle']);
for (const command of SLASH_COMMANDS) {
  for (const word of [command.name, ...(command.keywords ?? []), command.description, command.args ?? '']) {
    queries.add(word);
    queries.add(word.toUpperCase());
    queries.add(` /${word} `);
  }
  const name = command.name;
  for (let i = 0; i < name.length; i++) {
    queries.add(name.slice(0, i));
    queries.add(name.slice(0, i) + name.slice(i + 1));
    queries.add(name.slice(0, i) + 'x' + name.slice(i + 1));
    queries.add(name.slice(0, i) + 'x' + name.slice(i));
    if (i + 1 < name.length) queries.add(name.slice(0, i) + name[i + 1] + name[i] + name.slice(i + 2));
  }
}
const phases = [];
for (const used of [[], ['theme', 'help', 'usage', 'mode', 'providers', 'theme'], ['unknown', 'help', 'help']]) {
  for (const name of used) markUsed(name);
  phases.push({ used, cases: [...queries].map(query => ({query, output: filterCommands(query).map(c => c.name)})) });
}
const paletteSource = fs.readFileSync(new URL('../../packages/cli/src/tui/CommandPalette.tsx', import.meta.url), 'utf8');
const statements = ['maxVisible', 'showArgs', 'showCategory', 'compactHint', 'windowStart', 'active'].map(name => {
  const statement = paletteSource.match(new RegExp(`const ${name} = [\\s\\S]*?;`))?.[0];
  if (!statement) throw new Error(`Original palette statement missing: ${name}`);
  return statement;
});
const layout = new Function('columns', 'rows', 'total', 'selected', statements.join('\n') +
  '\nreturn {maxVisible, showArgs, showCategory, compactHint, windowStart, active};');
const layouts = [];
for (const columns of [28,73,74,85,86,103,104,120]) for (const rows of [10,24,30,36,40])
  for (const total of [0,1,3,15]) for (const selected of [0,1,7,14,20]) {
    layouts.push({columns, rows, total, selected, output: layout(columns, rows, total, selected)});
  }
const inputSource = fs.readFileSync(new URL('../../packages/cli/src/tui/PromptInput.tsx', import.meta.url), 'utf8');
const slash = inputSource.match(/const slashQuery =[\s\S]*?;/)?.[0];
const shouldRun = inputSource.match(/const shouldRun =[\s\S]*?;/)?.[0];
if (!slash || !shouldRun) throw new Error('Original completion routing statement missing');
const route = new Function('value', `${slash}\nconst chosen = {kind:'slash'};\n${shouldRun}\nreturn {query:slashQuery, run:shouldRun};`);
const routing = ['', '/', '/ ', '/model', '/model x', '/\n', '/\t', '/\ufeff', '/\u0085', 'normal', 'text /help', '//help', '/HELp']
  .map(input => ({input, output: route(input)}));
fs.writeFileSync(new URL('../crates/coded-cli/tests/command-fixtures.json', import.meta.url),
  JSON.stringify({commands: SLASH_COMMANDS, phases, layouts, routing}, null, 2) + '\n');
console.log(`Captured ${queries.size} queries × ${phases.length} phases, ${layouts.length} original layout formulas and ${routing.length} routing cases.`);
