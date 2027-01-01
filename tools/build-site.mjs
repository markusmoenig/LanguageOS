// SPDX-License-Identifier: MPL-2.0
// Accept a saved GitHub release response or a repository name. Only public, stable
// releases with matching uploaded assets may supply links.
import { readFile, mkdir, writeFile, copyFile } from 'node:fs/promises';
import {renderNews} from './news.mjs';
import {sitePage} from '../backend/seo.mjs';
import {screenshots} from '../backend/screenshots.mjs';
import { pathToFileURL } from 'node:url';
const platforms = new Map([
  ['macos-arm64','Apple silicon ZIP'], ['macos-x64','Intel ZIP'],
  ['windows-x64','Windows ZIP'], ['linux-x64','Linux ZIP']
]);
function releasePage(page,tag,links){
  if(!links.size)throw Error('No downloadable LanguageOS packages found');
  page=page.replace(/<!-- status -->.*?<!-- \/status -->/,`Free desktop preview · ${tag}`)
    .replace('class="btn" href="https://github.com/', 'class="outline" href="https://github.com/');
  const portable=[];
  for(const [platform,url] of links){
    const label=platform==='mac'?'Universal DMG':platforms.get(platform);
    if(platform.startsWith('macos-')){
      portable.push(`<a download href="${url}" data-desktop="${platform}">${label}</a>`);
    }else{
      page=page.replace(`<!-- ${platform} -->`,`<a download class="btn" href="${url}" data-desktop="${platform}">${label} · ${tag}</a>`);
    }
  }
  return page.replace('<!-- portable -->',portable.length?`<p class="mac-options">Standalone Mac builds · ${portable.join(' · ')}</p>`:'');
}

export async function macVersion(bytes,publicKey){
  // Sparkle signs the XML bytes before its trailing signature comment.
  const end=bytes.lastIndexOf('<!-- sparkle-signatures:');
  const signature=/^<!-- sparkle-signatures:\nedSignature: ([A-Za-z0-9+/=]+)\nlength: (\d+)\n-->\s*$/.exec(bytes.subarray(end).toString());
  const key=await crypto.subtle.importKey('raw',Buffer.from(publicKey.trim(),'base64'),'Ed25519',false,['verify']);
  if(!signature||Number(signature[2])!==end||
     !await crypto.subtle.verify('Ed25519',key,Buffer.from(signature[1],'base64'),bytes.subarray(0,end)))
    throw Error('Invalid Mac feed signature');
  const xml=bytes.subarray(0,end).toString();
  if(!xml.includes('<sparkle:bundleIdentifier>org.languageos.desk</sparkle:bundleIdentifier>'))throw Error('Wrong Mac app');
  if(!xml.includes('<item>'))return null;
  const version=xml.match(/<sparkle:version>(\d+\.\d+\.\d+)<\/sparkle:version>/)?.[1];
  if(!version||!xml.includes(`url="https://languageos.org/updates/mac/LanguageOS-${version}.dmg"`))throw Error('Wrong Mac download');
  return version;
}

