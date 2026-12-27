// SPDX-License-Identifier: MPL-2.0
// Upload just the archives referenced by the verified catalog. No private keys go to R2.
import { verify } from './library.mjs';
import { readFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const path = relative => fileURLToPath(new URL(relative, import.meta.url));
const catalog = await verify(await readFile(path('../data/catalog/catalog.json'),'utf8'), await readFile(path('../data/catalog.pub')));
const upload = process.argv.includes('--remote');
const files = [];
for (const {sha256,bytes} of catalog.resources) {
  const object = 'packages/'+sha256+'.losbook.zip';
  const file = path('../data/catalog/'+object);
  const contents = await readFile(file);
  if (contents.length !== bytes || createHash('sha256').update(contents).digest('hex') !== sha256) {
    throw new Error('Wrong archive: '+object);
  }
  files.push({file,object});
}
for (const {file,object} of files) {
  if (upload) execFileSync(process.execPath,[path('node_modules/wrangler/bin/wrangler.js'),
    'r2','object','put','languageos-staging/'+object,'--file',file,'--remote'],{stdio:'inherit'});
}
console.log(`Snapshot ${catalog.revision}: ${files.length} archives ${upload?'staged':'verified locally'}.`);
