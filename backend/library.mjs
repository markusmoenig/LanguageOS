// SPDX-License-Identifier: MPL-2.0
import { timingSafeEqual } from 'node:crypto';

const root = 'catalog.json';
const archive = /^packages\/[a-f0-9]{64}\.losbook\.zip$/;
const keyFor = digest => `packages/${digest}.losbook.zip`;
const encode = value => new TextEncoder().encode(value);

export async function verify(document, publicKey) {
  const {catalog, signature} = JSON.parse(document);
  const key = await crypto.subtle.importKey('raw', publicKey, 'Ed25519', false, ['verify']);
  if (!await crypto.subtle.verify('Ed25519', key, new Uint8Array(signature), encode(JSON.stringify(catalog)))) {
    throw new Error('Invalid signature');
  }
  if (catalog.schema !== 1 || !Number.isSafeInteger(catalog.revision) || catalog.revision <= 0 ||
      !Array.isArray(catalog.resources) || encode(document).length > 8388608) throw new Error('Invalid catalog');
  const ids = new Set();
  for (const item of catalog.resources) {
    if (!archive.test(keyFor(item.sha256)) || item.meta.distribution !== 'community' ||
        !Number.isSafeInteger(item.bytes) || item.bytes < 1 || item.bytes > 67108864 ||
        ids.has(item.meta.id)) throw new Error('Invalid public release');
    ids.add(item.meta.id);
  }
  return catalog;
}

// Promotion is retryable. Only move the catalog pointer after every archive is available.
export async function publish(env, latest, publicKey, expected) {
  const document = await latest();
  if (!document) return new Response('No approved release', {status:404});
  const catalog = await verify(document, publicKey);
  if(expected && (catalog.revision!==expected.revision||
      !catalog.resources.some(r=>r.meta.id===expected.edition&&r.sha256===expected.archive)))
    return new Response('Stale release',{status:409});
  let unchanged=new Set();
  const current = await env.LIBRARY.get(root);
  if (current) {
    const previous = await current.text();
    const last = await verify(previous, publicKey);
    if(expected)unchanged=new Set(last.resources.map(r=>r.sha256));
    if (last.revision > catalog.revision || (last.revision === catalog.revision && document !== previous)) {
      return new Response('Conflicting snapshot', {status:409});
    }
  }
  for (const {sha256, bytes} of catalog.resources) {
    if(unchanged.has(sha256)&&sha256!==expected.archive)continue;
    const path = keyFor(sha256);
    const existing = await env.LIBRARY.head(path);
    if (existing?.size === bytes && existing.customMetadata?.sha256 === sha256) continue;
    const staged = await env.STAGING.get(path);
    if (staged?.size !== bytes) return new Response('Incomplete staging', {status:409});
    await env.LIBRARY.put(path, staged.body, {
      sha256, customMetadata:{sha256},
      httpMetadata:{contentType:'application/zip', cacheControl:'public, max-age=31536000, immutable'}
    });
  }
  if(expected){
    const copy=await env.LIBRARY.get(keyFor(expected.archive));
    const hash=await crypto.subtle.digest('SHA-256',await copy.arrayBuffer());
    if(Buffer.from(hash).toString('hex')!==expected.archive)throw Error('Archive differs from the signed release');
  }
  const saved = await env.LIBRARY.put(root, document, {
    onlyIf: current ? {etagMatches:current.etag} : {etagDoesNotMatch:'*'},
    httpMetadata:{contentType:'application/json', cacheControl:'no-cache'}
  });
  if(expected && saved && await (await env.LIBRARY.get(root)).text()!==document)throw Error('Catalog changed');
  return saved ? Response.json({revision:catalog.revision, resources:catalog.resources.length})
               : new Response('Concurrent publication, retry', {status:409});
}

export async function serve(request, env, latest, publicKey) {
  const path = new URL(request.url).pathname.slice(1);
  if (path === 'admin/publish' && request.method === 'POST') {
    if (!env.PUBLISH_TOKEN || env.PUBLISH_TOKEN.length < 32) return new Response(null,{status:503});
    const expected = encode('Bearer ' + env.PUBLISH_TOKEN);
    const supplied = encode(request.headers.get('authorization') || '');
    if (expected.length !== supplied.length || !timingSafeEqual(expected,supplied)) return new Response(null,{status:401});
    const revision=request.headers.get('X-Revision');
    return publish(env,latest,publicKey,revision===null?undefined:{
      revision:Number(revision),edition:request.headers.get('X-Edition'),archive:request.headers.get('X-Archive')
    });
  }
  if (!['GET','HEAD'].includes(request.method) || !(path === root || archive.test(path))) {
    return new Response(null,{status:404});
  }
  const head = request.method === 'HEAD';
  const obj = head ? await env.LIBRARY.head(path) : await env.LIBRARY.get(path);
  if (!obj) return new Response(null,{status:404});
  const headers = new Headers({'X-Content-Type-Options':'nosniff',ETag:obj.httpEtag});
  obj.writeHttpMetadata(headers);
  return new Response(head ? null : obj.body,{headers});
}
