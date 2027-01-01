// SPDX-License-Identifier: MPL-2.0
import {zipSync,strToU8} from 'fflate';
import {loadLanguages,languagePicker} from '../docs/languages.js';
import {columns,compile,draft,kinds,label,readDraft,role,topics,widgets} from './publication.mjs';

const $=id=>document.getElementById(id);
function node(tag,text='',cls=''){
  const el=document.createElement(tag);
  el.textContent=text;
  el.className=cls;
  return el;
}
function button(text,fn,title=text,disabled=false){
  const b=node('button',text);
  b.title=title;
  b.setAttribute('aria-label',title);
  b.disabled=disabled;
  b.onclick=()=>{fn();changed()};
  return b;
}
function option(s,key=s){return new Option(s,key)}
function field(name,value,update,lines=0){
  const el=node(lines?'textarea':'input');
  el.dir='auto';
  el.placeholder=name;
  el.setAttribute('aria-label',name);
  if(lines)el.rows=lines;
  el.value=value;
  el.oninput=()=>update(el.value);
  return el;
}
function status(text,error=false){
  $('status').textContent=text;
  $('status').className=error?'error':'';
  if(error)$('status').scrollIntoView();
}
let d=draft(),current=0,dirty=false;
const lesson=()=>d.lessons[current], pickers={};
function changed(){
  if(!dirty||$('status').className)status('Unsaved changes · Save a draft before closing this tab.');
  dirty=true;
}
window.addEventListener('beforeunload',e=>{if(dirty){e.preventDefault();e.returnValue=true}});
function desk(){
  const active=new Set(d.lessons.flatMap(l=>l.blocks.map(role)));
  $('preview').replaceChildren();
  for(const col of columns(d.layout,active)){
    const div=node('div');
    for(const w of col)div.append(node('span',label(w),w));
    $('preview').append(div);
  }
  $('tools').replaceChildren();
  for(const w of widgets){
    if(!['reader','notebook'].includes(w)&&!active.has(w))continue;
    const l=node('label',label(w),'tool'),s=node('select');
    if(w!=='reader')s.add(option('Closed',0));
    for(let n=1;n<=3;n++)s.add(option('Column '+n,n));
    s.value=d.layout[w];
    s.onchange=()=>{d.layout[w]=Number(s.value);changed();desk()};
    l.append(s);
    $('tools').append(l);
  }
}
function list(){
  $('lessons').replaceChildren();
  $('start').replaceChildren();
  d.lessons.forEach((l,i)=>{
    const name=(i+1)+'. '+(l.title||'Untitled');
    const b=node('button',name);
    b.title=name;
    b.onclick=()=>{current=i;render()};
    if(i===current)b.className='active';
    $('lessons').append(b);
    $('start').add(option(name,i));
  });
  $('start').value=d.start;
}
function grid(article,b){
  const s=node('select');
  s.setAttribute('aria-label','Table tool');
  s.add(option('Reader only',''));
  for(const r of topics)s.add(option(label(r),r));
  s.value=b.role;
  s.onchange=()=>{b.role=s.value;changed();render()};
  article.firstChild.firstChild.after(s);
  const box=node('div','','grid'),table=node('table');
  b.rows.forEach((row,i)=>{
    const tr=table.insertRow();
    row.forEach((v,j)=>{
      const cell=node(i?'td':'th'),input=field('Row '+(i+1)+' column '+(j+1),v,t=>row[j]=t);
      input.placeholder='';
      input.onpaste=e=>{
        const data=e.clipboardData.getData('text/plain');
        if(!data.includes('\t'))return;
        e.preventDefault();
        const rows=data.replace(/\r?\n$/,'').split(/\r?\n/).map(r=>r.split('\t'));
        const width=rows.reduce((n,r)=>Math.max(n,j+r.length),row.length);
        if(width>12||i+rows.length>1000)return status('Paste up to 12 columns and 1,000 rows.',true);
        while(b.rows.length<i+rows.length)b.rows.push([]);
        for(const r of b.rows)while(r.length<width)r.push('');
        rows.forEach((r,y)=>r.forEach((t,x)=>b.rows[i+y][j+x]=t));
        changed();render();
      };
      cell.append(input);tr.append(cell);
    });
  });
  box.append(table);
  const tools=node('div','','controls');
  tools.append(button('＋ Row',()=>{b.rows.push(b.rows[0].map(()=>''));render()}),
    button('＋ Column',()=>{b.rows.forEach(r=>r.push(''));render()},'Add column',b.rows[0].length>=12),
    button('− Row',()=>{if(confirm('Remove the last row?')){b.rows.pop();render()}},'Remove last row',b.rows.length<2),
    button('− Column',()=>{if(confirm('Remove the last column?')){b.rows.forEach(r=>r.pop());render()}},'Remove last column',b.rows[0].length<2));
  article.append(box,tools,node('p','First row is the header. Paste tab-separated cells from a spreadsheet.'));
}
function render(){
  list();desk();
  $('number').textContent='Lesson '+(current+1);
  $('delete').disabled=d.lessons.length===1;
  $('title').value=lesson().title;
  $('blocks').replaceChildren();
  const blocks=lesson().blocks;
  blocks.forEach((b,i)=>{
    const article=node('article'),bar=node('div','','controls');
    const move=delta=>{blocks.splice(i+delta,0,...blocks.splice(i,1));render()};
    bar.append(node('strong',label(b.type)),button('↑',()=>move(-1),'Move up',!i),
      button('↓',()=>move(1),'Move down',i===blocks.length-1),
      button('×',()=>{if(confirm('Remove this block?')){blocks.splice(i,1);render()}},'Remove block'));
    article.append(bar);
    if(role(b))article.append(field(b.type==='dictionary'?'Headword':'Topic heading',b.title,v=>b.title=v));
    if(b.type==='table')grid(article,b);
    else article.append(field(b.type==='dictionary'?'Definition':'Source text',b.text,v=>b.text=v,b.type==='paragraph'?5:2));
    $('blocks').append(article);
  });
}
function download(data,suffix){
  const link=node('a');
  link.href=URL.createObjectURL(new Blob([data],{type:'application/octet-stream'}));
  link.download=d.id+suffix;
  link.click();
  setTimeout(()=>URL.revokeObjectURL(link.href),30000);
}
async function init(){
  await loadLanguages(typeof EDITOR_LANGUAGES==='undefined'?null:EDITOR_LANGUAGES);
  const names={title:'Book title',author:'Author',study_language:'Study language',explanation_language:'Explanation language',
    source:'Source or citation',license:'Licence',rights_holder:'Rights holder',credit:'Attribution',version:'Edition version'};
  for(const [k,name] of Object.entries(names)){
    const el=field(name,d.meta[k]||'',v=>d.meta[k]=v),l=node('label',name);
    el.id='meta-'+k;
    el.maxLength=1800;
    l.append(el);
    if(k.endsWith('_language')){
      el.placeholder='Name or code';
      el.oninput=null;
      pickers[k]=languagePicker(el,()=>{},true);
      el.addEventListener('input',()=>d.meta[k]=pickers[k].value);
    }
    $(['title','author','study_language','explanation_language'].includes(k)?'metadata':'rights').append(l);
  }
  document.querySelector('main').oninput=changed;
  for(const k of kinds)$('kind').add(option(label(k),k));
  $('title').oninput=()=>{lesson().title=$('title').value;list()};
  $('start').onchange=()=>{d.start=Number($('start').value);changed()};
  $('new').onclick=()=>{current=d.lessons.push({title:'',blocks:[]})-1;changed();render();$('title').focus()};
  $('delete').onclick=()=>{
    if(d.lessons.length===1||!confirm('Remove this whole lesson?'))return;
    d.lessons.splice(current,1);
    if(current===d.start)d.start=0;
    else if(current<d.start)d.start--;
    current=Math.min(current,d.lessons.length-1);
    changed();render();
  };
  $('add').onclick=()=>{
    const type=$('kind').value;
    lesson().blocks.push(type==='table'?{type,title:'',role:'',rows:[['',''],['','']]}:{type,title:'',text:''});
    changed();render();$('blocks').lastChild.querySelector('input,textarea').focus();
  };
  $('save').onclick=()=>{download(JSON.stringify(d),'.losdraft');dirty=false;status('Draft downloaded. Reopen it here to continue editing.')};
  $('load').onclick=()=>$('file').click();
  $('file').onchange=async()=>{
    const f=$('file').files[0];
    $('file').value='';
    if(!f)return;
    try{
      if(f.size>16*1024*1024)throw Error('Choose a draft smaller than 16 MiB.');
      const next=readDraft(await f.text());
      if(dirty&&!confirm('Replace the current unsaved draft?'))return;
      d=next;current=d.start;
      for(const k of Object.keys(names)){
        const el=pickers[k]||$('meta-'+k);
        el.value=d.meta[k]||'';
        if(pickers[k])d.meta[k]=el.value;
      }
      dirty=false;render();status('Draft opened locally.');
    }catch(e){status(e.message,true)}
  };
  $('export').onclick=()=>{
    try{
      const files=compile(d);
      const archive=Object.fromEntries(Object.entries(files).map(([k,v])=>[d.id+'.losbook/'+k,strToU8(v)]));
      download(zipSync(archive),'.zip');
      status('Edition exported. Save a draft to continue editing or submit it for review.');
    }catch(e){document.querySelector('details').open=true;status(e.message,true)}
  };
  render();
  document.querySelector('main').hidden=false;
  status('Local editing · Save a draft to keep your work. Nothing is uploaded here.');
}
init().catch(e=>status(e.message,true));
