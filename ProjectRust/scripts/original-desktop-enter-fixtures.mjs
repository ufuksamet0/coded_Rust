// Execute the unchanged original desktop handler with controlled React closures.
import fs from 'node:fs';
import crypto from 'node:crypto';
import ts from 'typescript';
const source = fs.readFileSync('../packages/desktop/src/renderer/components/InputArea.tsx', 'utf8');
const start = source.indexOf('  const handleKeyDown =');
const end = source.indexOf('\n  const applyCompletion', start);
if (start < 0 || end < start) throw new Error('Original handler boundary missing');
const handler = ts.transpileModule(source.slice(start, end), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
const factory = new Function('value','showCompletions','completions','setSelectedCompletion','applyCompletion','setShowCompletions','submit','navigateHistory','onChange', handler + '\nreturn handleKeyDown;');
const cases=[];
for (const modifiers of [{},{shiftKey:true},{ctrlKey:true},{metaKey:true},{shiftKey:true,ctrlKey:true},{altKey:true}]) {
  const actions=[];
  const value='abİ😀cd';
  const run=factory(value,false,[],()=>{},()=>{},()=>{},()=>actions.push({type:'submit',value}),()=>{},v=>actions.push({type:'change',value:v}));
  run({key:'Enter',shiftKey:false,ctrlKey:false,metaKey:false,altKey:false,...modifiers,preventDefault:()=>actions.push({type:'preventDefault'})});
  cases.push({modifiers,actions});
}
const out={source:'packages/desktop/src/renderer/components/InputArea.tsx',sha256:crypto.createHash('sha256').update(source).digest('hex'),scope:'Original handler actions only; browser default Shift+Enter insertion is separately exercised in real egui tests.',cases};
fs.writeFileSync('docs/evidence/original-desktop-enter.json',JSON.stringify(out,null,2)+'\n');
console.log(JSON.stringify(out,null,2));
