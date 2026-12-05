import fs from 'node:fs';
import crypto from 'node:crypto';
import ts from 'typescript';
const source=fs.readFileSync('../packages/desktop/src/renderer/components/InputArea.tsx','utf8');
function extract(start,end){const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<a)throw Error('Handler boundary');return ts.transpileModule(source.slice(a,b),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;}
const update=extract('  const updateCompletions =','\n  const handleKeyDown');
const build=new Function('setCompletions','setShowCompletions','setSelectedCompletion',update+'\nreturn updateCompletions;');
const cases=[];
for(const text of ['/','/h','/HE','hi /mo suffix','😀 /cle tail','abc/@h','@foo','/help ','/foo-bar','x\n/re','/_','/é','x//c','/modx']){
 let cursor=0;
 for(const part of ['',...text]){
  cursor+=part.length;
  let choices=[],show=false;
  build(v=>choices=v,v=>show=v,()=>{})(text,cursor);
  cases.push({text,cursorChars:[...text.slice(0,cursor)].length,choices,show});
 }
}
const apply=extract('  const applyCompletion =','\n  const navigateHistory');
const applyFactory=new Function('value','textareaRef','onChange','setShowCompletions','setTimeout',apply+'\nreturn applyCompletion;');
const defects=[];
for(const [value,cursor,insert] of [['/he',3,'/help '],['😀 /mo suffix',6,'/mode '],['/',1,'/help ']]){
 let changed;
 applyFactory(value,{current:{selectionStart:cursor}},v=>changed=v,()=>{},()=>{})({insert});
 defects.push({value,cursor,insert,originalResult:changed});
}
const out={source:'packages/desktop/src/renderer/components/InputArea.tsx',sha256:crypto.createHash('sha256').update(source).digest('hex'),cases,applyObservations:defects};
fs.writeFileSync('docs/evidence/original-desktop-completion.json',JSON.stringify(out,null,2)+'\n');console.log(JSON.stringify({cases:cases.length,applyObservations:defects}));
