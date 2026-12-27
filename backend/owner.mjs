// SPDX-License-Identifier: MPL-2.0
import {execFileSync} from 'node:child_process';
export function ownerURL(){
  const url=new URL(execFileSync('neon',['connection-string','main','--project-id','dark-block-93007912',
    '--role-name','neondb_owner','--database-name','neondb'],{encoding:'utf8',stdio:['ignore','pipe','pipe']}).trim());
  if(url.username!=='neondb_owner'||!url.hostname.endsWith('.neon.tech')||url.pathname!=='/neondb'||!url.password)throw Error();
  return url;
}
