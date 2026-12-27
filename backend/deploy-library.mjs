// SPDX-License-Identifier: MPL-2.0
// First deployment only. Subsequent code deployments use npm run deploy.
import {neon} from '@neondatabase/serverless';
import {execFileSync} from 'node:child_process';
import {randomBytes} from 'node:crypto';
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {verify} from './library.mjs';

process.umask(0o077);
const local = fileURLToPath(new URL('../.local/', import.meta.url));
const tokenFile = local + 'publish.token';
const secret = () => randomBytes(32).toString('hex');
let step = 'reading the signed catalog';
let tmp;
try {
  const document = readFileSync('../data/catalog/catalog.json','utf8');
  await verify(document, readFileSync('../data/catalog.pub'));
  step = 'obtaining the main branch connection';
  const url = new URL(execFileSync('neon', ['connection-string','main',
    '--project-id','dark-block-93007912','--role-name','neondb_owner',
    '--database-name','neondb'], {encoding:'utf8', stdio:['ignore','pipe','pipe']}).trim());
  if (url.username !== 'neondb_owner' || !url.hostname.endsWith('.neon.tech') ||
      url.pathname !== '/neondb' || !url.password) throw Error();
  const owner = neon(url.href);
  step = 'checking publisher privileges and approved snapshot';
  const [row] = await owner`SELECT document,
    has_table_privilege('los_publisher','library.latest','SELECT') AS can_read,
    has_table_privilege('los_publisher','library.snapshots','SELECT,INSERT,UPDATE,DELETE,TRUNCATE') AS direct_access
    FROM library.latest`;
  if (!row?.can_read || row.direct_access || row.document !== document) throw Error();
  mkdirSync(local,{recursive:true, mode:0o700});
  step = 'creating the local publishing credential (refusing to overwrite)';
  const token = secret();
  writeFileSync(tokenFile, token, {flag:'wx', mode:0o600});
  step = 'setting the restricted publisher password';
  const password = secret();
  // Keep credentials out of command arguments and SQL text.
  await owner.transaction([
    owner`SELECT set_config('los.publisher_password', ${password}, true) IS NOT NULL`,
    owner`DO $$ BEGIN
      EXECUTE format('ALTER ROLE los_publisher PASSWORD %L', current_setting('los.publisher_password'));
    END $$`
  ]);
  url.username = 'los_publisher';
  url.password = password;
  step = 'testing the restricted login';
  const [check] = await neon(url.href)`SELECT current_user AS role, document FROM library.latest`;
  if (check?.role !== 'los_publisher' || check.document !== document) throw Error();
  console.log('Approved snapshot and restricted publisher login verified.');
  step = 'deploying the Worker';
  tmp = mkdtempSync(local+'worker-');
  const file = tmp+'/secrets.json';
  writeFileSync(file, JSON.stringify({DATABASE_URL:url.href, PUBLISH_TOKEN:token}), {mode:0o600});
  execFileSync('node_modules/.bin/wrangler',['deploy','--secrets-file',file],{
    stdio:'inherit', env:{...process.env, WRANGLER_SEND_METRICS:'false',
      WRANGLER_HIDE_BANNER:'true', WRANGLER_LOG_PATH:local+'logs'}
  });
} catch (error) {
  // Database errors can include connection strings. Report only diagnostic codes.
  console.error('Stopped while '+step, /^[A-Z0-9_]+$/.test(error.code) ? error.code : '');
  process.exitCode = 1;
} finally {
  if (tmp) rmSync(tmp,{recursive:true,force:true});
}
