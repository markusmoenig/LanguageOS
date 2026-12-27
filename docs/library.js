// SPDX-License-Identifier: MPL-2.0
import {loadLanguages,languagePicker,direction,output,keywords,name} from './languages.js';
const $=selector=>document.querySelector(selector);
const full=!!$('#catalog');
const names={book:'Book',translation:'Translation',grammar:'Grammar',dictionary:'Dictionary',script:'Script guide'};
const subject=m=>m.study_language;

const belongs=(parent,tr)=>parent.kind==='book' && tr.kind==='translation' &&
  tr.work===parent.work && (!tr.translated_from||parent.id===tr.translated_from);
const normalize=text=>text.normalize('NFKD').replace(/\p{M}/gu,'').toLowerCase().replace(/[’']/g,'');
function make(tag,text,cls){
  const element=document.createElement(tag);
  if(text)element.textContent=text;
  if(cls)element.className=cls;
  return element;
}
function link(label,href,cls){
  const a=make('a',label,cls);a.href=href;return a;
}
function editionURL(id){
  return '/library?'+new URLSearchParams({edition:id});
}
function size(bytes){
  return new Intl.NumberFormat('en',{maximumFractionDigits:1}).format(bytes<1e6?bytes/1000:bytes/1e6)+(bytes<1e6?' KB':' MB');
}
function detail(item,all,back){
  const box=$('#edition');
  $('#catalog').hidden=true;
  box.hidden=false;
  box.append(link('← Browse Library',back,'back'));
  if(!item){
    box.append(make('h1','Edition unavailable'),make('p','This edition is no longer listed. Explore the current Library to find a related text.'));
    return;
  }
  const {meta:m,preview,sha256,bytes}=item;
  document.title=m.title+' · LanguageOS Library';
  const main=make('section'),side=make('aside'),layout=make('div',null,'edition-layout');
  box.append(make('div',names[m.kind]+' · '+direction(m),'eyebrow'),make('h1',m.title),layout);
  layout.append(main,side);
  main.append(make('h3',[m.author,m.translator&&'Translated by '+m.translator].filter(Boolean).join(' · ')));
  if(m.description)main.append(make('p',m.description));
  if(preview){
    const quote=make('blockquote',preview);quote.dir='auto';
    main.append(make('div','Preview','eyebrow'),quote);
  }
  if(item.tools.length){
    const tools=make('ul');
    for(const tool of item.tools)tools.append(make('li',tool.title+(tool.role==='script'?' · Script window':'')));
    main.append(make('h3','Included in this course'),tools);
  }
  const related=all.filter(({meta})=>belongs(m,meta)||belongs(meta,m));
  if(related.length){
    main.append(make('h3',m.kind==='translation'?'Original text':'Translations'));
    for(const {meta} of related)main.append(link([name(output(meta)),meta.title,meta.translator].filter(Boolean).join(' · '),editionURL(meta.id),'related'));
  }
  if(m.parts?.length>1){
    const parts=make('details');
    parts.append(make('summary','Contents · '+m.parts.length+' parts'),make('p',m.parts.map(p=>p.label).join(' · ')));
    main.append(parts);
  }
  const download=link('Download package · '+size(bytes),'/packages/'+sha256+'.losbook.zip','btn');
  download.download=m.id.replace(/[^a-zA-Z0-9._-]/g,'-')+'.losbook.zip';
  const copy=make('button','Copy edition link','outline');
  copy.onclick=async()=>{
    const url=new URL(editionURL(m.id),location.origin).href;
    try{await navigator.clipboard.writeText(url);copy.textContent='Link copied';}
    catch{copy.replaceWith(link(url,url));}
  };
  const buttons=make('div',null,'actions');buttons.append(download,copy);
  main.append(buttons,make('p','To install in LanguageOS, open the desktop Library and search for this title. The ZIP contains the edition files for offline use.','hint'));
  const list=make('dl');
  for(const [label,value] of [['Edition',m.edition],['Editor',m.editor],['Publisher',m.publisher],['Date',m.date],
    ['Reference',m.citation],['License',m.license],['Source license',m.source_license],['Rights holder',m.rights_holder],
    ['Credit',m.credit],['Package version',m.version],['Edition ID',m.id]]){
    if(value)list.append(make('dt',label),make('dd',value));
  }
  side.append(make('h3','About this edition'),list);
  if(m.source){
    const source=make('p');
    if(/^https:\/\//i.test(m.source))source.append(link('View original source ↗',m.source));
    else source.textContent=m.source;
    side.append(source);
  }
}

async function library(){
  await loadLanguages();
  const [response,included]=await Promise.all([
    fetch('/api/catalog'),fetch('/components.json').then(r=>r.ok?r.json():{}).catch(()=>({}))
  ]);
  if(!response.ok)throw Error('Unavailable');
  const {catalog:{resources:all}}=await response.json();
  for(const item of all)item.tools=included[item.sha256]||[];
  const originals=all.filter(({meta:m})=>m.kind!=='translation');
  const study=languagePicker($('#study'),paint),language=languagePicker($('#output'),paint),find=$('#search'),list=$('#shelf');
  const params=new URLSearchParams(full?location.search:'');
  const controls={study,output:language,q:find};
  const tabs=[...document.querySelectorAll('#kinds button')];
  const books=originals.filter(r=>r.meta.kind==='book');
  const translations=all.filter(r=>r.meta.kind==='translation');
  const children=new Map(books.map(b=>[b.meta.id,translations.filter(t=>belongs(b.meta,t.meta))]));
  const category=(r,kind)=>r.meta.kind===kind||(kind==='script'&&r.tools.some(t=>t.role==='script'));
  for(const tab of tabs){
    const count=originals.filter(r=>category(r,tab.dataset.kind)).length;
    tab.hidden=!count;
    if(full)tab.append(make('small',' '+count));
  }
  let kind=tabs.find(t=>!t.hidden&&t.dataset.kind===params.get('kind'))?.dataset.kind||'book';
  study.choices(all.map(r=>subject(r.meta)));
  study.value=params.get('study');
  language.value=params.get('output');
  find.value=params.get('q')||'';
  function outputs(){
    language.choices(all.filter(r=>!study.value||subject(r.meta)===study.value).map(r=>output(r.meta)));
    $('#output').parentElement.firstChild.textContent=kind==='dictionary'?'Definitions in ':kind==='grammar'||kind==='script'?'Explained in ':'Read in ';
  }
  outputs();
  function url(){
    const query=new URLSearchParams();
    if(kind!=='book')query.set('kind',kind);
    for(const [name,input] of Object.entries(controls))if(input.value)query.set(name,input.value);
    return '/library'+(query.size?'?'+query:'');
  }
  if(full){
    if(params.has('edition')){
      detail(all.find(r=>r.meta.id===params.get('edition')),all,url());
      return;
    }
    $('#inventory').textContent=all.length+' editions, including '+translations.length+' translations listed with their originals. Choose a title for a preview, its source and the complete package.';
  }
  function paint(){
    outputs();
    const query=normalize(find.value.trim()).split(/\s+/);
    const fields=m=>[m.title,m.author,m.translator,keywords(m),m.edition,m.citation,m.id,...(m.aliases||[])].join(' ');
    const matches=text=>query.every(term=>normalize(text).includes(term));
    const inLanguage=m=>!language.value||output(m)===language.value;
    const selected=[];
    for(const item of originals){
      const {meta:m,tools}=item;
      if(!category(item,kind)||study.value&&subject(m)!==study.value)continue;
      const title=fields(m)+' '+tools.map(t=>t.role+' '+t.title).join(' ');
      const linked=(children.get(m.id)||[]).filter(t=>inLanguage(t.meta)&&matches(title+' '+fields(t.meta)));
      if(linked.length||inLanguage(m)&&matches(title))selected.push([m,linked,tools]);
    }
    for(const tab of tabs)tab.setAttribute('aria-pressed',tab.dataset.kind===kind);
    const current=url();
    if(full)history.replaceState(null,'',current);
    else{
      $('#browse').href=current;
      $('#more').href=current;
      $('#more').hidden=selected.length<=5;
      $('#more').textContent='See all '+selected.length+' results →';
    }
    const destination=id=>current+(current.includes('?')?'&':'?')+'edition='+encodeURIComponent(id);
    list.replaceChildren();
    for(const [m,linked,tools] of full?selected:selected.slice(0,5)){
      const row=make('article',null,'resource');
      const title=make('div');
      title.append(link(m.title,destination(m.id)),make('small',m.author));
      if(tools.length)title.append(make('small',tools.some(t=>t.role==='script')?'Course with script window':'Structured course','tools-included'));
      row.append(title,make('span',direction(m)),make('small',m.license));
      for(const {meta:t} of linked){
        row.append(link([name(output(t)),t.title,t.translator].filter(Boolean).join(' · '),destination(t.id),'trans'));
      }
      list.append(row);
    }
    if(!selected.length)list.append(make('p','No matches in this category. Try another tab or clear the filters.'));
    $('#count').textContent=selected.length+(selected.length===1?' result':' results');
    $('#reset').hidden=!find.value&&!study.value&&!language.value;
  }
  $('#reset').onclick=()=>{for(const el of Object.values(controls))el.value='';paint();find.focus();};
  find.oninput=paint;
  for(const tab of tabs)tab.onclick=()=>{kind=tab.dataset.kind;paint();};
  paint();
}
library().catch(error=>{
  console.error(error);
  $('#shelf').textContent='Library unavailable. Please reload to try again.';
});
