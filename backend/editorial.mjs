// SPDX-License-Identifier: MPL-2.0
// Owner-side preparation. No portal login may write a candidate or read its signed document.
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {requireThat,validate} from './intake.mjs';
import {verify} from './library.mjs';
import {matchesReview} from './review.mjs';

export function materialize(folder,files){
  validate(files);
  mkdirSync(folder,{mode:0o700});
  for(const [name,data] of Object.entries(files))writeFileSync(join(folder,name),data,{flag:'wx',mode:0o600});
}

export async function buildCandidate({row,files,base,publicKey,sign,dir}){
  const source=await verify(base,publicKey);
  const {meta}=validate(files);
  for(const field of ['id','version','kind','work','scheme','translated_from']){
    requireThat(meta[field]===row.manifest[field],'A correction cannot change the edition identity.');
  }
  const folder=join(dir,'candidate.losbook'),baseline=join(dir,'baseline.json'),output=join(dir,'release');
  materialize(folder,files);
  writeFileSync(baseline,base,{flag:'wx'});
  if(sign)sign(folder,baseline,output);
  else execFileSync('cargo',['run','--locked','--example','catalog','--','candidate',folder,baseline,output,'../.local/catalog.key'],{stdio:'inherit'});
  const document=readFileSync(join(output,'catalog.json'),'utf8');
  const signed=await verify(document,publicKey);
  const others=c=>c.resources.filter(r=>r.meta.id!==row.edition);
  requireThat(signed.revision===source.revision+1&&isDeepStrictEqual(others(source),others(signed)),
    'This release would change other editions.');
  const item=signed.resources.find(r=>r.meta.id===row.edition);
  const path=join(output,'packages',item.sha256+'.losbook.zip');
  requireThat(matchesReview({...row,state:'approved'},files,item,readFileSync(path)),'Release does not match the reviewed files.');
  return {document,path,archive:item.sha256,base:source.revision};
}

export async function recordReview(sql,row,actor,{report,changes,ready},checked,candidate){
  const {sha,bytes}=checked;
  requireThat(typeof ready==='boolean'&&ready===!!candidate&&typeof report==='string'&&report.trim()&&report.length<=30000
    &&typeof changes==='string'&&changes.length<=16000&&(sha===row.digest||changes.trim()),'Include findings and the corrections log.');
  const [result]=await sql`SELECT community.prepare_review(${row.id}::uuid,${actor},${row.candidate_sha},${sha},${bytes.length},
    ${report},${changes},${ready},${candidate?.base??null}::bigint,${candidate?.document??null},${candidate?.archive??null}) AS ok`;
  requireThat(result.ok,'Candidate or approval changed. Inspect the current queue again.',409);
}
