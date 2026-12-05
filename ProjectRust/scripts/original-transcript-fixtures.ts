// Execute unchanged source helpers; omit volatile item IDs only.
import fs from 'node:fs';
import {createRequire} from 'node:module';
import {theme,spinnerFrames} from '../../packages/cli/src/tui/theme.ts';
import {summarizeCall,toolStats,formatDuration} from '../../packages/cli/src/tui/format.ts';
const require=createRequire(new URL('../../packages/cli/package.json',import.meta.url));
const ts=require('typescript');
const compile=(s:string)=>ts.transpileModule(s,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
const source=fs.readFileSync(new URL('../../packages/cli/src/tui/Transcript.tsx',import.meta.url),'utf8');
const helpers=source.slice(source.indexOf('function clipLines('),source.indexOf('export function Banner('));
const {clipLines,stripCommandHeader}=new Function(compile(helpers)+'\nreturn {clipLines,stripCommandHeader};')();
const app=fs.readFileSync(new URL('../../packages/cli/src/tui/App.tsx',import.meta.url),'utf8');
const itemSource=app.slice(app.indexOf('function toolItemFromResult('),app.indexOf('function readDims('));
const itemFromResult=new Function('uid','Date','summarizeCall','toolStats',compile(itemSource)+'\nreturn toolItemFromResult;')(()=> 'stable-id',{now:()=>1700000123000},summarizeCall,toolStats);
const detailSource=source.slice(source.indexOf('  const icon ='),source.indexOf('\n  return (',source.indexOf('  const icon =')));
const detail=new Function('item','verbose','clipLines','stripCommandHeader','theme',compile(detailSource)+'\nreturn errorBlock??outputBlock??null;');
const calls=[];
for(const name of ['read_file','write_file','edit_file','list_dir','glob','grep','run_command','unknown'])for(const input of [{},{path:'src/İstanbul.rs',pattern:'*.rs',command:'printf hello'},{path:42,pattern:1.0,command:['echo','hello']},{path:'',pattern:{a:1},command:'x'.repeat(71)},{pattern:['a',null,true,{x:1}],command:'😀'.repeat(32)+'abcdefgh'}]) {
 const call={id:'call-id',name,input};calls.push({call,summary:summarizeCall(call)});
}
const contents=['','$ echo hello\nexit code: 0\n\nhello\n','$ echo hello\n\nexit code: 0\nkeep','\n\ntext\r\nnext\r\n','   ','one\ntwo\nthree\nfour\nfive\nlast\n',Array.from({length:205},(_,i)=>`output ${i}`).join('\n')];
const metas=[undefined,{}, {added:1,removed:2,durationMs:1250},{added:null,removed:3,exitCode:7,count:10,durationMs:0},{exitCode:0,durationMs:60_000},{count:1,durationMs:999.5},{count:0},{added:'x',removed:2},{count:1e21},{count:1e-7},{diff:'@@ -1 +1 @@\n-old word\n+new word',added:1,removed:1,durationMs:1500}];
const tools=[];
for(const name of ['run_command','read_file','write_file'])for(const content of contents)for(const metadata of metas)for(const isError of [false,true]) {
 const result={toolCallId:'call-id',name,content,metadata,isError};
 const call={id:'call-id',name,input:{path:'review.txt',command:'printf hello'}};
 const item=itemFromResult(result,call);delete item.id;delete item.type;delete item.callId;
 tools.push({result,call,item,compact:detail(item,false,clipLines,stripCommandHeader,theme),verbose:detail(item,true,clipLines,stripCommandHeader,theme)});
}
const clips=[];
for(const input of contents)for(const limit of [0,1,4,10,200])clips.push({input,limit,output:clipLines(input,limit)});
const stripped=contents.map(input=>({input,output:stripCommandHeader(input)}));
const durations=[-1,0,0.5,1,999,999.5,1000,1050,1150,1234,59999,60000,60500,119500,120000,1234567].map(input=>({input,output:formatDuration(input)}));
const formatElapsed=new Function(compile(app.slice(app.indexOf('function formatElapsed('),app.indexOf('function normalizeUsage(')))+'\nreturn formatElapsed;')();
const elapsed=durations.map(({input})=>({input,output:formatElapsed(input)}));
const animation=[0,79,80,119,120,799,800,2399,2400,1700000123000].map(tick=>({tick,progress:Math.floor((tick/120)%20),spinner:spinnerFrames[Math.floor(tick/80)%spinnerFrames.length]}));
fs.writeFileSync(new URL('../crates/coded-cli/tests/transcript-fixtures.json',import.meta.url),JSON.stringify({calls,tools,clips,stripped,durations,elapsed,animation},null,2)+'\n');
console.log({calls:calls.length,tools:tools.length,clips:clips.length,stripped:stripped.length,durations:durations.length});
