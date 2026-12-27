// SPDX-License-Identifier: MPL-2.0
import {unzipSync} from 'fflate';
import {digest,validate} from './intake.mjs';

export function reviewedFiles(row,bytes){
  if(row.bytes!==bytes.length||digest(bytes)!==row.digest)throw Error('Stored submission changed');
  const files=JSON.parse(bytes.toString('utf8'));
  const {meta,sha}=validate(files);
  if(meta.id!==row.edition||meta.version!==row.version||sha!==row.digest)throw Error('Metadata mismatch');
  return files;
}

// Check a verified catalog's archive against the exact, private file set.
// A ZIP digest alone cannot match the digest of the original JSON submission.
export function matchesReview(row,files,resource,archive){
  if(row.state!=='approved'||resource?.meta.id!==row.edition||resource.meta.version!==row.version||
    archive.length!==resource.bytes||digest(archive)!==resource.sha256)return false;
  const content=unzipSync(archive);
  return Object.keys(content).length===Object.keys(files).length &&
    Object.entries(files).every(([name,text])=>Object.hasOwn(content,name)&&Buffer.from(text).equals(content[name]));
}
