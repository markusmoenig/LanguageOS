// SPDX-License-Identifier: MPL-2.0
// Run inside backend/. Never give the public application the database owner login.
import {neon} from '@neondatabase/serverless';
import {execFileSync} from 'node:child_process';
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync,unlinkSync} from 'node:fs';
import {ownerURL} from './owner.mjs';
import {verify} from './library.mjs';
import {reviewedFiles,matchesReview} from './review.mjs';
import {resolve} from 'node:path';

process.umask(0o077);
const [command,id]=process.argv.slice(2);
let step='checking arguments';
async function main(){
  if(!['feedback','queue'].includes(command)&&(!['grant','prepare','check','published'].includes(command)||
    !/^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/i.test(id)))throw Error();
  step='opening the database';
  const sql=neon(ownerURL().href);
  if(command==='grant'){
    step='checking verified contributor ID';
    const changed=await sql`INSERT INTO community.editors(user_id)
      SELECT id::text FROM neon_auth."user" WHERE id::text=${id} AND "emailVerified" IS TRUE
      ON CONFLICT DO NOTHING RETURNING user_id`;
    if(!changed.length)throw Error();
    console.log('Editor granted to verified contributor',id);
    return;
  }
  if(command==='feedback'||command==='queue'){
    const results=command==='feedback'?await sql`SELECT id,created_at,message FROM community.feedback ORDER BY id DESC LIMIT 200`
      :await sql`SELECT id,edition,version,state,declared_at FROM community.submissions ORDER BY declared_at DESC LIMIT 200`;
    console.log(JSON.stringify(results,null,2));
    return;
  }
  step='checking review status';
  const [row]=await sql`SELECT edition,version,digest,bytes,state FROM community.submissions WHERE id=${id}`;
  if(!row||!(row.state==='approved'||command==='prepare'&&row.state==='pending'))throw Error();
  step='checking private files';
  mkdirSync('../.local',{recursive:true});
  const tmp=mkdtempSync('../.local/review-'),path=tmp+'/files.json';
  execFileSync('node_modules/.bin/wrangler',['r2','object','get','languageos-submissions/submissions/'+id,
    '--remote','--file',path],{stdio:'inherit',env:{...process.env,WRANGLER_LOG_PATH:'../.local/logs'}});
  const files=reviewedFiles(row,readFileSync(path));
  if(command==='prepare'){
    const folder=resolve(tmp,id+'.losbook');
    mkdirSync(folder);
    for(const [name,data] of Object.entries(files))writeFileSync(resolve(folder,name),data,{flag:'wx'});
    unlinkSync(path);
    step='validating with the desktop package reader';
    execFileSync('cargo',['run','--locked','--example','catalog','--','check',folder],{stdio:'inherit'});
    console.log('Validated',row.state,'edition at',folder);
    return;
  }
  unlinkSync(path);
  step='comparing signed release and approved files';
  const base=readFileSync('../data/library-origin.txt','utf8').trim();
  const remote=command==='published';
  async function load(name){
    if(!remote)return readFileSync('../data/catalog/'+name);
    const response=await fetch(base+'/'+name);
    if(!response.ok)throw Error();
    return Buffer.from(await response.arrayBuffer());
  }
  const document=(await load('catalog.json')).toString();
  const catalog=await verify(document,readFileSync('../data/catalog.pub'));
  const resource=catalog.resources.find(r=>r.meta.id===row.edition);
  if(!resource||!matchesReview(row,files,resource,await load('packages/'+resource.sha256+'.losbook.zip')))throw Error();
  if(remote){
    step='recording the public revision';
    const changed=await sql`UPDATE community.submissions SET state='published',published_revision=${catalog.revision}
      WHERE id=${id} AND state='approved' AND digest=${row.digest} AND EXISTS
      (SELECT FROM library.snapshots WHERE revision=${catalog.revision} AND document=${document}) RETURNING id`;
    if(!changed.length)throw Error();
  }
  console.log(remote?'Recorded public revision':'Verified local revision',catalog.revision);
}
main().catch(()=>{console.error('Stopped while '+step+'. See documentation/contributing.md.');process.exitCode=1;});
