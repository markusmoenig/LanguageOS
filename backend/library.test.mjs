// SPDX-License-Identifier: MPL-2.0
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {PGlite} from '@electric-sql/pglite';
import {serve,verify} from './library.mjs';

const read = name => readFileSync(new URL(name,import.meta.url));
const document = read('../data/catalog/catalog.json').toString();
const publicKey = read('../data/catalog.pub');
const PUBLISH_TOKEN = 'test'.repeat(10);
function bucket() {
  const objects = new Map();
  return {
    async get(key) {
      const item = objects.get(key);
      return item && {...item, text:async()=>item.body.toString(), writeHttpMetadata(){}};
    },
    head(key) {return this.get(key)},
    async put(key,body,opts={}) {
      const etag = createHash('sha256').update(body).digest('hex');
      if (opts.sha256 && etag !== opts.sha256) throw new Error('R2 checksum mismatch');
      if (opts.onlyIf?.etagDoesNotMatch && objects.has(key)) return null;
      if (opts.onlyIf?.etagMatches && opts.onlyIf.etagMatches !== objects.get(key)?.etag) return null;
      objects.set(key,{body,etag,size:body.length,customMetadata:opts.customMetadata});
      return objects.get(key);
    }
  };
}
test('Neon schema and signed catalog round trip', async () => {
  const db = new PGlite();
  try {
    await db.exec(read('schema.sql').toString());
    const catalog = await verify(document,publicKey);
    await db.query('INSERT INTO library.snapshots(revision,document) VALUES ($1,$2)', [catalog.revision,document]);
    const result = await db.query('SELECT document FROM library.latest');
    assert.equal(result.rows[0].document,document);
    const rows = (await db.query('SELECT * FROM library.releases')).rows;
    assert.equal(rows.length,catalog.resources.length);
    assert.deepEqual(new Set(rows.map(row=>row.metadata.kind)),new Set(['book','translation','grammar','dictionary','script']));
    assert.ok(rows.some(r=>r.metadata.kind==='book' && r.work_id===rows.find(r=>r.metadata.kind==='translation').work_id));
    await assert.rejects(db.query('INSERT INTO library.snapshots(revision,document) VALUES ($1,$2)', [catalog.revision+1,document]));
    await db.exec(read('publisher-role.sql').toString());
    await db.exec('SET ROLE los_publisher');
    const published = await db.query('SELECT document FROM library.latest');
    assert.equal(published.rows[0].document,document);
    await assert.rejects(db.query('SELECT document FROM library.snapshots'), /permission denied/);
    await assert.rejects(db.query('DELETE FROM library.snapshots'), /permission denied/);
  } finally {await db.close()}
});
test('publishing requires authorization, the signed snapshot and all matching archives',async()=>{
  const env = {STAGING:bucket(),LIBRARY:bucket(),PUBLISH_TOKEN};
  const publish = (token=PUBLISH_TOKEN,data=document) => serve(new Request('https://test/admin/publish',{
    method:'POST',headers:{Authorization:'Bearer '+token}
  }),env,async()=>data,publicKey);
  const get = path => serve(new Request('https://test/'+path),env,()=>assert.fail('Unexpected Neon connection'),publicKey);
  assert.equal((await publish('bad')).status,401);
  assert.equal((await publish('x'.repeat(PUBLISH_TOKEN.length))).status,401);
  assert.equal((await get('admin/publish')).status,404);
  assert.equal((await get('staging/catalog.json')).status,404);
  await assert.rejects(publish(PUBLISH_TOKEN,document.replace('Latin','German')),/signature/);
  assert.equal((await publish()).status,409);
  assert.equal((await get('catalog.json')).status,404);
  const paths = JSON.parse(document).catalog.resources.map(r=>'packages/'+r.sha256+'.losbook.zip');
  for(const path of paths) await env.STAGING.put(path,read('../data/catalog/'+path));
  const broken = read('../data/catalog/'+paths[1]);
  broken[0]^=1;
  await env.STAGING.put(paths[1],broken);
  await assert.rejects(publish(),/checksum/);
  assert.equal((await get('catalog.json')).status,404);
  await env.STAGING.put(paths[1],read('../data/catalog/'+paths[1]));
  assert.equal((await publish()).status,200);
  assert.equal((await publish()).status,200);
  assert.equal((await publish(PUBLISH_TOKEN,document+' ')).status,409);
  assert.equal(await (await get('catalog.json')).text(),document);
  for (const path of paths) assert.deepEqual(Buffer.from(await (await get(path)).arrayBuffer()), read('../data/catalog/'+path));
});
