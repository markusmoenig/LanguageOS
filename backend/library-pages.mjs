// SPDX-License-Identifier: MPL-2.0
// Only the public Library binding supplies edition data. No submission or session reads.
import languages from '../data/languages.json' with {type:'json'};
import {escapeHTML as esc,editionPath,metadata,origin,pages} from './seo.mjs';

const types={book:'Book',dictionary:'Dictionary',grammar:'Grammar',translation:'Translation',script:'Script guide'};
const sections={
  book:['Books and translations','Explore original texts and parallel translations. Preview an edition, check its source and download it for offline reading.'],
  dictionary:['Dictionaries','Browse dictionaries by study language and the language of the definitions. Download a dictionary to use with your own texts in LanguageOS.'],
  script:['Script guides','Explore alphabets, letter names and sign lists alongside the books and courses that include them.'],
  grammar:['Grammars','Explore grammar references by language. Check the edition, source and license, then download a grammar to keep beside the text you are reading.']
};
const name=id=>languages[id]?.[0]||id;
const output=m=>m.translation_language||m.explanation_language;
const direction=m=>[name(m.study_language),name(output(m))].filter(Boolean).join(' → ');
const belongs=(parent,tr)=>parent.kind==='book'&&tr.kind==='translation'&&tr.work===parent.work&&
  (!tr.translated_from||parent.id===tr.translated_from);
const categoryPath=kind=>kind==='book'?'/library':'/library?kind='+kind;
const label=m=>[name(output(m)),m.title,m.translator].filter(Boolean).join(' · ');
const link=(m,cls='',title=m.title)=>'<a class="'+cls+'" href="'+esc(editionPath(m.id))+'">'+esc(title)+'</a>';
const shorten=(text,limit)=>Array.from(text).length<=limit?text:Array.from(text).slice(0,limit-1).join('').trimEnd()+'…';

export function sitemap(resources){
  const urls=[...pages,...['dictionary','grammar','script'].filter(k=>resources.some(r=>r.meta.kind===k)).map(categoryPath),
    ...resources.map(({meta})=>editionPath(meta.id))];
  return '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'+
    urls.map(path=>'  <url><loc>'+esc(origin+path)+'</loc></url>').join('\n')+'\n</urlset>';
}

function edition(item,all,tools,back){
  const {meta:m,preview,sha256,bytes}=item;
  const path=editionPath(m.id);
  const kind=types[m.kind];
  const language=direction(m);
  const title=[shorten(m.title,85),shorten(m.author,45),language+' '+kind,'LanguageOS'].join(' | ');
  const byline=[m.author,m.translator&&'Translated by '+m.translator].filter(Boolean).join(' · ');
  const description=shorten([m.title+' by '+byline+'.',language+' '+kind.toLowerCase()+'.',
    m.description||m.edition,'Preview the text and download the free edition for LanguageOS.'].filter(Boolean).join(' '),165);
  const schema={
    '@type':m.kind==='book'||m.kind==='translation'?'Book':'CreativeWork',
    name:m.title,author:m.author,description,identifier:m.id,url:origin+path,
    inLanguage:output(m)||m.study_language,license:m.license,isAccessibleForFree:true,
    ...(m.translator?{translator:m.translator}:{}),
    ...(m.edition&&['book','translation'].includes(m.kind)?{bookEdition:m.edition}:{}),
    isPartOf:{'@type':'CollectionPage',url:origin+'/library',name:'LanguageOS Library'}
  };
  const related=all.filter(({meta})=>belongs(m,meta)||belongs(meta,m));
  const info=[['Edition',m.edition],['Editor',m.editor],['Publisher',m.publisher],['Date',m.date],
    ['Reference',m.citation],['License',m.license],['Source license',m.source_license],['Rights holder',m.rights_holder],
    ['Credit',m.credit],['Package version',m.version],['Edition ID',m.id]];
  const paragraphs=['<h3>'+esc(byline)+'</h3>'];
  if(m.description)paragraphs.push('<p>'+esc(m.description)+'</p>');
  if(preview)paragraphs.push('<div class="eyebrow">Preview</div><blockquote dir="auto">'+esc(preview)+'</blockquote>');
  if(tools.length)paragraphs.push('<h3>Included in this course</h3><ul>'+tools.map(t=>
    '<li>'+esc(t.title)+(t.role==='script'?' · Script window':'')+'</li>').join('')+'</ul>');
  if(related.length)paragraphs.push('<h3>'+(m.kind==='translation'?'Original text':'Translations')+'</h3>'+
    related.map(({meta})=>link(meta,'related',label(meta))).join(''));
  if(m.parts?.length>1)paragraphs.push('<details><summary>Contents · '+m.parts.length+' parts</summary><p>'+
    esc(m.parts.map(p=>p.label).join(' · '))+'</p></details>');
  const size=new Intl.NumberFormat('en',{maximumFractionDigits:1}).format(bytes<1e6?bytes/1000:bytes/1e6)+(bytes<1e6?' KB':' MB');
  const source=/^https:\/\//i.test(m.source)?'<a href="'+esc(m.source)+'">View original source ↗</a>':esc(m.source||'');
  const body='<article id="edition"><a class="back" href="'+esc(back)+'">← Browse Library</a>'+
    '<div class="eyebrow">'+esc(kind+' · '+language)+'</div><h1>'+esc(m.title)+'</h1>'+
    '<div class="edition-layout"><section>'+paragraphs.join('')+
    '<div class="actions"><a class="btn" download="'+esc(m.id)+'.losbook.zip" href="/packages/'+esc(sha256)+'.losbook.zip">Download package · '+size+'</a>'+
    '<button class="outline" id="copy-edition" hidden>Copy edition link</button></div>'+
    '<p class="hint">To install in LanguageOS, open the desktop Library and search for this title. The ZIP contains the edition files for offline use.</p></section>'+
    '<aside><h3>About this edition</h3><dl>'+info.filter(([,v])=>v).map(([k,v])=>'<dt>'+k+'</dt><dd>'+esc(v)+'</dd>').join('')+
    '</dl><p>'+source+'</p></aside></div></article>';
  return {head:metadata(path,title,description,schema),body};
}