export function render(page,release) {
  if (!release) return page;
  const tag = release.tag_name;
  if (release.draft !== false || release.prerelease !== false || !/^v?\d+\.\d+\.\d+$/.test(tag)) throw Error('Expected a stable published release');
  const base = new URL(release.html_url);
  if (!/^https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/releases\/tag\/v?\d+\.\d+\.\d+$/.test(base.href) || !base.href.endsWith('/'+tag)) throw Error('Unexpected release URL');
  const links = new Map();
  function add(name,id){
    const url=base.href.replace('/releases/tag/', '/releases/download/')+'/'+name;
    const asset=release.assets.find(a=>a.name===name && a.state==='uploaded' && a.size>0 && a.browser_download_url===url);
    if(asset)links.set(id,url);
  }
  add('LanguageOS-'+tag.replace(/^v/,'')+'.dmg','mac');
  for(const platform of platforms.keys())add('LanguageOS-'+platform+'.zip',platform);
  return releasePage(page,tag,links);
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
  let html=await readFile('docs/index.html','utf8');
  let downloads=render(await readFile('docs/download.html','utf8'),release);
  const appcast=await readFile('docs/updates/mac/appcast.xml');
  const mac=await macVersion(appcast,await readFile('packaging/mac-update-key.base64','utf8'));
  if(!release && mac!==(current?.version??null))throw Error('Mac and portable releases must match');
  if(!release && current){
    if(!/^\d+\.\d+\.\d+$/.test(current.version))throw Error('Expected a stable version');
    const links=new Map([['mac',`/updates/mac/LanguageOS-${mac}.dmg`]]);
    for(const id of platforms.keys()){
      if(!current.files[id])throw Error('Incomplete desktop release');
      links.set(id,`/updates/v${current.version}/LanguageOS-${id}.zip`);
    }
    downloads=releasePage(downloads,'v'+current.version,links);
  }
  const desktop=downloads.split('<!-- desktop start -->')[1]?.split('<!-- desktop end -->')[0];
  if(!desktop)throw Error('Missing desktop download section');
  html=html.replace('<!-- desktop downloads -->',desktop);
  await mkdir('target/site/updates/mac',{recursive:true});
  await writeFile('target/site/updates/mac/appcast.xml',appcast);
  const version=release?.tag_name.replace(/^v/,'')??current?.version;
  await writeFile('target/site/download.html',sitePage(downloads,'/download',version));
  await copyFile('docs/updates/stable.json','target/site/updates/stable.json');
  await copyFile('data/languages.json','target/site/languages.json');
  for(const name of ['admin.html','admin.js','admin.css','editor.css','account.js','analytics.js','languages.js','robots.txt','site.css','site.js','library.js','_headers','book.svg'])
    await copyFile('docs/'+name,'target/site/'+name);
  for(const page of ['contribute','editor','privacy']){
    const source=await readFile('docs/'+page+'.html','utf8');
    await writeFile('target/site/'+page+'.html',sitePage(source,'/'+page));
  }
  const news=await readFile('docs/news.json','utf8');
  html=html.replace('<!-- news -->',()=>renderNews(JSON.parse(news)));
  await writeFile('target/site/news.json',news);
  html=await screenshots(html);
  const {build:bundle}=await import('../backend/node_modules/esbuild/lib/main.js');
  await bundle({entryPoints:['backend/contribute.js','backend/editor.js'],bundle:true,format:'esm',platform:'browser',
    minify:true,outdir:'target/site'});
  await writeFile('target/site/components.json',JSON.stringify(await components()));
  await writeFile('target/site/samples.json',JSON.stringify(await samples()));
  const controls=html.split('<!-- catalog -->')[1]?.split('<!-- /catalog -->')[0];
  if(!controls)throw Error('Missing Library controls');
  const page=await readFile('docs/library.html','utf8');
  await writeFile('target/site/library.html',page.replace('<!-- controls -->',controls));
  await writeFile('target/site/index.html',sitePage(html,'/',version));
}
if (process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href) await build();

async function samples(){
  const read=(name,file)=>readFile('data/library/'+name+'.losbook/'+file,'utf8');
  async function selection(label,title,citation,book,prefix,count,editions){
    const rows=(await read(book,'sections.tsv')).split('\n').filter(l=>l.startsWith(prefix)).slice(0,count).map(l=>l.split('\t'));
    const translations={};
    for(const name of editions){
      const {translation_language,translator,credit}=JSON.parse(await read(name,'manifest.json'));
      const passages=JSON.parse(await read(name,'passages.json'));
      let texts;
      if(name==='gallic-war.mcdevitte'){
        const offsets=(await read(name,'alignment.tsv')).split('\n')[0].split('\t').slice(2).map(Number);
        const chapter=Buffer.from(passages[0].text);
        texts=rows.map((_,i)=>chapter.subarray(offsets[i],offsets[i+1]).toString().trim());
      }else texts=rows.map(([address])=>passages.find(p=>p.address===address)?.text);
      if(rows.length!==count||texts.some(t=>!t||t.includes('�')))throw Error('Incomplete sample '+name);
      translations[new Intl.DisplayNames("en",{type:"language"}).of(translation_language)]={rows:texts,credit:credit?.includes(translator)?credit:[translator,credit].filter(Boolean).join(' · ')};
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
