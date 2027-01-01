// SPDX-License-Identifier: MPL-2.0
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {PGlite} from '@electric-sql/pglite';
import portal,{api} from './portal.mjs';
import {recordReview} from './editorial.mjs';
import {validate} from './intake.mjs';

const read = name => readFileSync(new URL(name,import.meta.url),'utf8');
const m={schema:2,id:'test.author',work:'test.work',scheme:'plain',title:'Sample',study_language:'la',version:'1.0.0',
  dependencies:[],kind:'book',format:'plain',author:'Example',source:'Example',rights_holder:'Example',credit:'Example',license:'CC0',distribution:'community'};
const form = (meta=m)=>({files:{'manifest.json':JSON.stringify(meta),'text.txt':'Gallia est omnis divisa.'},evidence:'Test data',human:true,rights:true});

test('intake rejects private, oversized, executable, malformed or incomplete packages',()=>{
  for(const patch of [{study_language:'Latin'},{language:'la'},{translation_language:'ja'},{distribution:'private'},{version:'0.1'},{source:''},{kind:'dictionary'},{id:'../x'},{kind:'translation'}]){
    assert.throws(()=>validate(form({...m,...patch}).files));
  }
  for(const bad of [{'../a':'x'},{'demo.html':'x'},{'text.txt':'\0'},{'text.txt':'a'.repeat(8388609)}]){
    assert.throws(()=>validate({...form().files,...bad}));
  }
});

