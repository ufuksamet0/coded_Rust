import fs from 'node:fs';
import {estimateHeight,estimateTailHeight,windowItems} from '../../packages/cli/src/tui/layout.ts';
const samples:any[]=[{type:'user',text:'hello\nİstanbul 😀'},{type:'assistant',text:'# Heading\n'+'long content '.repeat(40)},{type:'tool',name:'read_file',output:'a\r\nb\nc\nd\ne\n'}, {type:'tool',name:'write_file',output:'written',diff:'@@ -1 +1 @@\n-old\n+new\n'}, {type:'notice',text:'\u001b[31mcolored\u001b[0m \u001b[?25hflag 🇹🇷'}, {type:'error',text:'failure\n'.repeat(5)},{type:'assistant',text:'e\u0301\t😀'.repeat(50)},{type:'user',text:''},{type:'tool',name:'unknown',output:'',diff:''}];
const banner={type:'banner',workspace:'/isolated',model:'test',version:'test'};
const datasets=[[banner],[banner,...samples],[banner,...samples.slice().reverse()], [banner,...Array.from({length:200},(_,i)=>samples[i%samples.length])]];
const estimates=[];
for(const item of [banner,...samples])for(const width of [0,1,8,16,24,52,80,120])estimates.push({item,width,output:estimateHeight(item as any,width)});
const windows=[],tails=[];
for(let dataset=0;dataset<datasets.length;dataset++)for(const width of [0,16,24,52,80,120]) {
 const items=datasets[dataset].map((item,id)=>({...item,id}));
 for(const height of [0,1,4,10,20,35,100])for(const back of [0,1,3,7,items.length,items.length+3]) {
  const result=windowItems(items as any,width,height,back);
  windows.push({dataset,width,height,back,output:{start:result.hiddenAbove,end:result.hiddenAbove+result.visible.length,hiddenAbove:result.hiddenAbove,scrolled:result.scrolled}});
 }
 for(const limit of [0,1,4,10,20,100,10000])tails.push({dataset,width,limit,output:estimateTailHeight(items as any,width,limit)});
}
fs.writeFileSync(new URL('../crates/coded-cli/tests/window-fixtures.json',import.meta.url),JSON.stringify({datasets,estimates,windows,tails},null,2)+'\n');
console.log({estimates:estimates.length,windows:windows.length,tails:tails.length});