function listing(all,kind,components){
  const items=all.filter(r=>r.meta.kind===kind||
    (kind==='script'&&(components[r.sha256]||[]).some(t=>t.role==='script')));
  const translations=all.filter(r=>r.meta.kind==='translation');
  const languages=[...new Set(items.map(r=>name(r.meta.study_language)))];
  const [heading,summary]=sections[kind];
  const title=(languages.length===2?languages.join(' and ')+' ':'')+heading+' | LanguageOS Library';
  const path=categoryPath(kind);
  const links=items.map(({meta:m,sha256})=>{
    const tools=components[sha256]||[];
    const extra=tools.length?'<small class="tools-included">'+(tools.some(t=>t.role==='script')?'Course with script window':'Structured course')+'</small>':'';
    return '<article class="resource"><div>'+link(m)+'<small>'+esc(m.author)+'</small>'+extra+
      '</div><span>'+esc(direction(m))+'</span><small>'+esc(m.license)+'</small>'+
      translations.filter(t=>belongs(m,t.meta)).map(t=>link(t.meta,'trans',label(t.meta))).join('')+'</article>';
  }).join('');
  const head=metadata(path,title,summary,{'@type':'CollectionPage',url:origin+path,name:title,description:summary,
    mainEntity:{'@type':'ItemList',itemListElement:items.map(({meta},i)=>({
      '@type':'ListItem',position:i+1,name:meta.title,url:origin+editionPath(meta.id)
    }))}});
  return {head,links};
}

export async function libraryPage(request,env,url){
  const xml=url.pathname==='/sitemap.xml';
  const headOnly=request.method==='HEAD';
  const [result,asset,tools]=await Promise.all([
    env.PUBLIC_LIBRARY.fetch('https://library/catalog.json'),
    !xml&&env.ASSETS.fetch(new Request(origin+'/library')),
    !xml&&env.ASSETS.fetch(new Request(origin+'/components.json'))
  ]);
  if(!result.ok||(!xml&&!asset.ok))throw Error('Public catalog unavailable');
  const {catalog:{resources}}=await result.json();
  if(xml)return new Response(headOnly?null:sitemap(resources),{headers:{
    'Content-Type':'application/xml; charset=utf-8','Cache-Control':'public, max-age=300'
  }});
  const components=tools.ok?await tools.json():{};
  const headers=new Headers(asset.headers);
  for(const h of ['content-length','content-encoding','etag','last-modified','accept-ranges'])headers.delete(h);
  headers.set('Cache-Control','public, max-age=0, must-revalidate');
  const params=url.searchParams;
  let page=await asset.text(),status=200;
  if(params.has('edition')){
    const item=resources.find(r=>r.meta.id===params.get('edition'));
    const back=new URLSearchParams();
    for(const key of ['kind','study','output','q'])if(params.get(key))back.set(key,params.get(key));
    const {head,body}=item?edition(item,resources,components[item.sha256]||[],'/library'+(back.size?'?'+back:'')):{
      head:'<title>Edition unavailable | LanguageOS</title>',
      body:'<article id="edition"><h1>Edition unavailable</h1><p>This edition is not in the public catalog. <a href="/library">Browse the Library</a></p></article>'
    };
    if(!item){status=404;headers.set('X-Robots-Tag','noindex');}
    page=page.replace(/<!-- metadata -->[\s\S]*?<!-- \/metadata -->/,()=>head)
      .replace(/<section id="catalog">[\s\S]*?<\/section>/,()=>body);
  }else{
    const kind=['dictionary','grammar','script'].includes(params.get('kind'))?params.get('kind'):'book';
    const {head,links}=listing(resources,kind,components);
    page=page.replace(/<!-- metadata -->[\s\S]*?<!-- \/metadata -->/,()=>head)
      .replace('Opening the Library…',()=>links);
    if(['study','output','q'].some(k=>params.has(k)))headers.set('X-Robots-Tag','noindex, follow');
  }
  return new Response(headOnly?null:page,{status,headers});
}