test('private review, ownership, editor decisions, quotas, feedback and edition history',async t=>{
  const db=new PGlite();
  t.after(()=>db.close());
  await db.exec(read('schema.sql'));
  const snapshot=read('../data/catalog/catalog.json');
  const base=JSON.parse(snapshot).catalog.revision;
  const next=base+1;
  await db.query('INSERT INTO library.snapshots(revision,document) VALUES ($1,$2)',[base,snapshot]);
  await db.exec(read('portal.sql'));
  await db.exec("CREATE ROLE los_portal; INSERT INTO community.editors VALUES ('ed',now());");
  await db.exec(read('portal-grants.sql'));
  await db.exec(read('editorial.sql'));
  await db.exec("SET ROLE los_portal");
  await assert.rejects(db.exec("SELECT * FROM library.snapshots"));
  await assert.rejects(db.exec("INSERT INTO community.editors VALUES ('evil',now())"));
  const sql=async (strings,...args)=>(await db.query(strings.reduce((s,v,i)=>s+'$'+i+v),args)).rows;
  const objects=new Map();
  const messages=[],tasks=[];
  const ctx={waitUntil:task=>tasks.push(task)};
  const limit={limit:async()=>({success:true})};
  const env={ORIGIN:'https://example.test',WRITE_LIMIT:limit,FEEDBACK_LIMIT:limit,
    ADMIN_EMAIL:{async send(message){messages.push(message);}},UPLOADS:{
    async put(k,v){assert(!objects.has(k)); objects.set(k,v);return {};},
    async get(k){return objects.has(k)?{arrayBuffer:()=>objects.get(k)}:null;},
    async list({prefix}){return {objects:[...objects.keys()].filter(k=>k.startsWith(prefix)).map(key=>({key}))};},
    async delete(k){for(const key of [k].flat())objects.delete(key);}
  }};
  const call=async (id,path,body,origin=env.ORIGIN)=>{
    const req=new Request(env.ORIGIN+'/api/'+path,{method:body?'POST':'GET',headers:{origin,'Content-Type':'application/json'},body:JSON.stringify(body)});
    const res=await api(req,env,()=>sql,async()=>id?{id,name:id}:null,ctx);
    return res.json();
  };
  const desk=async(path,body,token='a'.repeat(64))=>{
    const req=new Request(env.ORIGIN+'/api/'+path,{method:body?'POST':'GET',headers:{origin:env.ORIGIN,
      'Content-Type':'application/json',authorization:'Bearer '+token},body:JSON.stringify(body)});
    return (await api(req,env,()=>sql,async()=>null,ctx)).json();
  };
  const {code}=await desk('desk/start',{});
  assert.match(code,/^[0-9A-F]{10}$/);
  assert.equal((await desk('desk/status')).name,null);
  await assert.rejects(desk('desk/submit',form()),{status:403});
  await assert.rejects(call(null,'connect',{code}),{status:401});
  await call('author','connect',{code});
  await assert.rejects(call('ed','connect',{code}),{status:409});
  assert.equal((await desk('desk/status')).name,'author');
  await assert.rejects(desk('queue'),{status:401});
  const submitted=await desk('desk/submit',form({...m,id:'desk.translation-test',study_language:'ja',explanation_language:'es'}));
  assert.equal(messages.length,1);
  assert(messages[0].text.includes(env.ORIGIN+'/admin#upload/'+submitted.id));
  const [mine]=await call('author','submissions');
  assert.equal(mine.id,submitted.id);
  assert.equal(mine.manifest.study_language,'ja');
  await call('author','submissions/'+mine.id,{state:'withdrawn',sha:mine.digest});
  await desk('desk/sign-out',{});
  await assert.rejects(desk('desk/status'),{status:401});
  const expired=await desk('desk/start',{});
  await db.exec("UPDATE community.desks SET expires_at=now()-interval '1 minute'");
  await assert.rejects(call('author','connect',expired),{status:409});
  const second=await desk('desk/start',{});
  await call('author','connect',second);
  await call('author','disconnect',{});
  await assert.rejects(desk('desk/submit',form()),{status:401});
  await assert.rejects(call(null,'me'),{status:401});
  await assert.rejects(call('bob','submissions',form(),'https://evil.example'),{status:403});
  await assert.rejects(call('bob','submissions',{...form(),human:false}),{status:400});
  await assert.rejects(call('bob','submissions',form({...m,id:'bible.nt.nestle1904',version:'4.0.0'})),{status:409});
  assert.equal(objects.size,0);
  const a=await call('alice','submissions',form());
  assert.equal(messages.length,2);
  assert(messages[1].html.includes(env.ORIGIN+'/admin#upload/'+a.id));
  const path='submissions/'+a.id;
  assert.equal((await call('ed','queue')).filter(row=>row.state==='pending').length,1);
  assert.equal((await call('bob','submissions')).length,0);
  await assert.rejects(call('bob',path),{status:404});
  await assert.rejects(call('bob','queue'),{status:404});
  await assert.rejects(call('bob','submissions',form()),{status:409});
  assert.equal(objects.size,1);
  assert.deepEqual(await call('ed',path),form().files);
  const decision={state:'approved',sha:a.digest,reason:'Reviewed'};
  await assert.rejects(call('alice',path,decision),{status:403});
  await assert.rejects(call('ed',path,{...decision,sha:'other'}),{status:409});
  await call('ed',path,{...decision,state:'changes'});
  await assert.rejects(call('ed',path,decision),{status:409});
  const b=await call('alice','submissions',form());
  const item='submissions/'+b.id;
  const publish='publish/'+b.id;
  const row=(await call('ed','queue')).find(r=>r.id===b.id);
  const files={...form().files,'text.txt':'Gallia est omnis divisa in partes tres.'};
  const checked=validate(files);
  const {sha}=checked;
  const review={ready:true,report:'Test findings',changes:'Test correction'};
  const archive='b'.repeat(64);
  const candidate={base,archive,document:JSON.stringify({catalog:{schema:1,revision:next,resources:[{meta:m,sha256:archive}]},signature:Array(64).fill(0)})};
  await assert.rejects(call('ed',item,decision),{status:409});
  await assert.rejects(recordReview(sql,row,'ed',review,checked,candidate),/permission denied/);
  await db.exec('RESET ROLE');
  await recordReview(sql,row,'ed',review,checked,candidate);
  await assert.rejects(recordReview(sql,row,'ed',review,checked,candidate),{status:409});
  await db.exec('SET ROLE los_portal');
  objects.set('reviews/'+b.id+'/'+sha,checked.bytes);
  assert.deepEqual(await call('ed',item),form().files);
  assert.deepEqual(await call('ed',item+'/candidate?sha='+sha),files);
  await assert.rejects(call('ed',item+'/candidate?sha='+b.digest),{status:409});
  await assert.rejects(call('alice',item+'/candidate?sha='+sha),{status:404});
  await assert.rejects(call('ed',item,decision),{status:409});
  await call('ed',item,{...decision,sha});
  await assert.rejects(call('ed',publish,{sha}),{status:404});
  await db.exec("RESET ROLE; INSERT INTO community.publishers VALUES ('ed'); SET ROLE los_portal");
  await assert.rejects(call('ed',publish,{sha:b.digest}),{status:409});
  let attempts=0;
  env.PUBLIC_LIBRARY={async promote(...args){
    assert.deepEqual(args,[next,m.id,archive]);
    return ++attempts===1?null:next;
  }};
  await assert.rejects(call('ed',publish,{sha}),{status:503});
  assert.equal((await call('alice','submissions')).find(r=>r.id===b.id).state,'approved');
  assert.equal((await call('ed',publish,{sha})).revision,next);
  assert.equal((await call('ed',publish,{sha})).revision,next);
  assert.equal(attempts,2);
  assert.equal((await call('alice','submissions')).find(r=>r.id===b.id).state,'published');
  const c=await call('ed','submissions',form({...m,id:'other'}));
  await assert.rejects(call('ed','submissions/'+c.id,{...decision,sha:c.digest}),{status:403});
  await call('ed','submissions/'+c.id,{state:'withdrawn',sha:c.digest});
  assert(!objects.has('submissions/'+c.id));
  await assert.rejects(call(null,'feedback',{message:'Bigger Greek letters',website:'spam'}),{status:400});
  assert.equal(messages.length,4);
  await call(null,'feedback',{message:'Bigger Greek letters',to:'invalid@example.test'});
  const feedback=await call('ed','feedback');
  assert.equal(feedback.length,1);
  assert.equal(messages.length,5);
  assert(messages[4].text.includes(env.ORIGIN+'/admin#feedback/'+feedback[0].id));
  assert(messages[4].html.includes(env.ORIGIN+'/admin#feedback/'+feedback[0].id));
  for(const mail of messages){
    assert.equal(mail.to,'markus@moenig.io');
    assert.equal(mail.from.email,'admin@notify.languageos.org');
    assert.doesNotMatch(JSON.stringify(mail),/Bigger Greek|Gallia|Test data|example\.test\/api|invalid@/);
  }
  await assert.rejects(call('bob','feedback'),{status:404});
  for(let i=0;i<4;i++)await call('alice','submissions',form({...m,id:'test.'+i}));
  await assert.rejects(call('alice','submissions',form({...m,id:'last'})),{status:429});
  await Promise.all(tasks);
  assert.equal(messages.length,9);
  assert.equal(tasks.length,9);
});

