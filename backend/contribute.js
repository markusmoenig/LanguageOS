// SPDX-License-Identifier: MPL-2.0
import {loadLanguages,languagePicker,direction} from '../docs/languages.js';
import {createAuthClient} from '@neon/auth';
const auth=createAuthClient(location.origin+'/api/auth');
const $=s=>document.querySelector(s);
const form=$('#authForm'),upload=$('#upload');
function add(parent,tag,text,cls){
  const el=document.createElement(tag);el.textContent=text??'';
  if(cls)el.className=cls;
  parent.append(el);return el;
}
function status(text){$('#status').textContent=text;}
function run(fn){
  return async e=>{
    e?.preventDefault();
    const button=e?.submitter||e?.currentTarget;
    if(button)button.disabled=true;
    status('');
    try{await fn();}
    catch(err){status(err.message||'Could not complete the request.');}
    finally{if(button)button.disabled=false;}
  };
}
async function api(route,body){
  const r=await fetch('/api/'+route,body?{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}:{cache:'no-store'});
  const value=await r.json();
  if(!r.ok)throw Object.assign(new Error(value.error||'Please try again.'),{status:r.status});
  return value;
}
const params=new URLSearchParams(location.search);
let mode='login',me,prepared,study,explanation;
const pair=$('#pair');
pair.onsubmit=run(async()=>{
  await api('connect',{code:pair.elements.deskCode.value.trim().toUpperCase()});
  pair.reset();pair.hidden=true;
  history.replaceState(null,'','/contribute');
  status('Desk connected. Return to LanguageOS.');
});
$('#disconnect').onclick=run(async()=>{await api('disconnect',{});status('All Desks disconnected.');});

