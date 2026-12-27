// SPDX-License-Identifier: MPL-2.0
// Apply the review schema without rotating the existing portal login.
import {readFileSync} from 'node:fs';
import {neon} from '@neondatabase/serverless';
import {ownerURL} from './owner.mjs';
try{
  const sql=neon(ownerURL().href);
  const source=readFileSync('editorial.sql','utf8').replace(/^--.*$/gm,'');
  const statements=source.match(/(?:\$\$[\s\S]*?\$\$|[^;$]|\$(?!\$))+;/g);
  await sql.transaction(statements.map(query=>sql.query(query,[])));
  const [check]=await sql`SELECT has_table_privilege('los_portal','community.review_queue','SELECT') AS can_read,
    has_table_privilege('los_portal','library.candidates','SELECT,INSERT,UPDATE,DELETE') AS can_prepare,
    has_column_privilege('los_portal','community.submissions','state','UPDATE') AS direct_state,
    has_table_privilege('los_portal','community.publishers','INSERT,UPDATE,DELETE') AS can_grant`;
  if(!check.can_read||check.can_prepare||check.direct_state||check.can_grant)throw Error();
  console.log('Verified editor schema and restricted website privileges.');
}catch(error){
  console.error('Editor setup failed.',/^[A-Z0-9_]+$/.test(error.code)?error.code:'');
  process.exitCode=1;
}