test('mail failures never reject saved feedback and only transient failures retry',async t=>{
  const log=t.mock.method(console,'error',()=>{});
  const origin='https://example.test';
  const tasks=[];
  let sends=0;
  const env={ORIGIN:origin,FEEDBACK_LIMIT:{limit:async()=>({success:true})},ADMIN_EMAIL:{
    async send(){
      sends++;
      if(sends===1)throw Object.assign(Error(),{code:'E_RATE_LIMIT_EXCEEDED'});
      if(sends===3)throw Object.assign(Error(),{code:'E_RECIPIENT_NOT_ALLOWED'});
    }
  }};
  for(let id=1;id<=2;id++){
    const req=new Request(origin+'/api/feedback',{method:'POST',headers:{origin,'content-type':'application/json'},
      body:JSON.stringify({message:'Test feedback'})});
    const result=await api(req,env,()=>async()=>[{id:String(id)}],null,{waitUntil:task=>tasks.push(task)});
    assert.deepEqual(await result.json(),{sent:true});
    await tasks.shift();
  }
  assert.equal(sends,3);
  assert.equal(log.mock.callCount(),1);
  assert.deepEqual(log.mock.calls[0].arguments,['Admin notification failed','feedback','2','E_RECIPIENT_NOT_ALLOWED']);
});

import {zipSync,strToU8} from 'fflate';
import {matchesReview,reviewedFiles} from './review.mjs';
import {digest} from './intake.mjs';
test('only the approved file set matches a release',()=>{
  const {files}=form(),{bytes,sha}=validate(files);
  const row={edition:m.id,version:m.version,bytes:bytes.length,digest:sha,state:'approved'};
  assert.deepEqual(reviewedFiles(row,bytes),files);
  assert.throws(()=>reviewedFiles(row,bytes.subarray(1)));
  function matches(data){
    const archive=zipSync(Object.fromEntries(Object.entries(data).map(([key,value])=>[key,strToU8(value)])));
    return matchesReview(row,files,{meta:m,bytes:archive.length,sha256:digest(archive)},archive);
  }
  assert.ok(matches(files));
  assert.ok(!matches({...files,'README.md':'additional'}));
  assert.ok(!matches({...files,'text.txt':'different'}));
  row.state='pending';
  assert.ok(!matches(files));
});

