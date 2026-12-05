import fs from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';
import ts from 'typescript';
import {buildSystemPrompt} from '../../packages/core/src/agent/prompt.ts';
const root=process.cwd();
const temp=await fs.mkdtemp(path.join(root,'test-data/prompt-oracle-'));
const mode:any={id:'fixture',name:'Review',description:'Inspect this fixture',prompt:'Keep changes small.',tools:'*',permissions:{read:'allow',write:'ask',shell:'ask',network:'ask'}};
const bytes=(s:string)=>[...Buffer.from(s)];
const cases:any[]=[
 {name:'empty',files:{},dirs:[]},
 {name:'instruction-order-and-BOM',files:{'CODED.md':bytes('  First\r\nline.  '),'AGENTS.md':bytes('\ufeff Agent guide \ufeff'),'CLAUDE.md':bytes('\ufeff\u2000  '),'.coded/instructions.md':bytes(' Last guide ')},dirs:[]},
 {name:'invalid-utf8',files:{'CODED.md':[255,97,240,159,146]},dirs:[]},
 {name:'BOM-at-exact-boundary',files:{'AGENTS.md':bytes('\ufeff'+'x'.repeat(8000)+'\ufeff')},dirs:[]},
 {name:'truncated-instructions',files:{'AGENTS.md':bytes('x'.repeat(10001))},dirs:[]},
 {name:'NEL-is-not-JS-whitespace',files:{'CODED.md':bytes('\u0085')},dirs:[],extra:'\u0085'},
 {name:'extra-BOM-trim',files:{},dirs:[],extra:'\ufeff Extra user instructions \ufeff'},
 {name:'blank-extra',files:{},dirs:[],extra:'\ufeff \u3000'},
 {name:'directory-prefix-order',files:{'a.txt':bytes('a'),'src.rs':bytes('x'),'.env.example':bytes('safe'),'.hidden':bytes('hidden')},dirs:['a','src','node_modules','.git']},
 {name:'directory-instruction-is-ignored',files:{'CODED.md.txt':bytes('x')},dirs:['CODED.md']},
 {name:'forty-visible-entries',files:Object.fromEntries(Array.from({length:45},(_,i)=>[`item${String(i).padStart(2,'0')}.txt`,bytes('x')])),dirs:['item00','item01','node_modules','.hidden']},
 {name:'unicode-entries',files:{'λdir.a':bytes('x'),'😀.txt':bytes('x'),'𐀀.txt':bytes('x'),'\ue000.txt':bytes('x')},dirs:['λdir']},
 {name:'inside-links',files:{'guide.md':bytes(' Inside guide ')},dirs:['folder'],links:[['CODED.md','guide.md'],['linked-folder','folder']]},
 {name:'escape-link',files:{},dirs:[],links:[['CODED.md','../outside.md']],outside:' Outside test-owned instructions ',boundary:true},
];
function normalize(text:string,workspace:string){return text.replaceAll(workspace,'<WORKSPACE>').replace(/^- Platform:.*$/m,'- Platform: <PLATFORM>').replace(/^- Shell:.*$/m,'- Shell: <SHELL>').replace(/^- Date:.*$/m,'- Date: <DATE>').replace(/^- Git:.*$/m,'- Git: <GIT>');}
try {
 for(let i=0;i<cases.length;i++){
  const c=cases[i],parent=path.join(temp,String(i)),workspace=path.join(parent,'workspace');
  await fs.mkdir(workspace,{recursive:true});
  await fs.mkdir(path.join(parent,'.git'),{recursive:true});
  for(const name of c.dirs)await fs.mkdir(path.join(workspace,name),{recursive:true});
  for(const [name,data] of Object.entries(c.files)){
   const file=path.join(workspace,name);await fs.mkdir(path.dirname(file),{recursive:true});await fs.writeFile(file,Buffer.from(data as number[]));
  }
  if(c.outside)await fs.writeFile(path.join(parent,'outside.md'),c.outside);
  for(const [name,target] of c.links??[])await fs.symlink(target,path.join(workspace,name));
  const options={workspace,mode,model:'fixture-model',provider:'fixture',extraInstructions:c.extra};
  c.expected=normalize(await buildSystemPrompt(options),workspace);
  if(c.boundary){await fs.rename(path.join(parent,'outside.md'),path.join(parent,'outside-held.md'));c.expectedSafe=normalize(await buildSystemPrompt(options),workspace);}
 }
 const source=await fs.readFile('../packages/core/src/agent/prompt.ts','utf8');
 const a=source.indexOf('async function gitContext('),b=source.indexOf('\nasync function topLevelEntries(',a);
 if(a<0||b<a)throw Error('Original Git function boundary');
 const code=ts.transpileModule(source.slice(a,b),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const gitCases:any[]=[];
 const ok=(stdout:string)=>({code:0,stdout,timedOut:false,aborted:false});
 for(const [branch,status] of [
  [ok(' main \n'),ok(' ## main\n M file\n')],
  [ok('main\n'),{...ok('must not appear'),code:1}],
  [ok('main\n'),{...ok('must not appear'),timedOut:true}],
  [{...ok('partial'),code:128},ok('unused')],
  [{...ok('partial'),timedOut:true},ok('unused')],
  [{...ok('partial'),aborted:true},ok('unused')],
  [ok(' \n'),ok(' \n')],
  [ok('\ufeffmain\ufeff'),ok('A\r\nB\r\n')],
  [ok('\u0085main\u0085'),ok('A\nB')],
  [ok('main'),ok(Array.from({length:25},(_,i)=>`line ${i}`).join('\n'))],
 ]){
  const mock=async (_program:string,args:string[])=>{const value=args[0]==='rev-parse'?branch:status;if(value.code!==0||value.timedOut||value.aborted)throw Error('Controlled exec failure');return {stdout:value.stdout};};
  const fn=new Function('execFileAsync',code+'\nreturn gitContext;')(mock);
  gitCases.push({branch,status,expected:(await fn('/fixture'))??null});
 }
 await fs.writeFile('docs/evidence/original-prompt.json',JSON.stringify({host:{platform:os.platform(),arch:os.arch(),release:os.release()},mode,cases,gitCases},null,2)+'\n');
 console.log(JSON.stringify({promptCases:cases.length,gitCases:gitCases.length}));
}finally{await fs.rm(temp,{recursive:true,force:true});}
