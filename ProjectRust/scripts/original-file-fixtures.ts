// Development-only source-derived file completion oracle; never uses user data.
import fs from 'node:fs';
import path from 'node:path';
import fg from '../../packages/cli/node_modules/fast-glob/out/index.js';

const root = fs.mkdtempSync(new URL('../test-data/file-oracle-', import.meta.url));
const tree = [
  {path:'README.md', content:Array.from({length:12},(_,i)=>`Preview line ${i+1}`).join('\n')},
  {path:'src/main.rs',content:'fn main() {}\nUnicode İstanbul 😀\n'},
  {path:'src/CARGO.LOCK',content:'upper case extension'},
  {path:'Cargo.lock',content:'ignored'}, {path:'package.lock/inside.txt',content:'directory pattern'},
  {path:'node_modules/x/a.txt',content:'ignored'}, {path:'dist/a.txt',content:'ignored'},
  {path:'build/a.txt',content:'ignored'}, {path:'out/a.txt',content:'ignored'},
  {path:'coverage/a.txt',content:'ignored'}, {path:'.next/a.txt',content:'ignored'},
  {path:'.git/config',content:'ignored'}, {path:'.env',content:'ignored'},
  {path:'src/.hidden/a.txt',content:'ignored'}, {path:'.coded/config.json',content:'ignored'},
  {path:'target/debug/included.txt',content:'Rust target is not an original ignore'},
  {path:'\ue000.txt',content:'BMP private-use filename'}, {path:'😀.txt',content:'Astral filename'},
  {path:'İstanbul.txt',content:'Unicode filename'}, {path:'file name.txt',content:'Space filename'},
  {path:'~literal',content:'Literal tilde filename'}, {path:'empty.txt',content:''},
  {path:'invalid.txt',bytes:[255,10,226,130]},
];
try {
  for (const file of tree) {
    const target = path.join(root,file.path);
    fs.mkdirSync(path.dirname(target),{recursive:true});
    fs.writeFileSync(target, 'bytes' in file ? Buffer.from(file.bytes!) : file.content!);
  }
  if (process.platform !== 'win32') fs.symlinkSync(path.join(root,'README.md'),path.join(root,'link.md'));
  const app = fs.readFileSync(new URL('../../packages/cli/src/tui/App.tsx',import.meta.url),'utf8');
  const ignores = app.match(/const FILE_IGNORES = \[[\s\S]*?\];/)?.[0];
  if (!ignores) throw new Error('Original FILE_IGNORES missing');
  const ignore = new Function(ignores + '\nreturn FILE_IGNORES;')();
  const files = (await fg('**/*',{cwd:root,ignore,onlyFiles:true,dot:false,followSymbolicLinks:false})).sort().slice(0,4000);
  const input = fs.readFileSync(new URL('../../packages/cli/src/tui/PromptInput.tsx',import.meta.url),'utf8');
  const expression = input.match(/const mention = (.+)\.exec\(beforeCursor\);/)?.[1];
  if (!expression) throw new Error('Original mention expression missing');
  const mention = new Function('beforeCursor', `return (${expression}).exec(beforeCursor);`);
  const prefixes = ['@','@src','text @main','email@main','@@main','line\n@README','@src ',
    'text \u00a0@main','😀 @file','@a@b','\u0085@x','@file\u0085','\ufeff@src'];
  const mentions = prefixes.map(prefix => {
    const match = mention(prefix);
    return {prefix,output:match ? {query:match[2],start:prefix.lastIndexOf('@')} : null};
  });
  const queries = ['', 'MD', 'main', 'CARGO', '😀', 'no-match', 'src/', 'lock'];
  const matches = queries.map(query => ({query,output:files.filter(file=>file.toLowerCase().includes(query.toLowerCase())).slice(0,8)}));
  const previews = ['README.md','src/main.rs','empty.txt','invalid.txt','~literal'].map(file=>{
    const all = fs.readFileSync(path.join(root,file),'utf8').split('\n');
    return {file,lines:all.slice(0,10),truncated:all.length>10};
  });
  fs.writeFileSync(new URL('../crates/coded-cli/tests/file-fixtures.json',import.meta.url),
    JSON.stringify({tree,files,mentions,matches,previews},null,2)+'\n');
  console.log(`Captured ${files.length} actual fast-glob entries, ${mentions.length} source regex cases and ${previews.length} Node previews.`);
} finally {
  fs.rmSync(root,{recursive:true,force:true});
}
