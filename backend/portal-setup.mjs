// SPDX-License-Identifier: MPL-2.0
// Initial provisioning only. Subsequent deploys preserve the existing Worker secret.
import {neon} from '@neondatabase/serverless';
import {execFileSync} from 'node:child_process';
import {randomBytes} from 'node:crypto';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {ownerURL} from './owner.mjs';
process.umask(0o077);
let temp,step='opening the configured database';
try{
  const url=ownerURL(),sql=neon(url.href);
  const [existing]=await sql`SELECT EXISTS(SELECT FROM pg_roles WHERE rolname='los_portal') AS found`;
  if(existing.found&&process.argv[2]!=='--rotate')throw Error('already provisioned');
  step='provisioning the intake schema and role';
  const password=randomBytes(32).toString('hex');
  const statements=readFileSync('portal.sql','utf8')+'\n'+readFileSync('portal-grants.sql','utf8')+'\n'+readFileSync('editorial.sql','utf8');
  // Split simple SQL statements without splitting the dollar-quoted function body.
  const queries=statements.replace(/^--.*$/gm,'').match(/(?:\$\$[\s\S]*?\$\$|[^;$]|\$(?!\$))+;/g);
  await sql.transaction([
    ...(existing.found?[]:[sql`CREATE ROLE los_portal LOGIN NOINHERIT`]),
    ...queries.map(q=>sql.query(q,[])),
    sql`SELECT set_config('los.portal_password',${password},true) IS NOT NULL`,
    sql`DO $$ BEGIN EXECUTE format('ALTER ROLE los_portal PASSWORD %L',current_setting('los.portal_password')); END $$`
  ]);
  step='verifying privileges';
  const [access]=await sql`SELECT
    has_table_privilege('los_portal','library.snapshots','SELECT,INSERT,UPDATE,DELETE,TRUNCATE') AS snapshots,
    has_table_privilege('los_portal','community.editors','INSERT,UPDATE,DELETE') AS roles,
    has_column_privilege('los_portal','community.submissions','published_revision','UPDATE') AS publish`;
  if(Object.values(access).some(Boolean))throw Error();
  url.username='los_portal';url.password=password;
  step='testing the restricted connection';
  const [check]=await neon(url.href)`SELECT current_user AS role,count(*) AS total FROM community.current_editions`;
  if(check.role!=='los_portal'||!Number(check.total))throw Error();
  console.log('Verified the restricted intake login and',check.total,'editions.');
  step='deploying the website';
  mkdirSync('../.local',{recursive:true});
  temp=mkdtempSync('../.local/portal-');
  const file=temp+'/secrets.json';
  writeFileSync(file,JSON.stringify({PORTAL_DATABASE:url.href}),{mode:0o600});
  execFileSync('node_modules/.bin/wrangler',['deploy','--config','portal.jsonc','--secrets-file',file],
    {stdio:'inherit',env:{...process.env,WRANGLER_SEND_METRICS:'false',WRANGLER_HIDE_BANNER:'true',WRANGLER_LOG_PATH:'../.local/logs'}});
}catch(e){
  console.error('Stopped while '+step,/^[A-Z0-9_]+$/.test(e.code)?e.code:e.message==='already provisioned'?e.message:'');
  process.exitCode=1;
}finally{if(temp)rmSync(temp,{recursive:true,force:true});}
