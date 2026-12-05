// Execute the original Zod schema and merge function without loading user files/env.
import fs from 'node:fs';
import crypto from 'node:crypto';
import {createRequire} from 'node:module';
import ts from 'typescript';
const source=fs.readFileSync('../packages/core/src/config.ts','utf8');
const require=createRequire(new URL('../../packages/core/src/config.ts',import.meta.url));
const {z}=require('zod');
function extract(start,end){const a=source.indexOf(start),b=source.indexOf(end,a);if(a<0||b<a)throw Error('Schema boundary');return ts.transpileModule(source.slice(a,b).replaceAll('export ',''),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;}
const schema=new Function('z',extract('export const providerConfigSchema','export type ConfigFile')+'\nreturn fileSchema;')(z);
const merge=new Function(extract('export function mergeConfig','/**\n * Fill in sensible defaults')+'\nreturn mergeConfig;')();
const base={model:'anthropic/claude-sonnet-4-5',providers:{},permissions:{allow:[],deny:[]},limits:{maxSteps:40,maxOutputChars:60000,commandTimeoutMs:120000,contextTokens:128000},ui:{theme:'dark',showTokenUsage:true},sources:[]};
const raws=['{}','null','[]','false','1','{"maxTokens":1.0}','{"maxTokens":1e2}','{"providers":{"x":{"contextWindow":128.0}}}','{"limits":{"maxSteps":4.0,"maxOutputChars":100.0,"commandTimeoutMs":12.0,"contextTokens":128.0}}'];
const add=v=>raws.push(JSON.stringify(v));
for(const value of [null,false,true,'1',0,-1,0.5,1,2,9007199254740991,9007199254740992]){
 add({temperature:value});add({maxTokens:value});
 for(const field of ['maxSteps','maxOutputChars','commandTimeoutMs','contextTokens'])add({limits:{[field]:value}});
 add({providers:{x:{contextWindow:value}}});
}
for(const field of ['model','$schema'])for(const value of [null,1,false,{},''])add({[field]:value});
for(const field of ['type','apiKey','baseURL','headers','models','tools','enabled'])for(const value of [null,1,{},[],false,'fixture'])add({providers:{x:{[field]:value}}});
for(const field of ['providers','modes','limits','ui','permissions'])for(const value of [null,1,[],{}, {future:{nested:null}}])add({[field]:value});
for(const mode of [{name:'Review'},{name:'Review',permissions:{}},{name:'Review',permissions:{read:'deny'}},{name:'Review',tools:[]},{name:'Review',tools:['read_file'],autoAllow:[]},{name:'Review',id:null,future:{nested:null}},{name:'Review',permissions:{read:'allow',future:null}},{name:'Review',tools:'bad'},{name:null},{name:'Review',description:null},{name:'Review',autoAllow:null}])add({modes:{review:mode}});
for(const value of [{future:null},{ui:{future:null}},{limits:{future:null}},{permissions:{future:null}},{providers:{x:{future:null}}},{providers:{x:{headers:{Authorization:null}}}},{modes:{x:{name:'X',future:null}}},{ui:{theme:'light',showTokenUsage:false}},{permissions:{allow:['read'],deny:[]}},{providers:{x:{headers:{'X-Test':'fixture'},models:['one'],tools:false,enabled:false}}}])add(value);
const cases=raws.map(raw=>{const result=schema.safeParse(JSON.parse(raw));return result.success?{raw,valid:true,merged:merge(base,result.data)}:{raw,valid:false,paths:result.error.issues.map(i=>i.path.join('.'))};});
const wide=['{"maxTokens":9007199254740993}','{"maxTokens":100000000000000000000}'].map(raw=>({raw,originalValid:schema.safeParse(JSON.parse(raw)).success,parsed:JSON.parse(raw)}));
fs.writeFileSync('docs/evidence/original-config-validation.json',JSON.stringify({source:'packages/core/src/config.ts',sha256:crypto.createHash('sha256').update(source).digest('hex'),cases,wideNumericObservations:wide},null,2)+'\n');
console.log(JSON.stringify({cases:cases.length,valid:cases.filter(c=>c.valid).length,wide}));
