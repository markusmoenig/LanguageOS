// SPDX-License-Identifier: MPL-2.0
import {readFileSync,writeFileSync,readdirSync,mkdtempSync,mkdirSync} from 'node:fs';
import {join} from 'node:path';
import {execFileSync} from 'node:child_process';
import {neon} from '@neondatabase/serverless';
import {ownerURL} from './owner.mjs';
import {verify} from './library.mjs';
import {digest,Problem,requireThat,validate} from './intake.mjs';
import {reviewedFiles} from './review.mjs';
import {buildCandidate,materialize,recordReview} from './editorial.mjs';
import {release} from './release.mjs';

process.umask(0o077);
const [command,id,expected,arg,extra]=process.argv.slice(2);
const origin='https://languageos-library.languageos-library.workers.dev/';
const publicKey=readFileSync('../data/catalog.pub');
const read=path=>readFileSync(path,'utf8');
const print=obj=>console.log(JSON.stringify(obj,null,2));
const uuid=s=>/^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/.test(s);
let step='checking operator configuration';

async function download(path){
  const response=await fetch(origin+path,{redirect:'error',signal:AbortSignal.timeout(60000)});
  requireThat(response.ok,'Public resource unavailable.');
  return Buffer.from(await response.arrayBuffer());
}
async function deliver(revision,edition,archive){
  const token=read('../.local/publish.token').trim();
  const res=await fetch(origin+'admin/publish',{method:'POST',redirect:'error',headers:{Authorization:'Bearer '+token,'X-Revision':String(revision),'X-Edition':edition,'X-Archive':archive},signal:AbortSignal.timeout(90000)});
  requireThat(res.ok&&(await res.json()).revision===revision,'Delivery interrupted. Check the current dispatch before retrying.');
  const live=await verify((await download('catalog.json')).toString(),publicKey);
  requireThat(live.revision===revision&&live.resources.some(r=>r.meta.id===edition&&r.sha256===archive)
    &&digest(await download('packages/'+archive+'.losbook.zip'))===archive,'Live verification failed. Check the dispatch.');
  return revision;
}
function r2(verb,key,path){
  execFileSync(process.execPath,['node_modules/wrangler/bin/wrangler.js','r2','object',verb,key,'--remote','--file',path],
    {env:{...process.env,WRANGLER_HIDE_BANNER:'true',WRANGLER_LOG_PATH:'../.local/logs'},stdio:'pipe'});
}
async function main(){
  const actor=read('../.local/editor-id').trim();
  requireThat(uuid(actor),'Set the local editor ID.');
  const sql=neon(ownerURL().href);
  const [editor]=await sql`SELECT user_id FROM community.editors WHERE user_id=${actor}`;
  requireThat(editor,'The configured reviewer is not an editor.');
  step='reading the review queue';
  if(command==='inbox')return print(await sql`SELECT id,edition,manifest->>'title' AS title,version,state,digest AS original_sha,
    candidate_sha,ready,base_revision,current_revision,dispatch_revision,declared_at FROM community.review_queue
    WHERE state IN ('pending','approved') ORDER BY declared_at`);
  requireThat(uuid(id),'Supply the submission UUID.');
  const [row]=await sql`SELECT q.*,coalesce(a.bytes,q.bytes) AS candidate_bytes FROM community.review_queue q
    LEFT JOIN community.assessments a ON q.id=a.submission WHERE q.id=${id}::uuid`;
  requireThat(row&&row.state!=='withdrawn','No active submission.');
  if(command!=='inspect')requireThat(expected===row.candidate_sha,'Candidate changed. Review again.');
  if(command==='decide'){
    requireThat(['approved','changes','rejected'].includes(arg)&&extra?.trim().length>=3,'Supply a decision and a contributor-visible note.');
    const [d]=await sql`SELECT community.decide(${id}::uuid,${actor},${expected},${arg},${extra}) AS ok`;
    requireThat(d.ok,'Decision unavailable. Refresh the queue.');
    return print({id,state:arg,sha:expected});
  }
  if(command==='publish'){
    step='delivering the approved release';
    return print(await release(sql,id,actor,expected,deliver));
  }
  requireThat(['inspect','report','restage'].includes(command),'Unknown command.');
  mkdirSync('../.local',{recursive:true});
  const dir=mkdtempSync('../.local/review-');
  step='checking the immutable upload';
  const originalPath=join(dir,'original.json');
  r2('get','languageos-submissions/submissions/'+id,originalPath);
  const original=reviewedFiles(row,readFileSync(originalPath));
  let files=original;
  if(row.digest!==row.candidate_sha){
    const path=join(dir,'reviewed.json');
    r2('get','languageos-submissions/reviews/'+id+'/'+row.candidate_sha,path);
    files=reviewedFiles({...row,digest:row.candidate_sha,bytes:row.candidate_bytes},readFileSync(path));
  }
  if(command==='inspect'){
    const folder=join(dir,'review.losbook');
    materialize(folder,files);
    print({id,folder,originalPath,original_sha:row.digest,candidate_sha:row.candidate_sha,
      state:row.state,manifest:row.manifest,evidence:row.evidence,report:row.report,changes:row.changes});
    step='checking the Desk package';
    execFileSync('cargo',['run','--locked','--example','catalog','--','check',folder],{stdio:'inherit'});
    return;
  }
  step='preparing the private review';
  const restage=command==='restage';
  if(restage)requireThat(row.ready&&row.state==='approved'&&!row.dispatch_revision,'No approved edition to restage.');
  const review=restage?row:JSON.parse(read(arg));
  if(extra&&!restage){
    const entries=readdirSync(extra,{withFileTypes:true});
    requireThat(entries.length<=8&&entries.every(f=>f.isFile()),'Use only regular files in a corrected edition.');
    files=Object.fromEntries(entries.sort((a,b)=>a.name.localeCompare(b.name)).map(f=>
      [f.name,new TextDecoder('utf-8',{fatal:true}).decode(readFileSync(join(extra,f.name)))]));
  }
  const checked=validate(files);
  requireThat(checked.meta.id===row.edition&&checked.meta.version===row.version,'Keep the edition ID and version.');
  if(checked.sha!==row.digest)requireThat(review.changes?.trim(),'Document every correction.');
  let candidate=null;
  if(review.ready===true){
    step='checking the signed live catalog';
    const [latest]=await sql`SELECT document FROM library.latest`;
    requireThat(latest.document===(await download('catalog.json')).toString(),'Resolve the outstanding catalog delivery first.');
    step='preparing just the reviewed edition';
    candidate=await buildCandidate({row,files,base:latest.document,publicKey,dir});
    step='staging the approved file set privately';
    r2('put','languageos-staging/packages/'+candidate.archive+'.losbook.zip',candidate.path);
  }
  if(checked.sha!==row.digest&&checked.sha!==row.candidate_sha){
    const path=join(dir,'proposed.json');
    writeFileSync(path,checked.bytes,{flag:'wx'});
    r2('put','languageos-submissions/reviews/'+id+'/'+checked.sha,path);
  }
  step='recording the review';
  await recordReview(sql,row,actor,review,checked,candidate);
  print({id,original_sha:row.digest,candidate_sha:checked.sha,ready:review.ready,base:candidate?.base});
}
main().catch(e=>{console.error('Stopped while '+step+'.',e instanceof Problem?e.message:'Check the operator tools and connection.');process.exitCode=1;});
