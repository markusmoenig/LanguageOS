// SPDX-License-Identifier: MPL-2.0
import {requireThat} from './intake.mjs';

// Both the operator CLI and the website must claim the same frozen release.
// A retry resumes the existing dispatch without issuing another revision.
export async function release(sql,id,actor,sha,deliver){
  requireThat(typeof sha==='string'&&/^[a-f0-9]{64}$/.test(sha),'Select an exact edition.');
  const [job]=await sql`SELECT * FROM community.start_release(${id}::uuid,${actor},${sha})`;
  requireThat(job,'Approval, release permission or preparation is missing. Refresh and check the catalog revision.',409);
  const revision=Number(job.rev);
  if(!job.done){
    const delivered=await deliver(revision,job.edition_id,job.blob_hash);
    requireThat(delivered===revision,'Delivery is incomplete. Retry this release.',503);
    const [result]=await sql`SELECT community.finish_release(${id}::uuid,${actor},${sha},${revision}::bigint) AS ok`;
    requireThat(result.ok,'Refresh before retrying this release.',409);
  }
  return {revision,edition:job.edition_id,state:'published'};
}
