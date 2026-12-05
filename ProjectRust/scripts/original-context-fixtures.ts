// Original runtime oracle only; no real provider stream, user files or environment loading.
import fs from 'node:fs';
import {createHash} from 'node:crypto';
import {Agent} from '../../packages/core/src/agent/agent.ts';
const config:any={model:'fixture/model',providers:{},permissions:{allow:[],deny:[]},limits:{maxSteps:40,maxOutputChars:60000,commandTimeoutMs:120000,contextTokens:128000},ui:{theme:'dark',showTokenUsage:true},sources:[]};
const mode:any={id:'build',name:'Build',description:'',prompt:'',tools:'*',permissions:{read:'allow',write:'ask',shell:'ask',network:'ask'}};
const provider:any={id:'fixture',async *stream(){throw Error('Oracle must never call a provider');}};
function agent(messages:any[],window:number){return new Agent({workspace:'/fixture-context-only',provider,providerId:'fixture',model:'fixture/model',config,mode,messages,contextWindow:window});}
function pack(value:any):any {
 if(typeof value==='string'&&value.length>120){const runs:any[]=[];for(const c of value){const last=runs.at(-1);if(last?.[0]===c)last[1]++;else runs.push([c,1]);}return {$runs:runs};}
 if(Array.isArray(value))return value.map(pack);
 if(value&&typeof value==='object')return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,pack(v)]));
 return value;
}
const user=(content:string)=>({role:'user',content});
const assistant=(content:string,toolCalls?:any[])=>({role:'assistant',content,...(toolCalls?{toolCalls}:{})});
const tool=(id:string,content:string)=>({role:'tool',result:{toolCallId:id,name:'write_file',content,isError:false,metadata:{durationMs:12}}});
const call=(id:string,size:number,name='write_file')=>({id,name,input:{path:'fixture.txt',content:'x'.repeat(size),old_string:'😀'.repeat(251),new_string:'y'.repeat(size)}});
const families:any[][]=[[],[tool('orphan','old')],[user('first'),assistant('last')],[user('x'.repeat(40000)),assistant('y'.repeat(40000))]];
for(const size of [499,500,501,4000,4001,16000]){
 const old=[user('old'),assistant('write',[call('w',size)]),tool('w','T'.repeat(size))];
 families.push([...old,...Array.from({length:8},(_,i)=>i%2?assistant(`answer ${i}`):user(`prompt ${i}`))]);
 families.push([...old,...Array.from({length:7},(_,i)=>user(`prompt ${i}`))]);
}
families.push([tool('orphan','T'.repeat(8000)),...Array.from({length:16},(_,i)=>user('x'.repeat(8000)+i))]);
families.push([user('x'.repeat(64000)),assistant('pair',[call('one',600),call('two',600)]),tool('one','T'.repeat(12000)),tool('two','😀'.repeat(2200)),user('latest')]);
families.push([assistant('pair',[call('one',600)]),tool('one','T'.repeat(12000)),tool('one','T'.repeat(12000))]);
families.push([assistant('non-file',[call('read',600,'read_file')]),...Array.from({length:10},()=>user('small'))]);
const cases=[];
for(const messages of families)for(const window of [1,8000,10000,10001,128000])for(const system of ['system','S'.repeat(12000)]){
 const instance:any=agent(messages,window);
 const before=JSON.stringify(instance.messages);
 const prepared=instance.prepareMessages(system);
 if(JSON.stringify(instance.messages)!==before)throw Error('Source history mutated');
 cases.push({messages:pack(messages),window,system:pack(system),expected:pack(prepared)});
}
const retained=[];
for(const messages of families)for(const count of [0,1,2,3,8,100]){
 const instance:any=agent(messages,128000);instance.totals={inputTokens:23,outputTokens:8};
 const length=instance.retainRecent(count);
 retained.push({messages:pack(messages),count,length,expected:pack(instance.messages),usage:instance.usage,zeroSliceDefect:count===0&&length>0,leadingOrphanDefect:instance.messages[0]?.role==='tool'});
}
fs.writeFileSync('docs/evidence/original-context.json',JSON.stringify({sources:['packages/core/src/agent/agent.ts','packages/core/src/utils/text.ts'].map(path=>({path,sha256:createHash('sha256').update(fs.readFileSync('../'+path)).digest('hex')})),cases,retained},null,2)+'\n');
console.log(JSON.stringify({preparations:cases.length,retentions:retained.length,zeroCountDefect:retained.filter(c=>c.zeroSliceDefect).length}));