test('auth proxy scopes managed cookies and private routes require a matching verified session',async t=>{
  const env={ORIGIN:'https://desk.example',AUTH_URL:'https://service.example/auth',
    WRITE_LIMIT:{limit:async()=>({success:true})}};
  const token='__Secure-neon-auth.session_token=test-session';
  let identity={user:{id:'alice',emailVerified:true},session:{userId:'alice'}};
  t.mock.method(globalThis,'fetch',async (url,init)=>{
    assert.equal(init.headers.get('Origin'),env.ORIGIN);
    if(url===env.AUTH_URL+'/email-otp/verify-email'){
      return Response.json({status:true},{headers:{'Set-Cookie':token+'; Domain=service.example; Path=/auth; Secure'}});
    }
    assert.equal(url,env.AUTH_URL+'/get-session');
    assert.equal(init.headers.get('Cookie'),token);
    return Response.json(identity);
  });
  const response=await api(new Request(env.ORIGIN+'/api/auth/email-otp/verify-email',
    {method:'POST',headers:{origin:env.ORIGIN,'Content-Type':'application/json'},body:'{}'}),env);
  const [cookie]=response.headers.getSetCookie();
  assert.ok(cookie.startsWith(token+';'));
  assert.doesNotMatch(cookie,/domain=/i);
  assert.match(cookie,/HttpOnly/);
  const me=async()=>api(new Request(env.ORIGIN+'/api/me',{headers:{cookie:token+'; unrelated=cookie'}}),
    env,()=>async()=>[{editor:false}]);
  assert.equal((await (await me()).json()).id,'alice');
  identity.session.userId='someone-else';
  await assert.rejects(me(),{status:401});
  identity={user:{id:'alice',emailVerified:false},session:{userId:'alice'}};
  await assert.rejects(me(),{status:401});
  identity=null;
  await assert.rejects(me(),{status:401});
});

test('one secure website origin for pages, authentication and uploads',async()=>{
  const env={ORIGIN:'https://languageos.org',ASSETS:{fetch:()=>new Response('Desk')}};
  for(const alias of ['https://www.languageos.org','http://languageos.org','https://languageos.languageos-library.workers.dev']){
    const redirect=await portal.fetch(new Request(alias+'/contribute?edition=1'),env);
    assert.equal(redirect.status,308);
    assert.equal(redirect.headers.get('location'),env.ORIGIN+'/contribute?edition=1');
    const post=await portal.fetch(new Request(alias+'/api/submissions',{method:'POST'}),env);
    assert.equal(post.status,403);
    assert.equal(post.headers.get('location'),null);
  }
  const target=await portal.fetch(new Request('https://www.languageos.org//example.com/'),env);
  assert.equal(new URL(target.headers.get('location')).origin,env.ORIGIN);
  assert.equal(await (await portal.fetch(new Request(env.ORIGIN+'/'),env)).text(),'Desk');
  assert.equal((await portal.fetch(new Request(env.ORIGIN+'/api/me'),env)).status,401);
});

test('desktop feed stays fresh and portable assets redirect only to the fixed release project',async()=>{
  const env={ORIGIN:'https://languageos.org',ASSETS:{fetch:()=>new Response(read('../docs/updates/stable.json'))}};
  const call=path=>portal.fetch(new Request(env.ORIGIN+'/updates/'+path),env);
  const mac=await call('mac/LanguageOS-1.2.3.dmg');
  assert.equal(mac.headers.get('location'),'https://github.com/markusmoenig/LanguageOS/releases/download/v1.2.3/LanguageOS-1.2.3.dmg');
  assert.equal((await call('mac/appcast.xml')).headers.get('cache-control'),'no-store');
  assert.equal((await call('mac/LanguageOS-other.dmg')).status,404);
  const index=await call('stable.json');
  assert.equal(index.headers.get('Cache-Control'),'no-store');
  assert.equal((await index.json()).feed.schema,1);
  for(const id of ['macos-arm64','macos-x64','linux-x64','windows-x64']){
    const path='v1.0.0/LanguageOS-'+id+'.zip';
    const response=await call(path);
    assert.equal(response.status,302);
    assert.equal(response.headers.get('location'),'https://github.com/markusmoenig/LanguageOS/releases/download/'+path);
  }
  assert.equal((await call('v1.0.0/other.zip')).status,404);
  assert.equal((await call('v1.0.0/LanguageOS-linux-x64.zip/extra')).status,404);
});

test('public downloads only proxy immutable Library packages',async()=>{
  const path='/packages/'+'a'.repeat(64)+'.losbook.zip';
  const env={ORIGIN:'https://languageos.org',PUBLIC_LIBRARY:{fetch:(url,options)=>{
    assert.equal(url,'https://library'+path);
    return new Response(options.method==='HEAD'?null:'archive',{headers:{'Content-Type':'application/zip'}});
  }}};
  const get=(path,method='GET')=>portal.fetch(new Request(env.ORIGIN+path,{method}),env);
  const downloaded=await get(path+'?test');
  assert.equal(downloaded.headers.get('Content-Disposition'),'attachment');
  assert.equal(await downloaded.text(),'archive');
  assert.equal((await get(path,'HEAD')).status,200);
  assert.equal((await get(path,'POST')).status,405);
  assert.equal((await get('/packages/draft.losbook.zip')).status,404);
});
