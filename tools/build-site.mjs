// SPDX-License-Identifier: MPL-2.0
// Accept a saved GitHub release response or a repository name. Only public, stable
// releases with matching uploaded assets may supply links.
import { readFile, mkdir, writeFile, copyFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
const platforms = new Map([
  ['macos-arm64','macOS · Apple silicon'], ['macos-x64','macOS · Intel'],
  ['windows-x64','Windows · x64'], ['linux-x64','Linux · x64']
]);
export function render(page,release) {
  if (!release) return page;
  const tag = release.tag_name;
  if (release.draft !== false || release.prerelease !== false || !/^v?\d+\.\d+\.\d+$/.test(tag)) throw Error('Expected a stable published release');
  const base = new URL(release.html_url);
  if (!/^https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/releases\/tag\/v?\d+\.\d+\.\d+$/.test(base.href) || !base.href.endsWith('/'+tag)) throw Error('Unexpected release URL');
  const links = [];
  for (const [platform,label] of platforms) {
    const name = 'LanguageOS-'+platform+'.zip';
    const url = base.href.replace('/releases/tag/', '/releases/download/')+'/'+name;
    const asset = release.assets.find(a => a.name===name && a.state==='uploaded' && a.size>0 && a.browser_download_url===url);
    if (asset) links.push(`<a href="${url}">${label}</a>`);
  }
  if (!links.length) throw Error('No downloadable LanguageOS packages found');
  return page.replace(/<!-- releases -->[\s\S]*?<!-- \/releases -->/,`<p>Release ${tag}</p>${links.join('\n')}`);
}
async function build() {
  const input=process.argv[2];
  let release;
  if (input) release=JSON.parse(await readFile(input,'utf8'));
  else if (process.env.LOS_PUBLIC_REPOSITORY) {
    const repo=process.env.LOS_PUBLIC_REPOSITORY;
    if (!/^[\w.-]+\/[\w.-]+$/.test(repo)) throw Error('Expected owner/repository');
    const res=await fetch('https://api.github.com/repos/'+repo+'/releases/latest');
    if (!res.ok) throw Error('Release lookup failed: '+res.status);
    release=await res.json();
  }
  const signed=JSON.parse(await readFile('docs/updates/stable.json','utf8'));
  const key=await crypto.subtle.importKey('raw',await readFile('data/updates.pub'),'Ed25519',false,['verify']);
  if(!await crypto.subtle.verify('Ed25519',key,Uint8Array.from(signed.signature),Buffer.from(JSON.stringify(signed.feed))))throw Error('Invalid desktop feed signature');
  const current=signed.feed.release;
  let html=render(await readFile('docs/index.html','utf8'),release);
  if(!release && current){
    if(!/^\d+\.\d+\.\d+$/.test(current.version))throw Error('Expected a stable version');
    const links=[...platforms].map(([id,label])=>{
      if(!current.files[id])throw Error('Incomplete desktop release');
      return `<a href="/updates/v${current.version}/LanguageOS-${id}.zip">${label}</a>`;
    });
    html=html.replace(/<!-- releases -->[\s\S]*?<!-- \/releases -->/,`<p>Release v${current.version}</p>${links.join('\n')}`);
  }
  await mkdir('target/site/updates',{recursive:true});
  await copyFile('docs/updates/stable.json','target/site/updates/stable.json');
  await mkdir('target/site',{recursive:true});
  for(const name of ['contribute.html','privacy.html','site.css','site.js','library.js','_headers','book.svg'])
    await copyFile('docs/'+name,'target/site/'+name);
  for(const name of ['white-watchword','parallel','notebook-clippings','widget-references','widget-notebook','widget-script','widget-sticky','widget-parallel'])
    await copyFile('documentation/'+name+'.png','target/site/'+name+'.png');
  const {build:bundle}=await import('../backend/node_modules/esbuild/lib/main.js');
  await bundle({entryPoints:['backend/contribute.js'],bundle:true,format:'esm',platform:'browser',
    minify:true,outfile:'target/site/contribute.js'});
  await writeFile('target/site/components.json',JSON.stringify(await components()));
  await writeFile('target/site/samples.json',JSON.stringify(await samples()));
  const controls=html.split('<!-- catalog -->')[1]?.split('<!-- /catalog -->')[0];
  if(!controls)throw Error('Missing Library controls');
  const page=await readFile('docs/library.html','utf8');
  await writeFile('target/site/library.html',page.replace('<!-- controls -->',controls));
  await writeFile('target/site/index.html',html);
}
if (process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href) await build();

async function samples(){
  const read=(name,file)=>readFile('data/library/'+name+'.losbook/'+file,'utf8');
  async function selection(label,title,citation,book,prefix,count,editions){
    const rows=(await read(book,'sections.tsv')).split('\n').filter(l=>l.startsWith(prefix)).slice(0,count).map(l=>l.split('\t'));
    const translations={};
    for(const name of editions){
      const {language,translator,credit}=JSON.parse(await read(name,'manifest.json'));
      const passages=JSON.parse(await read(name,'passages.json'));
      let texts;
      if(name==='gallic-war.mcdevitte'){
        const offsets=(await read(name,'alignment.tsv')).split('\n')[0].split('\t').slice(2).map(Number);
        const chapter=Buffer.from(passages[0].text);
        texts=rows.map((_,i)=>chapter.subarray(offsets[i],offsets[i+1]).toString().trim());
      }else texts=rows.map(([address])=>passages.find(p=>p.address===address)?.text);
      if(rows.length!==count||texts.some(t=>!t||t.includes('�')))throw Error('Incomplete sample '+name);
      translations[language]={rows:texts,credit:credit?.includes(translator)?credit:[translator,credit].filter(Boolean).join(' · ')};
    }
    return {label,title,citation,rows,translations};
  }
  return Promise.all([
    selection('Caesar','De bello Gallico','Book I · 1.1–4','gallic-war','1.1.',4,['gallic-war.mcdevitte']),
    selection('Xenophon','Anabasis','Book I · 1.1–3','xen','1.1.',3,['anabasisEN']),
    selection('John','Greek New Testament','John 1:1–5','nestle','4.1.',5,['berean','luther'])
  ]);
}

// The live catalog only uses these labels for an exact match to a reviewed package.
async function components(){
  const {unzipSync}=await import('../backend/node_modules/fflate/esm/index.mjs');
  const {createHash}=await import('node:crypto');
  const {catalog}=JSON.parse(await readFile('data/catalog/catalog.json','utf8'));
  const included={};
  for(const {meta,sha256} of catalog.resources){
    if(meta.kind!=='book')continue;
    if(!/^[a-f0-9]{64}$/.test(sha256))throw Error('Invalid catalog digest');
    const zip=await readFile('data/catalog/packages/'+sha256+'.losbook.zip');
    if(createHash('sha256').update(zip).digest('hex')!==sha256)throw Error('Mismatched archive '+meta.id);
    const publication=unzipSync(zip,{filter:f=>f.name==='publication.json'})['publication.json'];
    if(publication)included[sha256]=JSON.parse(new TextDecoder().decode(publication)).resources.map(({role,title})=>({role,title}));
  }
  return included;
}
