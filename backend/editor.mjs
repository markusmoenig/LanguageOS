// SPDX-License-Identifier: MPL-2.0
// Run inside backend/. Never give the public application the database owner login.
import {neon} from '@neondatabase/serverless';
import {ownerURL} from './owner.mjs';

const [command,id]=process.argv.slice(2);
try{
  if(!['grant','publisher'].includes(command)||!/^[a-f0-9]{8}-(?:[a-f0-9]{4}-){3}[a-f0-9]{12}$/i.test(id))throw Error();
  const sql=neon(ownerURL().href);
  const changed=command==='grant'
    ?await sql`INSERT INTO community.editors(user_id)
      SELECT id::text FROM neon_auth."user" WHERE id::text=${id} AND "emailVerified" IS TRUE
      ON CONFLICT DO NOTHING RETURNING user_id`
    :await sql`INSERT INTO community.publishers(user_id)
      SELECT e.user_id FROM community.editors e JOIN neon_auth."user" u ON u.id::text=e.user_id
      WHERE e.user_id=${id} AND u."emailVerified" IS TRUE
      ON CONFLICT DO NOTHING RETURNING user_id`;
  if(!changed.length)throw Error();
  console.log(command==='grant'?'Editor granted.':'Publisher granted.');
}catch{
  console.error('No role granted. Check the verified account, existing roles and operator access.');
  process.exitCode=1;
}
