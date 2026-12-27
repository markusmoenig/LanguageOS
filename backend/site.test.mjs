// SPDX-License-Identifier: MPL-2.0
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { render } from '../tools/build-site.mjs';
test('only uploaded assets for the current stable release become downloads',()=>{
  const page=readFileSync(new URL('../docs/index.html',import.meta.url),'utf8');
  assert.equal(render(page),page);
  const assets=['macos-arm64','macos-x64','linux-x64','windows-x64'].map(platform=>{
    const name='LanguageOS-'+platform+'.zip';
    return {name,state:'uploaded',size:500,browser_download_url:'https://github.com/example/LOS/releases/download/v1.0.0/'+name};
  });
  const release={tag_name:'v1.0.0',html_url:'https://github.com/example/LOS/releases/tag/v1.0.0',draft:false,prerelease:false,assets};
  assert.equal(render(page,release).match(/\.zip/g).length,4);
  assets[0].state='failed';
  assets[1].browser_download_url='https://example.com/foo';
  assert.equal(render(page,release).match(/\.zip/g).length,2);
  assert.throws(()=>render(page,{...release,prerelease:true}));
  assert.throws(()=>render(page,{...release,draft:true}));
});
