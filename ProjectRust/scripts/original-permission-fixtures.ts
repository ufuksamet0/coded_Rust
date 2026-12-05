// Execute the original input callback and diff helpers in an isolated harness.
import fs from 'node:fs';
import {createRequire} from 'node:module';
import {localizeSummary,localizeReason,localizeWarning} from '../../packages/cli/src/tui/format.ts';
const require=createRequire(new URL('../../packages/cli/package.json',import.meta.url));
const ts=require('typescript');
const compile=(s:string)=>ts.transpileModule(s,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
const source=fs.readFileSync(new URL('../../packages/cli/src/tui/PermissionPrompt.tsx',import.meta.url),'utf8');
const start=source.indexOf('  useInput((input, key) => {');
const handler=source.slice(start+'  useInput('.length,source.indexOf('\n  });',start)+4);
function run(warning:string|null,rows:number,preview:boolean,events:any[]) {
 let offset=0,expanded=false,typed='',answer=null,reviews=0;
 const state=(set:any)=>(next:any)=>set(next);
 const factory=new Function('WINDOW','CONFIRM_WORDS','dangerous','canPreview','maxOffset','setOffset','setExpanded','setTyped','onAnswer','openEditor','typed',compile('const callback='+handler+';')+'\nreturn callback;');
 const make=()=>factory(
 12,['evet','yes'],Boolean(warning),preview,Math.max(0,rows-12),
 state((n:any)=>offset=typeof n==='function'?n(offset):n),state((n:any)=>expanded=typeof n==='function'?n(expanded):n),state((n:any)=>typed=typeof n==='function'?n(typed):n),(n:any)=>answer=n,()=>{if(preview)reviews++;},typed);
 const trace=[];
 for(const event of events) {make()(event.input,event.key??{});trace.push({offset,expanded,typed,answer,reviews});if(answer)break;}
 return trace;
}
const basic=['y','Y','a','A','n','N','e','E','d','D','x'].map(input=>({input}));
basic.push(...[{input:'',key:{return:true}},{input:'',key:{escape:true}},{input:'c',key:{ctrl:true}},{input:'e',key:{ctrl:true}},{input:'n',key:{ctrl:true}},{input:'d',key:{ctrl:true}}]);
const cases=[];
for(const warning of [null,'','This command deletes files recursively. Review it carefully.'])for(const preview of [false,true])for(const event of basic)cases.push({warning,rows:31,preview,events:[event],trace:run(warning,31,preview,[event])});
for(const rows of [0,1,12,13,31,205]) {
 const events=[...Array(40).fill({input:'',key:{downArrow:true}}),...Array(5).fill({input:'',key:{pageDown:true}}),{input:'d'},{input:'',key:{pageUp:true}},...Array(40).fill({input:'',key:{upArrow:true}})];
 cases.push({warning:null,rows,preview:true,events,trace:run(null,rows,true,events)});
}
for(const inputs of [['y','','yes',''],['evet',''],[' EVET ',''],['a',''],['abcdefghijklmnop',''],['e','v','e','t',''],['abc','<back>','<delete>',''],['😀😀😀😀😀😀😀',''],['abc\nno'],['a\rb'],['n'],['evet','<up>','']]) {
 const events=inputs.map(input=>input===''?{input:'',key:{return:true}}:input==='<back>'?{input:'',key:{backspace:true}}:input==='<delete>'?{input:'',key:{delete:true}}:input==='<up>'?{input:'',key:{upArrow:true}}:{input});
 const warning='danger';cases.push({warning,rows:31,preview:true,events,trace:run(warning,31,true,events)});
}
const diffSource=fs.readFileSync(new URL('../../packages/cli/src/tui/DiffView.tsx',import.meta.url),'utf8');
const helpers=diffSource.slice(diffSource.indexOf('function pairChanges('),diffSource.indexOf('function renderText('))+diffSource.slice(diffSource.indexOf('function parseDiff('));
const diffHelpers=new Function(compile(helpers)+'\nreturn {parseDiff,pairChanges};')();
const diffs=['','--- a\n+++ b\n@@ -1,2 +1,2 @@\n same\n-old word end\n+new word end\n\\ No newline at end of file',
 '@@ -1200 +5 @@\r\n-a\r\n-b\r\n+c\r\n+d\r\n+e\r\n tail','raw\n+new\n-old\n context\n','@@ malformed @@\n--- ignored\n+++ ignored\n-x\n+x',
 '@@ -0,0 +1,2 @@\n+first\n+second','@@ -1,3 +1,2 @@\n-a one z\n-b two z\n-c\n+a ONE z\n+b TWO z',
 '@@ -1 +1 @@\n-İstanbul 😀 old\n+İstanbul 😀 new','@@ -1 +1 @@\n-a\n+ab'];
const diffCases=diffs.map(input=>({input,rows:diffHelpers.parseDiff(input),paired:diffHelpers.pairChanges(diffHelpers.parseDiff(input))}));
const localization=['Run: test','Read file','Write file','Edit file','List dir','Find files matching *.rs','Find foo','Search for bar','Unknown','in /tmp','other','This command custom behavior. Review it carefully.',...['deletes files recursively','runs with elevated privileges','formats a filesystem','writes raw disk data','rewrites or publishes git history','publishes a package','drops database objects','contains a fork bomb','writes directly to a disk device','restarts the machine','line\nbreak'].map(s=>`This command ${s}. Review it carefully.`)].map(input=>({input,summary:localizeSummary(input),reason:localizeReason(input),warning:localizeWarning(input)}));
fs.writeFileSync(new URL('../crates/coded-cli/tests/permission-fixtures.json',import.meta.url),JSON.stringify({cases,diffs:diffCases,localization},null,2)+'\n');
console.log({permission_cases:cases.length,diff_cases:diffCases.length});
