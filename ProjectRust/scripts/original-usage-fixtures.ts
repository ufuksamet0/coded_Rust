// Execute the original formatting and usage statements without modifying them.
import fs from 'node:fs';
import {createRequire} from 'node:module';
import {formatTokens,estimateCost,sparkline} from '../../packages/cli/src/tui/format.ts';
const require=createRequire(new URL('../../packages/cli/package.json',import.meta.url));
const ts=require('typescript');
const compile=(source:string)=>ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
const app=fs.readFileSync(new URL('../../packages/cli/src/tui/App.tsx',import.meta.url),'utf8');
const status=fs.readFileSync(new URL('../../packages/cli/src/tui/StatusBar.tsx',import.meta.url),'utf8');
const sidebar=fs.readFileSync(new URL('../../packages/cli/src/tui/Sidebar.tsx',import.meta.url),'utf8');
const contextBar=new Function(compile(status.slice(status.indexOf('function contextBar(')))+'\nreturn contextBar;')();
const percentage=new Function(compile(sidebar.slice(sidebar.indexOf('function percentage('),sidebar.indexOf('function cpuLabel(')))+'\nreturn percentage;')();
const usageCase=app.slice(app.indexOf("case 'usage': {"),app.indexOf("case 'exit':",app.indexOf("case 'usage': {")));
const summary=new Function('tokens','modelRef','usageHistoryRef','formatTokens','estimateCost','sparkline','addNotice',compile(`switch ('usage') { ${usageCase} }`));
const counts=new Set([0,1,999,1000,9999,10000,999499,999500,999999,1000000,999999999,Number.MAX_SAFE_INTEGER]);
for(let value=1000;value<=20000;value+=50)counts.add(value);
for(let value=1000000;value<=3000000;value+=50000)counts.add(value);
const tokens=[...counts].sort((a,b)=>a-b).map(input=>({input,output:formatTokens(input)}));
const models=['anthropic/claude-opus-4','opus-4','ANTHROPIC/CLAUDE-SONNET-4','sonnet-4','haiku','claude-custom','openai/gpt-5-mini','openai/gpt-4.1-mini','openai/gpt-4o-mini','openai/o4-mini','o3','o1','google/gemini-2.5-pro','gemini-unknown','local/test','OLLAMA/test','fixture/test','local/gpt-5','claude-haiku-opus-4'];
const costs=[],summaries=[];
for(const model of models)for(const [inputTokens,outputTokens] of [[0,0],[20,15],[1000,5000],[1000000,2000000],[12345,67890]]) {
 const usage={inputTokens,outputTokens};
 const output=estimateCost(model,inputTokens,outputTokens);
 const bits=Buffer.alloc(8);bits.writeDoubleBE(output);
 costs.push({model,usage,output,outputBits:bits.toString('hex')});
 for(const history of [[],[{inputTokens:5,outputTokens:3}],[{inputTokens:4,outputTokens:10},{inputTokens:8,outputTokens:20},{inputTokens:2,outputTokens:0}]]) {
  let output='';summary(usage,model,{current:history},formatTokens,estimateCost,sparkline,(text:string)=>output=text);
  summaries.push({model,usage,history,output});
 }
}
const bars=[];
for(const used of [0,1,5,50,100,128000,256000,Number.MAX_SAFE_INTEGER])for(const budget of [0,10,100,128000])for(const width of [0,1,6,12])bars.push({used,budget,width,output:contextBar(used,budget,width),percentage:percentage(used,budget)});
const sparks=[[],[0],[1],[0,0,0],[1,2,3,4,5,6,7,8],[10,20,0],[1,14],[Number.MAX_SAFE_INTEGER,1,0]].map(input=>({input,output:sparkline(input)}));
const rateSource=app.slice(app.indexOf('const elapsedSec = Math.max(0.2,'),app.indexOf('break;',app.indexOf('const elapsedSec = Math.max(0.2,')));
const rate=new Function('Date','turnStartUsageRef','turnOutputCharsRef','setTokPerSec',compile(rateSource));
const rates=[];
for(const deltas of [['hello'],['😀','İstanbul',' e\u0301'],['a','b','c'],[''],['a'.repeat(400)]])for(const elapsedMs of [0,1,100,200,500,1000,10000]) {
 let units=0,output=0;
 for(const delta of deltas) {units+=delta.length;rate({now:()=>elapsedMs},{current:{at:0}},{current:units},(n:number)=>output=n);}
 rates.push({deltas,elapsedMs,output});
}
const output={tokens,costs,summaries,bars,sparks,rates};
fs.writeFileSync(new URL('../crates/coded-cli/tests/usage-fixtures.json',import.meta.url),JSON.stringify(output,null,2)+'\n');
console.log(Object.fromEntries(Object.entries(output).map(([k,v])=>[k,v.length])));
