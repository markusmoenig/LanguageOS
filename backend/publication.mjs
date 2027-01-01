// SPDX-License-Identifier: MPL-2.0
// Drafts store source blocks. Derive every address and byte span afresh on export.
export const topics=['grammar','exercises','script','vocabulary','commentary'];
export const roles=['dictionary', ...topics];
export const kinds=['paragraph','heading','table',...roles];
export const widgets=['reader','notebook',...roles];
export const label=s=>s[0].toUpperCase()+s.slice(1);
export const fields=['title','author','study_language','explanation_language','source','license','rights_holder','credit','version'];
export function draft(){
  return {schema:1,id:'edition.'+crypto.randomUUID(),meta:{version:'1.0.0'},start:0,
    layout:{reader:1,notebook:1,dictionary:2,grammar:2,script:3,exercises:3,vocabulary:0,commentary:0},
    lessons:[{title:'',blocks:[]}]};
}
const check=(ok,msg)=>{if(!ok)throw Error(msg)};
export function readDraft(raw){
  const d=JSON.parse(raw), str=s=>typeof s==='string'&&!s.includes('\0');
  check(d?.schema===1 && str(d.id) && /^edition\.[0-9a-f-]{36}$/.test(d.id) && d.meta &&
    Object.keys(d.meta).every(k=>fields.includes(k)&&str(d.meta[k])) &&
    widgets.every(w=>[0,1,2,3].includes(d.layout?.[w])) && d.layout.reader &&
    Array.isArray(d.lessons)&&d.lessons.length&&Number.isInteger(d.start)&&d.lessons[d.start] &&
    d.lessons.every(l=>str(l.title)&&Array.isArray(l.blocks)&&l.blocks.every(b=>
      kinds.includes(b.type) && (b.type==='table'?
        ['',...topics].includes(b.role)&&str(b.title)&&Array.isArray(b.rows)&&b.rows.length&&
        b.rows.every(r=>Array.isArray(r)&&r.length>0&&r.length<=12&&r.length===b.rows[0].length&&r.every(str)):
        str(b.text)&&str(b.title)))),'Invalid publication draft.');
  return d;
}
export const role=b=>b.type==='table'?b.role:roles.includes(b.type)?b.type:'';
export function columns(layout,active){
  return [1,2,3].map(n=>widgets.filter(w=>layout[w]===n&&(['reader','notebook'].includes(w)||active.has(w))))
    .filter(col=>col.length);
}
const utf8=new TextEncoder();
const size=s=>utf8.encode(s).length;
const line=s=>s.replace(/[\r\n\t]+/g,' ').trim();
export function compile(d){
  readDraft(JSON.stringify(d));
  const meta=Object.fromEntries(fields.map(k=>[k,line(d.meta[k]||'')]));
  for(const k of fields)check(meta[k]&&meta[k].length<=1800,'Complete the edition details ('+k.replaceAll('_',' ')+').');
  check(/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(meta.version),'Use a version such as 1.0.0.');
  const manifest={schema:2,id:d.id,work:d.id,kind:'book',format:'sections',scheme:'lesson.paragraph',
    parts:[{number:1,label:'Lesson'}],dependencies:[],distribution:'community',...meta};
  const tools=new Map(),sections=[],bold=[],tables=[];
  let pos=0;
  d.lessons.forEach((lesson,i)=>{
    let n=0;
    const row=(s,strong=false)=>{
      const address='1.'+(i+1)+'.'+(++n),start=pos,end=start+size(s);
      check(s,'Empty row in lesson '+(i+1)+'.');
      sections.push(address+'\t'+s);
      if(strong)bold.push([start,end]);
      pos=end+2;
      return {address,start,end};
    };
    check(lesson.title.trim(),'Add a heading to lesson '+(i+1)+'.');
    row(line(lesson.title),true);
    lesson.blocks.forEach((b,j)=>{
      const where='Lesson '+(i+1)+', block '+(j+1);
      const r=role(b),dict=r==='dictionary',title=line(b.title),rows=[];
      if(r&&!tools.has(r))tools.set(r,{role:r,title:meta.title+' · '+label(r),follow_lesson:!dict&&r!=='script',
        ...(dict?{study_language:meta.study_language,explanation_language:meta.explanation_language,entries:[]}:{topics:[]})});
      if(r&&!dict){
        check(title,where+' needs a topic heading.');
        tools.get(r).topics.push({label:(i+1)+'.'+(j+1),title,rows});
        row(title,true);
      }
      if(dict){
        const text=line(b.text);
        check(title&&text,where+' needs a headword and definition.');
        const {address,start,end}=row(title+' '+text);
        check(end-start<=65536,where+' is too long.');
        const split=start+size(title);
        bold.push([start,split]);
        tools.get(r).entries.push({keys:[title],span:[start,split,end],listed:address});
      }else if(b.type==='table'){
        const start=pos;
        const cells=b.rows.map((values,k)=>{
          const parts=values.map(line);
          check(parts.some(Boolean),where+' contains an empty table row.');
          let at=pos;
          rows.push(row(parts.filter(Boolean).join(' ')).address);
          return {[k?'cells':'header']:parts.map(part=>{
            if(!part)return [1,[]];
            const a=at;
            at+=size(part)+1;
            return [1,[[a,at-1]]];
          })};
        });
        tables.push({span:[start,pos-2],weights:b.rows[0].map(()=>1),rows:cells});
      }else{
        check(b.text.trim(),where+' needs text.');
        for(const s of b.text.split(/\r?\n/).map(line).filter(Boolean))rows.push(row(s,b.type==='heading').address);
      }
    });
  });
  check(tools.size,'Add a dictionary entry, a study topic or a table linked to a tool.');
  const layout=cols=>({min_width:0,min_height:0,gap:10,columns:cols.map(col=>({
    weight:col.includes('reader')?4:3,rows:col.map(w=>({widget:tools.has(w)?{tool:w}:w,weight:w==='reader'?3:2}))}))});
  const cols=columns(d.layout,tools);
  const companion=cols.flat().find(w=>tools.has(w));
  const desk={name:meta.title,notebook:meta.title,start:'1.'+(d.start+1)+'.1',
    layouts:[layout(cols),layout(companion?[['reader'],[companion]]:[['reader']])]};
  const files={'manifest.json':JSON.stringify(manifest),'sections.tsv':sections.join('\n')+'\n',
    'styles.json':JSON.stringify({schema:3,bold,tables}),
    'publication.json':JSON.stringify({schema:3,word_joiners:'',lessons:1,desk,resources:[...tools.values()]})};
  check(sections.length<=100000&&size(JSON.stringify(files))<=8*1024*1024,'This edition exceeds the community upload limit.');
  return files;
}
