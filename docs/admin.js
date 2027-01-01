// SPDX-License-Identifier: MPL-2.0
import {loadLanguages,direction} from './languages.js';

const $=selector=>document.querySelector(selector);
const detail=$('#detail'), search=$('#search'), status=$('#status');
const date=value=>new Date(value).toLocaleDateString(undefined,{day:'numeric',month:'short',year:'numeric'});
const version=m=>direction(m)+' · '+m.kind+' · v'+m.version;
const sections=['Inbox','Reviewed','Published','Contributors','Feedback'];
let me,queue,catalog,feedback,section='Inbox',selected;

function add(parent,tag,text,cls){
  const el=document.createElement(tag);
  if(cls)el.className=cls;
  el.textContent=text??'';
  parent.append(el);
  return el;
}
function fields(pairs){
  const list=add(detail,'dl');
  for(const [key,value] of pairs)if(value){
    add(list,'dt',key);
    add(list,'dd',value);
  }
}
function link(label,href){
  add(detail,'a',label,'outline').href=href;
}
async function api(path,body){
  const res=await fetch('/api/'+path,{cache:'no-store',...(body?{
    method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}:{})});
  if(res.status===401){
    $('#workspace').hidden=true;
    status.textContent='Sign in with an editor account. ';
    add(status,'a','Sign in').href='/contribute?account=login&returnTo=admin'+location.hash;
    throw Error('Sign in required.');
  }
  const data=await res.json();
  if(!res.ok)throw Error(data.error||'Request failed.');
  return data;
}
function run(action){
  return async event=>{
    const button=event?.currentTarget;
    if(button)button.disabled=true;
    status.replaceChildren();
    try{await action();}
    catch(e){
      if(!status.childNodes.length)status.textContent=e.message;
      status.scrollIntoView({block:'nearest'});
    }finally{if(button)button.disabled=false;}
  };
}
function action(parent,label,fn,cls='outline'){
  add(parent,'button',label,cls).onclick=run(fn);
}
function open(tab,id){
  section=tab;
  selected=id;
  search.value='';
  draw();
}
function metadata(m){
  add(detail,'div',version(m),'eyebrow');
  add(detail,'h2',m.title);
  add(detail,'p',m.author);
  fields([['Edition',m.id],['Source',m.source],['License',m.license],['Rights holder',m.rights_holder],['Credit',m.credit]]);
}
function live(item){
  metadata(item.meta);
  link('View in Library','/library?edition='+encodeURIComponent(item.meta.id));
  const history=queue.filter(r=>r.edition===item.meta.id&&r.published_revision);
  if(history.length)add(detail,'h3','Release history');
  for(const r of history)action(detail,'v'+r.version+' · Revision '+r.published_revision,()=>open('Reviewed',r.id));
}
function label(row){
  if(row.state==='approved')return row.dispatch_revision?'Delivery pending':'Approved';
  if(row.state==='changes')return 'Changes requested';
  if(row.state==='pending')return row.ready?'Ready for review':row.report?'Needs attention':'New submission';
  return row.state;
}
function submission(row){
  const route='submissions/'+row.id,sha=row.candidate_sha;
  const self=row.contributor===me.id;
  const current=String(row.base_revision)===String(row.current_revision);
  const retry=!!row.dispatch_revision;
  metadata(row.manifest);
  fields([['Submission',row.id],['Contributor',row.contributor],['Submitted',date(row.declared_at)],
    ['Rights evidence',row.evidence],['Status',label(row)],['Decision',row.decision],
    ['Revision',row.published_revision],['Original SHA-256',row.digest],['Corrected SHA-256',sha!==row.digest?sha:null]]);
  if(row.report){
    add(detail,'h3','Private review');
    add(detail,'p',row.report);
    if(row.changes){
      add(detail,'h3','Proposed corrections');
      add(detail,'p',row.changes);
    }
  }
  if(row.state==='withdrawn')return;
  const files=add(detail,'div'),buttons=add(files,'div',null,'actions');
  function inspect(original){
    const caption=original?'Original files':sha===row.digest?'Submitted files':'Corrected files';
    action(buttons,'Inspect '+caption.toLowerCase(),async()=>{
      const data=await api(route+(original?'':'/candidate?sha='+sha));
      add(files,'h3',caption);
      for(const [name,text] of Object.entries(data)){
        const block=add(files,'details');
        add(block,'summary',name);
        add(block,'pre',text);
      }
      if(!original&&!self&&row.state==='pending')decisions.hidden=false;
    });
  }
  inspect(false);
  if(sha!==row.digest)inspect(true);
  const decisions=add(detail,'div');
  decisions.hidden=true;
  if(self)return;
  if(row.state==='pending'){
    if(!row.ready)add(detail,'p','Ask Codex to check this upload and prepare a signed edition before approval.');
    const note=add(add(decisions,'label','Decision note shared with the contributor'),'textarea');
    note.maxLength=1500;
    const choices=add(decisions,'div',null,'actions');
    for(const [state,title] of [['approved','Approve for release'],['changes','Request changes'],['rejected','Reject']]){
      if(state==='approved'&&!row.ready)continue;
      action(choices,title,async()=>{
        if(note.value.trim().length<3)throw Error('Enter a decision note for the contributor.');
        if(!confirm(title+' “'+row.manifest.title+'” v'+row.version+'?'))return;
        await api(route,{state,reason:note.value,sha});
        section='Reviewed';selected=row.id;search.value='';
        await refresh();
        status.textContent='Decision saved. '+(state==='approved'?'The edition is still private.':'');
      },state==='approved'?'btn':'outline');
    }
  }
  if(row.state==='approved'&&me.publisher){
    if(!retry&&(!row.ready||!current)){
      add(detail,'p','Ask Codex to prepare this approved edition against the latest Library revision.');
      return;
    }
    add(detail,'h3',retry?'Complete delivery':'Publish to the Library');
    add(detail,'p','This makes the approved files publicly downloadable. The signed revision is permanent.');
    action(add(detail,'div',null,'actions'),retry?'Retry delivery':'Publish now',async()=>{
      const result=await api('publish/'+row.id,{sha});
      await refresh();
      status.textContent='Published '+result.edition+' in revision '+result.revision+'.';
    },'btn');
  }
}
function entry(r){
  return {id:r.id,title:r.manifest.title,description:version(r.manifest),info:label(r)+' · '+date(r.declared_at),
    terms:[r.edition,r.contributor,r.manifest.author],show:()=>submission(r)};
}
function contributors(){
  const people=new Map();
  for(const r of queue){
    if(!people.has(r.contributor))people.set(r.contributor,[]);
    people.get(r.contributor).push(r);
  }
  return Array.from(people,([id,rows])=>({
    id,title:'Contributor '+id.slice(0,8),description:rows.length+' submitted · '+rows.filter(r=>r.state==='published').length+' published',
    terms:rows.map(r=>r.manifest.title),
    show(){
      add(detail,'div','Contributor history','eyebrow');
      add(detail,'h2',id);
      for(const r of rows)action(add(detail,'div',null,'actions'),r.manifest.title+' · '+label(r),
        ()=>open(r.state==='pending'?'Inbox':'Reviewed',r.id));
    }
  }));
}
function draw(){
  const groups={
    Inbox:queue.filter(r=>r.state==='pending').map(entry),
    Reviewed:queue.filter(r=>r.report||r.state!=='pending').map(entry),
    Published:catalog.resources.map(item=>({id:item.meta.id,title:item.meta.title,description:version(item.meta),
      info:item.meta.author,terms:[item.meta.license],show:()=>live(item)})),
    Contributors:contributors(),
    Feedback:feedback.map(r=>({id:r.id,title:r.message.slice(0,65),description:date(r.created_at),terms:[r.message],
      show(){add(detail,'div','Reader feedback · '+date(r.created_at),'eyebrow');add(detail,'p',r.message);}}))
  };
  $('#sections').replaceChildren();
  for(const tab of sections){
    const button=add($('#sections'),'button',tab);
    add(button,'span',groups[tab].length);
    button.setAttribute('aria-pressed',section===tab);
    button.onclick=()=>open(tab);
  }
  $('#context').textContent=({
    Inbox:'Pending submissions · Inspect the files to make a decision.',
    Reviewed:'Private reports, decisions and release history',
    Published:'Public Library · Revision '+catalog.revision,
    Contributors:'Submission history by contributor ID',
    Feedback:'Most recent reader messages · Up to 200'
  })[section];
  const term=search.value.trim().toLowerCase();
  const rows=groups[section].filter(r=>[r.id,r.title,r.description,r.info,...r.terms||[]].join(' ').toLowerCase().includes(term));
  const entries=$('#entries');
  entries.replaceChildren();
  detail.replaceChildren();
  if(!rows.length){
    add(entries,'p',term?'No matches.':'No entries yet.');
    add(detail,'h2',term?'Try a different search.':section==='Inbox'?'All caught up.':'Nothing to show yet.');
    if(!term&&section==='Inbox')add(detail,'p','New uploads will appear here. Use Reviewed to follow approvals and delivery.');
    return;
  }
  const active=rows.find(r=>r.id===selected)||rows[0];
  const buttons=rows.map(row=>{
    const button=add(entries,'button');
    add(button,'small',row.description);
    add(button,'strong',row.title);
    if(row.info)add(button,'small',row.info);
    button.setAttribute('aria-current',row===active);
    button.onclick=()=>{
      selected=row.id;
      for(const b of buttons)b.setAttribute('aria-current',b===button);
      detail.replaceChildren();
      row.show();
      if(matchMedia('(max-width:760px)').matches)detail.focus();
    };
    return button;
  });
  active.show();
  entries.scrollTop=0;
  if(selected===active.id)buttons[rows.indexOf(active)].scrollIntoView({block:'nearest'});
}
function notification(){
  const match=/^#(upload|feedback)\/([a-f0-9-]+)$/.exec(location.hash);
  if(!match||!queue||!feedback)return false;
  const [,kind,id]=match;
  const message=kind==='feedback';
  const item=(message?feedback:queue).find(row=>row.id===id);
  history.replaceState(null,'','/admin');
  open(message?'Feedback':item&&item.state!=='pending'?'Reviewed':'Inbox',id);
  if(!item){
    detail.replaceChildren();
    add(detail,'p','This item is no longer in the list.');
  }else if(matchMedia('(max-width:760px)').matches)detail.focus();
  return true;
}
async function refresh(){
  $('#refresh').hidden=false;
  $('#workspace').hidden=true;
  me=await api('me');
  if(!me.editor){status.textContent='This account does not have editor access.';return;}
  const submissions=[];
  for(;;){
    const page=await api('queue?offset='+submissions.length);
    submissions.push(...page);
    if(page.length<100)break;
  }
  queue=submissions;
  [feedback,{catalog}]=await Promise.all([api('feedback'),api('catalog'),loadLanguages()]);
  $('#workspace').hidden=false;
  if(!notification())draw();
}
window.addEventListener('hashchange',run(refresh));
$('#refresh').onclick=run(refresh);
search.oninput=()=>{selected=undefined;draw();};
run(refresh)();
