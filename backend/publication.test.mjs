// SPDX-License-Identifier: MPL-2.0
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {compile,draft,readDraft} from './publication.mjs';
import {validate} from './intake.mjs';

// Structural fixtures only. These are never imported into the Library.
function sample(){
  const d=draft();
  const meta=JSON.parse(readFileSync('../data/library/white.losbook/manifest.json'));
  for(const k of ['author','title','study_language','explanation_language','source','license','rights_holder','credit'])
    d.meta[k]=meta[k];
  d.lessons=[{title:'α',blocks:[
    {type:'dictionary',title:'ἆ',text:'𓀀'},
    {type:'grammar',title:'β',text:'երկու\nद्वि'}
  ]},{title:'γ',blocks:[
    {type:'table',title:'δ',role:'exercises',rows:[['א','ב'],['','Ω']]},
    {type:'script',title:'ε',text:'δ'}
  ]}];
  d.start=1;
  return d;
}
test('draft export preserves the edition id, anchors, UTF-8 spans, tools and layout',()=>{
  const d=sample();
  const files=compile(readDraft(JSON.stringify(d)));
  validate(files);
  assert.equal(JSON.parse(files['manifest.json']).id,d.id);
  const s=JSON.parse(files['styles.json']);
  const p=JSON.parse(files['publication.json']);
  const text=Buffer.from(files['sections.tsv'].trim().split('\n').map(s=>s.split('\t')[1]).join('\n\n'));
  const [start,split,end]=p.resources[0].entries[0].span;
  assert.equal(text.subarray(start,split).toString(),'ἆ');
  assert.equal(text.subarray(split,end).toString(),' 𓀀');
  assert.equal(text.subarray(...s.tables[0].rows[1].cells[1][1][0]).toString(),'Ω');
  assert.deepEqual(p.resources[1].topics[0].rows,['1.1.4','1.1.5']);
  assert.deepEqual(p.resources[2].topics[0].rows,['1.2.3','1.2.4']);
  assert.equal(p.desk.start,'1.2.1');
  assert.equal(p.desk.layouts[0].columns.length,3);
  assert.equal(p.desk.layouts[1].columns.length,2);
  d.lessons[0].blocks.shift();
  assert(!compile(d)['publication.json'].includes('dictionary'));
});
test('invalid drafts and incomplete publications cannot export',()=>{
  const d=sample();
  assert.throws(()=>compile({...d,id:'../file'}));
  assert.throws(()=>compile({...d,start:10}));
  assert.throws(()=>compile({...d,meta:{...d.meta,license:''}}));
  assert.throws(()=>compile({...d,layout:{...d.layout,reader:0}}));
  d.lessons[1].blocks[0].rows[1]=['',''];
  assert.throws(()=>compile(d),/empty table row/);
  d.lessons[1].blocks[0].rows[1]=['a'];
  assert.throws(()=>compile(d),/Invalid publication draft/);
  assert.throws(()=>compile({...d,start:0,lessons:[{title:'A',blocks:[]}]}),/study topic/);
});
