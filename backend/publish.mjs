// SPDX-License-Identifier: MPL-2.0
// The only writable public route promotes the latest approved Neon snapshot.
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {verify} from './library.mjs';
const read = name => readFile(new URL('../' + name, import.meta.url));
const origin = (await read('data/library-origin.txt')).toString().trim();
if (origin !== 'https://languageos-library.languageos-library.workers.dev') {
  throw Error('Check the publishing destination before sending a credential');
}
const document = (await read('data/catalog/catalog.json')).toString();
const key = await read('data/catalog.pub');
const catalog = await verify(document,key);
async function request(path, expected, options = {}) {
  const response = await fetch(origin + '/' + path, {
    redirect:'error', signal:AbortSignal.timeout(60000), ...options
  });
  if (response.status !== expected) throw Error(path + ' returned HTTP ' + response.status);
  return response;
}
await request('admin/publish',401,{method:'POST'});
await request('staging/catalog.json',404);
if (process.argv.includes('--promote')) {
  const token = (await read('.local/publish.token')).toString().trim();
  const response = await request('admin/publish',200,{
    method:'POST',headers:{Authorization:'Bearer '+token}
  });
  const result = await response.json();
  if (result.revision !== catalog.revision || result.resources !== catalog.resources.length)
    throw Error('Remote approval differs from the expected revision');
  console.log('Published revision',result.revision);
}
const served = await (await request('catalog.json',200)).text();
await verify(served,key);
if (served !== document) throw Error('Unexpected published catalog');
for (const {sha256,bytes,meta} of catalog.resources) {
  const path = 'packages/'+sha256+'.losbook.zip';
  await request(path,200,{method:'HEAD'});
  const data = Buffer.from(await (await request(path,200)).arrayBuffer());
  if (data.length !== bytes || createHash('sha256').update(data).digest('hex') !== sha256)
    throw Error('Archive verification failed for ' + meta.id);
  console.log('Verified',meta.study_language,meta.title,bytes,'bytes');
}
