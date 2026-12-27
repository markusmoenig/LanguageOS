// SPDX-License-Identifier: MPL-2.0
const $ = s=>document.querySelector(s);
function node(tag,text,cls){
  const el=document.createElement(tag);
  if(text) el.textContent=text;
  if(cls) el.className=cls;
  return el;
}
function choose(parent,target) {
  for(const button of parent.querySelectorAll('button')) button.setAttribute('aria-pressed',button===target);
}
const shots=[
  ['white-watchword','White’s Greek lesson alongside the alphabet, dictionary, grammar and Notebook'],
  ['notebook-clippings','Latin for Beginners beside a grammar table on a sticky note and a linked diagram'],
  ['parallel','Caesar’s Latin and the English translation aligned on the Desk']
];
$('#scenes').onclick=e=>{
  if(e.target.tagName!=='BUTTON')return;
  choose(e.currentTarget,e.target);
  const [file,description]=shots[[...e.currentTarget.children].indexOf(e.target)];
  $('#shot').src='/'+file+'.png';
  $('#shot').alt=description;
};
$('#enlarge').onclick=()=>{
  $('#viewer img').src=$('#shot').src;
  $('#viewer img').alt=$('#shot').alt;
  $('#viewer').showModal();
};
$('#viewer').onclick=()=>$('#viewer').close();

const key='LanguageOS.samples';
let notes=[];
try{notes=JSON.parse(localStorage.getItem(key)||'[]');if(!Array.isArray(notes))notes=[];}catch{}
function notebook(){
  $('#notes').hidden=!notes.length;
  const box=$('#notes div');
  box.replaceChildren();
  notes.forEach(({name,text,translation},i)=>{
    const remove=node('button','Remove');
    remove.onclick=()=>{notes.splice(i,1);persist();};
    box.append(node('h3',name),node('p',text),node('p',translation),remove);
  });
}
function persist(){
  try{localStorage.setItem(key,JSON.stringify(notes));}
  catch{$('#saved').textContent='Browser storage unavailable. Saved for this tab only.';}
  notebook();
}
notebook();
function sampler(works){
  const menu=$('#works'),language=$('#translation');
  let active;
  function display(work){
    choose(menu,menu.children[works.indexOf(work)]);
    language.replaceChildren(...Object.keys(work.translations).map(l=>new Option(l,l)));
    $('#original').textContent=work.title;
    $('#citation').textContent=work.citation;
    function render(){
      const sample=work.translations[language.value];
      const lines=$('#verses');
      $('#attribution').textContent=sample.credit;
      lines.replaceChildren();
      work.rows.forEach(([ref,text],i)=>{
        const row=node('button');
        row.append(node('b',ref.split('.').at(-1)),node('span',text),node('span',sample.rows[i]));
        row.onclick=()=>{
          choose(lines,row);
          active={name:work.title+' · '+ref+' · '+language.value,text,translation:sample.rows[i]};
          $('#saved').textContent='';
        };
        lines.append(row);
      });
      lines.firstChild.click();
    }
    language.onchange=render;
    render();
  }
  for(const w of works){
    const b=node('button',w.label);
    b.onclick=()=>display(w);
    menu.append(b);
  }
  $('#save').onclick=()=>{
    if(notes.some(n=>n.name===active.name)){$('#saved').textContent='Already saved.';return;}
    notes.unshift(active);$('#saved').textContent='Saved below.';persist();
  };
  $('#sampleStatus').hidden=true;
  $('#sampler').hidden=false;
  display(works[0]);
}
fetch('/samples.json').then(r=>r.json()).then(sampler).catch(()=>$('#sampleStatus').textContent='The sample could not load. Reload to try again.');

async function shelf(){
  const {catalog}=await (await fetch('/api/catalog')).json();
  const all=catalog.resources.map(r=>r.meta);
  const list=$('#shelf'),study=$('#study'),inLang=$('#output'),find=$('#search');
  const subject=m=>m.language.split(' → ')[0];
  const output=m=>m.kind==='translation'?m.language:m.language.split(' → ')[1];
  const originals=all.filter(m=>m.kind!=='translation');
  for(const [select,values] of [[study,originals.map(subject)],[inLang,all.map(output)]]){
    for(const value of [...new Set(values.filter(Boolean))].sort())select.add(new Option(value,value));
  }
  let kind='book',max=5;
  const match=m=>[m.title,m.author,m.translator,m.language,...(m.aliases||[])].join(' ').toLowerCase().includes(find.value.toLowerCase().trim());
  function paint(){
    const shown=[];
    for(const original of originals){
      if(original.kind!==kind||study.value&&study.value!==subject(original))continue;
      const primary=match(original);
      const children=all.filter(m=>m.kind==='translation'&&m.work===original.work&&(!m.translated_from||m.translated_from===original.id)&&
        (!inLang.value||output(m)===inLang.value)&&(primary||match(m)));
      if(!children.length&&(!primary||inLang.value&&output(original)!==inLang.value))continue;
      const row=node('div',null,'resource');
      const title=node('div',original.title);
      title.append(node('small',original.author));
      row.append(title,node('span',original.language),node('small',original.license));
      for(const tr of children)row.append(node('small',tr.language+' · '+tr.title+' · '+tr.translator,'trans'));
      shown.push(row);
    }
    list.replaceChildren(...shown.slice(0,max));
    if(!shown.length)list.append(node('p','No matching editions. Try clearing one of the filters.'));
    $('#count').textContent=shown.length+' results';
    $('#more').hidden=max>=shown.length;
  }
  $('#more').onclick=()=>{max+=10;paint();};
  for(const input of [study,inLang,find])input.oninput=()=>{max=5;paint();};
  $('#kinds').onclick=e=>{
    if(!e.target.dataset.kind)return;
    choose(e.currentTarget,e.target);kind=e.target.dataset.kind;max=5;paint();
  };
  paint();
}
shelf().catch(()=>$('#shelf').textContent='Library unavailable. Please try again shortly.');
$('#feedbackForm').onsubmit=async e=>{
  e.preventDefault();
  const f=e.currentTarget,status=f.querySelector('span'),send=f.querySelector('button');
  send.disabled=true;status.textContent='Sending…';
  try{
    const response=await fetch('/api/feedback',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(Object.fromEntries(new FormData(f)))});
    const result=await response.json();
    if(!response.ok)throw Error(result.error);
    status.textContent='Thank you. Your feedback reached the editors.';f.reset();
  }catch(error){status.textContent=error.message||'Please try again.';}
  finally{send.disabled=false;}
};
