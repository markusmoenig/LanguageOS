// SPDX-License-Identifier: MPL-2.0
// Operator-only step after inspecting the signed release and staging its archives.
import {execFileSync} from 'node:child_process';
import {readFile} from 'node:fs/promises';
import {neon} from '@neondatabase/serverless';
import {verify} from './library.mjs';

const data = file => readFile(new URL('../data/' + file, import.meta.url));
const document = (await data('catalog/catalog.json')).toString();
const catalog = await verify(document, await data('catalog.pub'));
if (process.argv[2] !== String(catalog.revision)) {
  throw Error('Supply the reviewed revision number to approve this release');
}
try {
  const url = execFileSync('neon', ['connection-string','main',
    '--project-id','dark-block-93007912','--role-name','neondb_owner',
    '--database-name','neondb'], {encoding:'utf8', stdio:['ignore','pipe','pipe']}).trim();
  const sql = neon(url);
  const [previous] = await sql`SELECT revision, document FROM library.latest`;
  if (previous && Number(previous.revision) >= catalog.revision) {
    if (previous.document !== document) throw Error();
  } else {
    await sql`INSERT INTO library.snapshots(revision,document)
              VALUES (${catalog.revision}, ${document})`;
  }
  const [latest] = await sql`SELECT document FROM library.latest`;
  if (latest.document !== document) throw Error();
  console.log('Approved signed revision',catalog.revision, 'with',catalog.resources.length,'resources');
} catch {
  console.error('Approval failed. Check Neon access and the latest approved revision.');
  process.exitCode = 1;
}
