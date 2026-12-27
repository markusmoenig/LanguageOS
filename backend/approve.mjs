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
    await sql.transaction([
      sql`LOCK TABLE library.snapshots IN SHARE ROW EXCLUSIVE MODE`,
      sql`INSERT INTO library.snapshots(revision,document)
          SELECT ${catalog.revision},${document}
          WHERE (SELECT revision FROM library.latest) IS NOT DISTINCT FROM ${previous?.revision??null}::bigint
            AND NOT EXISTS(SELECT FROM community.dispatches WHERE released_at IS NULL)
            AND NOT EXISTS(
              SELECT FROM community.submissions s JOIN library.candidates c ON s.id=c.submission
              JOIN community.current_editions e ON e.edition_id=s.edition AND e.version=s.version
              WHERE s.state='published' AND NOT EXISTS(
                SELECT FROM jsonb_array_elements(${document}::jsonb #> '{catalog,resources}') r
                 WHERE r->>'sha256'=c.archive AND r->'meta'->>'id'=s.edition))`
    ]);
  }
  const [latest] = await sql`SELECT document FROM library.latest`;
  if (latest.document !== document) throw Error();
  console.log('Approved signed revision',catalog.revision, 'with',catalog.resources.length,'resources');
} catch {
  console.error('Approval failed. Check Neon access and the latest approved revision.');
  process.exitCode = 1;
}
