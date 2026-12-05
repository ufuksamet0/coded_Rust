// Execute unchanged original Markdown functions; production has no JS renderer.
import fs from 'node:fs';
import {createRequire} from 'node:module';
import {theme,applyTheme} from '../../packages/cli/src/tui/theme.ts';
import wrapText from '../../packages/cli/node_modules/ink/build/wrap-text.js';
const require=createRequire(new URL('../../packages/cli/package.json',import.meta.url));
const ts=require('typescript'),React=require('react');
const source=fs.readFileSync(new URL('../../packages/cli/src/tui/Markdown.tsx',import.meta.url),'utf8');
const compile=(code:string)=>ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.React,module:ts.ModuleKind.None}}).outputText;
const helpers=source.slice(source.indexOf('function isSpecial('),source.indexOf('export function Markdown('));
const parser=source.slice(source.indexOf('function parseBlocks('),source.indexOf('function renderBlock('));
const parse=new Function(compile(helpers+parser)+'\nreturn parseBlocks;')();
const inlineSource=source.slice(source.indexOf('export function renderInline('),source.indexOf('function TableBlock(')).replace('export function','function');
const inline=new Function('React','Text','theme',compile(inlineSource)+'\nreturn renderInline;')(React,'Text',theme);
const inputs=['','hello\nworld','a\n\nb\n','# H1\n## H2\n### H3\n#### H4\n##### H5\n###### H6\n####### plain',
 '## **literal heading**','heading\r\n\r\ntext\r\n','```rust\nfn main() {}\n```','  ```ts\nconst x = 1;\n  ```\nnext',
 '```\nunterminated\n','````js\nx\n```','```unknown language\n\n```','- one\n  + two\n\t* tab\n23. ordered\n4) other',
 '- [ ] todo\n- [x] done\n- [X] DONE\n- [x]literal\n- [ ]\n- [x]  spaced','> quoted\n> **bold**\n>\n> tail\nplain',
 '---\n***\n___\n--\n* * *','| a | b |\n| :-- | --: |\n| one | two |\n| short |\n| extra | cells | ignored |',
 '| not | a table |\n| missing delimiter |\nparagraph','| |\n|-|\n||','paragraph\n- x\nnext\n# heading',
 'a\n- x\u2028y\nz','> a\n> x\u2028y\n> z','\ufeff```text\nx\n```','\u0085```not a fence','\u00a0\n\u0085',
 '| escaped\\|pipe | b |\n|--|--|\n| x | y |','| Column | Value |\n|--|--|\n'+Array.from({length:23},(_,i)=>`| ${i} | value |`).join('\n')];
for(const indent of ['',' ','  ','\t','\u00a0']) for(const marker of ['-','+','*','12.','12)']) inputs.push(`${indent}${marker} item\nnext`);
const blocks=inputs.map(input=>({input,output:parse(input)}));
function spans(nodes:any,style:any={color:null,bold:false,italic:false,underline:false},out:any[]=[]):any[] {
 if(Array.isArray(nodes)) {for(const node of nodes)spans(node,style,out);}
 else if(typeof nodes==='string') {
  const last=out.at(-1);
  if(last && ['color','bold','italic','underline'].every(key=>last[key]===style[key]))last.text+=nodes;
  else out.push({text:nodes,...style});
 }
 else if(nodes?.props) {const p=nodes.props;spans(p.children,{color:p.color??style.color,bold:p.bold??style.bold,italic:p.italic??style.italic,underline:p.underline??style.underline},out);}
 return out;
}
const inlines=[];
for(const name of ['dark','light'] as const) {applyTheme(name);for(const input of ['plain','a `code` **bold** __strong__ *italic* _other_',
 '[label](https://example.test/a)','**a_b** and _b*c_','***nested***','malformed ` **x * _a','code `**raw**` after',
 '[İstanbul 😀](path/to/file)','line\n**next**','**bad\nline**','__a__**b**_c_*d*','[label](url(with-parenthesis))'])inlines.push({theme:name,input,output:spans(inline(input))});}
const wrapping=[];
for(const input of ['hello world',' a   b ','abcdefghi xy','ab abcdefghijk','İstanbul 😀 中文','cafe\u0301 xyz','one\ntwo\n','a\tb','\tlet x = 1;','👨‍👩‍👧‍👦 🇹🇷 z',''])
 for(const width of [1,2,5,8,12,20,40])wrapping.push({input,width,output:wrapText(input,width,'wrap').split('\n')});
const high=require('cli-highlight');
const highlightRequire=createRequire(require.resolve('cli-highlight'));highlightRequire('chalk').level=1;
const languages=high.listLanguages();
const highlighting=[{lang:'rust',source:'fn main() { let n = 42; println!("hello"); } // comment'},
 {lang:'typescript',source:'const answer: number = 42; // comment'},{lang:'json',source:'{"key": true, "n": 42}'},
 {lang:'python',source:'def hello():\n    return "world"'},{lang:'unknown-lang',source:'plain <text> stays'}].map(row=>({...row,
 ansi:(()=>{try{return high.highlight(row.source,{language:row.lang,ignoreIllegals:true});}catch{return row.source;}})()}));
fs.writeFileSync(new URL('../crates/coded-cli/tests/markdown-fixtures.json',import.meta.url),JSON.stringify({blocks,inlines,wrapping,languages,highlighting},null,2)+'\n');
console.log(`Captured ${blocks.length} block, ${inlines.length} inline, ${wrapping.length} wrap cases and ${languages.length} languages.`);