function enter(next){
  mode=next;
  const login=mode==='login',signup=mode==='signup',code=['verify','newPassword'].includes(mode);
  $('#who').hidden=!signup;form.elements.name.required=signup;
  $('#mode').textContent=$('#proceed').textContent=({login:'Sign in',signup:'Create account',verify:'Verify email',forgot:'Send reset code',newPassword:'Set new password'})[mode];
  $('#code').hidden=!code;form.elements.otp.required=code;
  $('#password').hidden=!login&&!signup&&mode!=='newPassword';
  form.elements.password.required=!$('#password').hidden;
  form.elements.password.autocomplete=login?'current-password':'new-password';
  form.elements.password.value='';form.elements.otp.value='';
  form.elements.email.readOnly=code;
  $('#forgotPassword').hidden=!login;
  $('#switch').textContent=login?'Create account':'Back to sign in';
  status(code?'Check your email for a code.':'');
}
$('#switch').onclick=()=>enter(mode==='login'?'signup':'login');
$('#forgotPassword').onclick=()=>enter('forgot');
form.onsubmit=run(async()=>{
  const {email,password,otp,name}=Object.fromEntries(new FormData(form));
  const result=await ({
    signup:()=>auth.signUp.email({email,password,name}),
    login:()=>auth.signIn.email({email,password}),
    verify:()=>auth.emailOtp.verifyEmail({email,otp}),
    forgot:()=>auth.emailOtp.sendVerificationOtp({email,type:'forget-password'}),
    newPassword:()=>auth.emailOtp.resetPassword({email,otp,password})
  })[mode]();
  if(result.error){
    if(result.error.code==='EMAIL_NOT_VERIFIED')return enter('verify');
    throw Error(result.error.message||'Account request failed. Please try again.');
  }
  if(mode==='signup')return enter('verify');
  if(mode==='forgot')return enter('newPassword');
  if(mode==='newPassword'){enter('login');status('Password updated. Sign in again.');return;}
  form.reset();
  await refresh();
});
$('#logout').onclick=run(async()=>{
  const result=await auth.signOut();
  if(result.error) throw Error('Sign out failed. Try again.');
  location.replace('/contribute');
});
function showFiles(parent,files){
  for(const [name,text] of Object.entries(files)){
    const details=add(parent,'details');
    add(details,'summary',name+' · '+new Blob([text]).size.toLocaleString()+' bytes');
    const display=name.endsWith('.json')?JSON.stringify(JSON.parse(text),null,2):text;
    add(details,'pre',display);
    if(name==='manifest.json')details.open=true;
  }
}
function list(el,rows,admin){
  el.replaceChildren();
  if(!rows.length)add(el,'p',admin?'The queue is empty.':'No submissions yet.');
  for(const row of rows){
    const item=add(el,'div',null,'panel'),meta=row.manifest;
    add(item,'small',direction(meta)+' · '+meta.kind+' · v'+row.version+' · '+new Date(row.declared_at).toLocaleDateString());
    add(item,'h3',meta.title+' · '+row.state);
    add(item,'p',meta.author+' · '+meta.license);
    if(row.decision)add(item,'p','Editor · '+row.decision);
    if(row.published_revision)add(item,'p','Catalog revision '+row.published_revision);
    if(admin)add(item,'p','Rights evidence · '+row.evidence);
    add(item,'small',row.id);
    const route='submissions/'+row.id;
    if(row.state==='withdrawn')continue;
    const box=add(item,'div',null,'actions');
    const open=add(box,'button','Inspect files','outline');
    open.onclick=run(async()=>{
      const files=await api(route);
      open.hidden=true;
      add(item,'p','SHA-256 · '+row.digest);
      showFiles(item,files);
      if(admin&&row.state==='pending'&&row.contributor!==me.id){
        const label=add(item,'label','Decision note shared with the contributor');
        const note=add(label,'textarea');
        note.maxLength=1500;
        const choices=add(item,'div',null,'actions');
        for(const [action,title] of [['changes','Request changes'],['rejected','Reject'],['approved','Approve for release']]){
          add(choices,'button',title,'outline').onclick=run(async()=>{
            if(!confirm(title+' “'+meta.title+'”?'))return;
            await api(route,{state:action,reason:note.value,sha:row.digest});
            await refresh();
          });
        }
      }
    });
    if(!admin&&row.state==='pending'){
      add(box,'button','Withdraw').onclick=run(async()=>{
        if(!confirm('Withdraw this submission and remove its uploaded files?'))return;
        await api(route,{state:'withdrawn',sha:row.digest});await refresh();
      });
    }
  }
}
async function refresh(){
  try{me=await api('me');}
  catch(error){
    if(error.status!==401)throw error;
    form.hidden=false;$('#workspace').hidden=$('#logout').hidden=true;
    enter((params.get('desk')||params.get('account'))==='signup'?'signup':'login');return;
  }
  pair.hidden=!params.has('desk');
  form.hidden=true;$('#workspace').hidden=$('#logout').hidden=false;
  const who=$('#identity');who.replaceChildren();
  add(who,'p',me.name+' · '+me.email);add(who,'small','Contributor ID · '+me.id);
  list($('#history'),await api('submissions'),false);
  $('#admin').hidden=!me.editor;
  if(me.editor){
    list($('#queue'),await api('queue'),true);
    $('#messages').replaceChildren();
    for(const f of await api('feedback'))add($('#messages'),'p',new Date(f.created_at).toLocaleDateString()+' · '+f.message);
  }
}
$('#reload').onclick=run(refresh);
$('#type').onchange=()=>{
  const packaged=$('#type').value==='package';
  $('#folder').hidden=$('#folder').disabled=!packaged;
  $('#text').hidden=$('#text').disabled=packaged;
};
upload.oninput=()=>{prepared=null;$('#confirm').hidden=true;};
upload.onsubmit=run(async()=>{
  const {rights,human,evidence,...info}=Object.fromEntries(new FormData(upload));
  const files={};
  const pack=$('#type').value==='package';
  const selected=[...(pack?$('#files'):$('#txt')).files].filter(f=>f.name!=='.DS_Store');
  if(!selected.length||selected.length>8||selected.reduce((n,f)=>n+f.size,0)>8388608)throw Error('Choose an export with up to eight files, 8 MiB total.');
  for(const f of selected){
    if(pack&&f.webkitRelativePath.split('/').length!==2)throw Error('Select the .losbook folder directly.');
    const name=pack?f.name:'text.txt';
    if(!/^(manifest\.json|README\.md|text\.txt|sections\.tsv|entries\.tsv|forms\.tsv|passages\.json|alignment\.tsv|publication\.json|styles\.json|topics\.json)$/.test(name)||Object.hasOwn(files,name))throw Error('Unexpected file. Choose only the exported edition.');
    files[name]=new TextDecoder('utf-8',{fatal:true}).decode(await f.arrayBuffer());
  }
  if(!pack){
    const id='community.'+crypto.randomUUID();
    if(!study?.value)throw Error('Choose a study language.');
    files['manifest.json']=JSON.stringify({...info,study_language:study.value,explanation_language:explanation.value||null,id,work:id,format:'plain',scheme:'paragraph',schema:2,version:'1.0.0',dependencies:[],distribution:'community',kind:'book'},null,2);
  }
  if(!files['manifest.json'])throw Error('A .losbook folder needs manifest.json.');
  const box=$('#confirm div');box.replaceChildren();
  showFiles(box,files);
  add(box,'p','Private evidence · '+evidence);
  prepared={files,evidence,rights:!!rights,human:!!human};
  $('#confirm').hidden=false;$('#confirm').scrollIntoView();
});
$('#confirm button').onclick=run(async()=>{
  if(!prepared)return;
  await api('submissions',prepared);
  upload.reset();study.value=explanation.value="";$('#type').onchange();upload.oninput();
  await refresh();status('Submitted for editorial review.');$('#history').scrollIntoView();
});
run(async()=>{
  await loadLanguages();
  study=languagePicker($('#textLanguage'),()=>{},true);
  explanation=languagePicker($('#explanationLanguage'),()=>{});
  await refresh();
  if(location.hash==='#history'||location.hash==='#upload')$(location.hash).scrollIntoView();
})();
