// SPDX-License-Identifier: MPL-2.0
import languages from '../data/languages.json' with {type:'json'};
import {createHash} from 'node:crypto';
import valid from 'semver/functions/valid.js';
import gt from 'semver/functions/gt.js';

export class Problem extends Error {
  constructor(message,status=400){ super(message); this.status=status; }
}
export function requireThat(condition, message, status){
  if (!condition) throw new Problem(message,status);
}
export const digest = bytes => createHash('sha256').update(bytes).digest('hex');
export const limit = 8*1024*1024;
const file = {plain:'text.txt',sections:'sections.tsv',entries:'entries.tsv',passages:'passages.json',topics:'topics.json'};
const formats = {book:['plain','sections','passages'],translation:['sections','passages'],
  dictionary:['entries'],grammar:['topics','plain','sections','passages'],script:['topics','plain','sections','passages']};
const identifier = s => typeof s==='string' && /^[a-zA-Z0-9][a-zA-Z0-9._-]{0,150}$/.test(s);
const filled = s => typeof s==='string' && s.trim() && !s.includes('\0');
export function parse(s){
  try {return JSON.parse(s);} catch {throw new Problem('Check the JSON syntax in your files.');}
}
export function validate(files) {
  requireThat(files && typeof files==='object' && !Array.isArray(files) && typeof files['manifest.json']==='string','Select an exported .losbook folder.');
  requireThat(files['manifest.json'].length<=32768,'The manifest is too large.');
  const m=parse(files['manifest.json']);
  requireThat(m?.schema===2 && identifier(m.id) && identifier(m.work) && identifier(m.scheme),'Check the schema, edition, work and reference scheme.');
  requireThat(m.distribution==='community','Only free Community editions can be submitted.');
  requireThat(Object.hasOwn(formats,m.kind) && formats[m.kind].includes(m.format),'Unsupported resource format.');
  requireThat(valid(m.version) && valid(m.version)===m.version,'Use a release version such as 1.0.0.');
  requireThat(Array.isArray(m.dependencies) && !m.dependencies.length,'Submit a self-contained edition.');
  const fields=['title','author','study_language','source','license','rights_holder','credit'];
  const known=new Set([...fields,'translation_language','explanation_language','schema','dependencies','id','work','scheme','distribution','kind','format',
    'version','edition','aliases','translator','translated_from','editor','publisher','description','date','source_license','citation','parts']);
  requireThat(Object.keys(m).every(k=>known.has(k)) && !JSON.stringify(m).includes('\\u0000'),'Check the manifest fields.');
  requireThat(m.aliases==null||Array.isArray(m.aliases)&&m.aliases.every(filled),'Check the aliases.');
  const language=id=>typeof id==='string'&&Object.hasOwn(languages,id);
  requireThat(language(m.study_language),'Choose the study language from the suggestions.');
  requireThat(m.kind==='translation'?language(m.translation_language)&&m.explanation_language==null:
    m.translation_language==null&&(language(m.explanation_language)||m.kind!=='dictionary'&&m.explanation_language==null),
    'Check the translation or explanation language.');
  if (m.kind==='translation') {
    fields.push('translator','source_license');
    requireThat(identifier(m.translated_from) && m.id!==m.translated_from,'Identify a published original edition.');
  } else requireThat(!m.translated_from,'Only a translation has a source edition.');
  for(const key of fields) requireThat(filled(m[key]) && m[key].length<=1800,'Check the '+key.replaceAll('_',' ')+'.');
  const allowed=['manifest.json',file[m.format],'README.md'];
  if(m.format==='entries') allowed.push('forms.tsv');
  if(m.format==='sections') allowed.push('publication.json','styles.json');
  if(m.format==='passages') allowed.push('alignment.tsv');
  if(m.format==='plain') allowed.push('styles.json');
  for(const [name,data] of Object.entries(files))
    requireThat(allowed.includes(name) && filled(data),'Unexpected, empty or non-text file. Select only the exported resource.');
  const data=files[file[m.format]];
  requireThat(filled(data),'Missing '+file[m.format]);
  if(['entries','sections'].includes(m.format)){
    const rows=data.trimEnd().split(/\r?\n/);
    requireThat(rows.length<=100000,'Too many rows for preview.');
    for(const row of rows){
      const fields=row.split('\t');
      requireThat(fields.length===2 && fields.every(filled),'Rows must contain two tab-separated fields.');
      if(m.format==='sections') requireThat(/^\d+\.\d+(\.\d+)?$/.test(fields[0]),'Check the section addresses.');
    }
  }
  if(['passages','topics'].includes(m.format)){
    const rows=parse(data);
    requireThat(Array.isArray(rows) && rows.length && rows.length<=50000 && rows.every(r=>m.format==='topics'
      ? filled(r?.label)&&filled(r.title)&&filled(r.body)
      : filled(r?.text)&&r.stage==='finished'&&Array.isArray(r.anchors)&&r.anchors.length&&r.anchors.every(filled)),
      'Check topic fields or finish the passages and their references before submitting.');
  }
  const bytes=Buffer.from(JSON.stringify(files));
  requireThat(bytes.length<=limit,'The edition exceeds the 8 MiB preview limit.',413);
  return {meta:m,bytes,sha:digest(bytes)};
}

export async function submit(sql,bucket,user,body){
  const {files,evidence,rights,human}=body;
  requireThat(rights===true && human===true && filled(evidence) && evidence.trim().length>=5 && evidence.length<=2400,
    'Confirm authorship and distribution rights and supply evidence for the reviewer.');
  const {meta,bytes,sha}=validate(files);
  const [previous]=await sql`SELECT version FROM community.current_editions WHERE edition_id=${meta.id}`;
  requireThat(!previous||gt(meta.version,previous.version),'Increase the edition version.',409);
  const id=crypto.randomUUID();
  const key='submissions/'+id;
  const saved=await bucket.put(key,bytes,{onlyIf:{etagDoesNotMatch:'*'},sha256:sha});
  requireThat(saved,'Could not store the upload.',503);
  // Clean up a definite rejection only. A lost database reply may follow a successful commit.
  const [row]=await sql`SELECT community.intake(${user},${id}::uuid,${JSON.stringify(meta)}::jsonb,${evidence.trim()},${sha},${bytes.length}) AS result`;
  if(row.result!=='ok'){
    await bucket.delete(key);
    const errors={quota:'Six submissions per day. Please try again tomorrow.',busy:'An edition with this ID is already in review.',
      reserved:'This edition belongs to another contributor.',source:'Choose the published original for this translation.'};
    throw new Problem(errors[row.result]||'Could not submit.',row.result==='quota'?429:409);
  }
  return {id,digest:sha,state:'pending'};
}
