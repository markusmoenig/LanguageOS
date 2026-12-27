// SPDX-License-Identifier: MPL-2.0
// Offline cross-check of the Rust packager and JavaScript private release verifier.
import {execFileSync} from 'node:child_process';
import {generateKeyPairSync,sign} from 'node:crypto';
import {readFileSync,writeFileSync,mkdtempSync} from 'node:fs';
import assert from 'node:assert/strict';
import {buildCandidate} from './editorial.mjs';
import {publish} from './library.mjs';

const dir=mkdtempSync('../target/editorial-');
const {publicKey,privateKey}=generateKeyPairSync('ed25519');
const key=publicKey.export({type:'spki',format:'der'}).subarray(-32);
writeFileSync(dir+'/key',privateKey.export({type:'pkcs8',format:'der'}).subarray(-32),{mode:0o600});
const {catalog}=JSON.parse(readFileSync('../data/catalog/catalog.json'));
const base=JSON.stringify({catalog,signature:[...sign(null,Buffer.from(JSON.stringify(catalog)),privateKey)]});
const manifest={schema:2,id:'test.review',work:'test.work',scheme:'plain',title:'Test fixture',study_language:'la',version:'1.0.0',
  dependencies:[],kind:'book',format:'plain',author:'Example',source:'Example',rights_holder:'Example',credit:'Example',license:'CC0',distribution:'community'};
const files={'manifest.json':JSON.stringify(manifest),'text.txt':'Gallia est omnis divisa in partes tres.'};
const row={edition:manifest.id,version:manifest.version,manifest};
const result=await buildCandidate({row,files,base,publicKey:key,dir,sign:(folder,baseline,out)=>{
  execFileSync('cargo',['run','--locked','--example','catalog','--','candidate',folder,baseline,out,dir+'/key'],{stdio:'inherit'});
}});
const data=readFileSync(result.path);
const bucket=new Map([['catalog.json',base]]);
const env={LIBRARY:{
  async put(path,value){bucket.set(path,value);return true;},
  async get(path){return {text:async()=>bucket.get(path),arrayBuffer:async()=>bucket.get(path)};},
  async head(){return null;}
},STAGING:{async get(){return {body:data,size:data.length};}}};
const expected={revision:catalog.revision+1,edition:row.edition,archive:result.archive};
const deliver=job=>publish(env,async()=>result.document,key,job);
assert.equal((await deliver({...expected,edition:'other'})).status,409);
assert.equal(bucket.get('catalog.json'),base);
assert.equal((await deliver(expected)).status,200);
assert.equal(bucket.get('catalog.json'),result.document);
assert.equal(bucket.size,2);
console.log('Offline single-edition signing, verification and delivery passed.');
