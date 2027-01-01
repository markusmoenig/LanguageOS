// SPDX-License-Identifier: MPL-2.0
import {renderNews} from '../tools/news.mjs';
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { render, macVersion } from '../tools/build-site.mjs';
test('only uploaded assets for the current stable release become downloads',()=>{
  const page=readFileSync(new URL('../docs/download.html',import.meta.url),'utf8');
  assert.equal(render(page),page);
  const assets=['macos-arm64','macos-x64','linux-x64','windows-x64'].map(platform=>{
    const name='LanguageOS-'+platform+'.zip';
    return {name,state:'uploaded',size:500,browser_download_url:'https://github.com/example/LOS/releases/download/v1.0.0/'+name};
  });
  const release={tag_name:'v1.0.0',html_url:'https://github.com/example/LOS/releases/tag/v1.0.0',draft:false,prerelease:false,assets};
  assert.equal(render(page,release).match(/LanguageOS-[a-z0-9-]+\.zip/g).length,4);
  const dmg='LanguageOS-1.0.0.dmg';
  assets.push({name:dmg,state:'uploaded',size:500,browser_download_url:'https://github.com/example/LOS/releases/download/v1.0.0/'+dmg});
  assert.equal(render(page,release).match(/<a download class="btn"/g).length,3);
  assert.match(render(page,release),/LanguageOS-1\.0\.0\.dmg/);
  assets[0].state='failed';
  assets[1].browser_download_url='https://example.com/foo';
  assert.equal(render(page,release).match(/LanguageOS-[a-z0-9-]+\.zip/g).length,2);
  assert.throws(()=>render(page,{...release,prerelease:true}));
  assert.throws(()=>render(page,{...release,draft:true}));
});

test('the Mac feed is signed by LanguageOS and matches the release channel',async()=>{
  const read=name=>readFileSync(new URL('../'+name,import.meta.url));
  const signed=read('docs/updates/mac/appcast.xml');
  const key=read('packaging/mac-update-key.base64').toString();
  assert.equal(await macVersion(signed,key),JSON.parse(read('docs/updates/stable.json')).feed.release?.version??null);
  signed[100]^=1;
  await assert.rejects(macVersion(signed,key),/signature/);
});

test('the toolbar opens a separate download page',()=>{
  for(const page of ['index','library','download','contribute','editor','privacy','admin']){
    const html=readFileSync(new URL('../docs/'+page+'.html',import.meta.url),'utf8');
    assert.match(html,/<nav[^>]*>[\s\S]*href="\/download"[^>]*>Download<\/a>/);
    assert.doesNotMatch(html,/#downloads/);
    assert.ok(html.includes('href="mailto:markus@moenig.io">Contact</a>'));
  }
});

test('homepage news links to all 40 editions in the seven-language Library update',()=>{
  const read=name=>readFileSync(new URL('../'+name,import.meta.url),'utf8');
  const html=read('docs/index.html');
  assert.match(html,/<a href="#news">News<\/a>/);
  assert.ok(html.includes('<!-- news -->'));
  const news=renderNews(JSON.parse(read('docs/news.json')));
  const dates=[...news.matchAll(/<time datetime="([^"]+)"/g)].map(m=>m[1]);
  assert.ok(dates.length>=3);
  assert.deepEqual(dates,dates.toSorted().reverse());
  const update=news.split('<article id="library-15">')[1].split('</article>')[0];
  const ids=[...update.matchAll(/href="\/library\?edition=([^"]+)"/g)].map(m=>m[1]);
  const {catalog}=JSON.parse(read('data/catalog/catalog.json'));
  const entries=new Map(catalog.resources.map(({meta})=>[meta.id,meta]));
  assert.equal(ids.length,40);
  assert.equal(new Set(ids).size,40);
  for(const id of ids)assert.ok(entries.has(id),id);
  assert.equal(new Set(ids.map(id=>entries.get(id).study_language)).size,7);
});
