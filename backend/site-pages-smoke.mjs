// SPDX-License-Identifier: MPL-2.0
// Exercise the built site through the actual portal handler, without private API access.
import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import portal from './portal.mjs';
import {origin} from './seo.mjs';

const site='../target/site';
const mime={js:'text/javascript',html:'text/html',json:'application/json',css:'text/css',webp:'image/webp',svg:'image/svg+xml'};
const env={ORIGIN:origin,ASSETS:{fetch:async request=>{
  const url=new URL(request.url),path=url.pathname;
  assert(/^\/[\w.-]*$/.test(path));
  const file=path==='/'?'/index.html':path.includes('.')?path:path+'.html';
  return new Response(readFileSync(site+file),{headers:{
    'Content-Type':mime[file.split('.').pop()]||'application/octet-stream',
    'Content-Security-Policy':"default-src 'self'; script-src 'self'; style-src 'self'"
  }});
}},PUBLIC_LIBRARY:{fetch:async()=>new Response(readFileSync('../data/catalog/catalog.json'),{headers:{'Content-Type':'application/json'}})}};
const browser=await chromium.launch({channel:'chrome',headless:true});
try{
  for(const javaScriptEnabled of [false,true]){
    const page=await browser.newPage({javaScriptEnabled,viewport:{width:1360,height:960}});
    page.setDefaultTimeout(5000);
    const errors=[];
    page.on('pageerror',e=>errors.push(e.message));
    await page.route('**/*',async route=>{
      const url=route.request().url();
      assert.equal(new URL(url).origin,origin);
      const response=await portal.fetch(new Request(url),env);
      await route.fulfill({status:response.status,body:Buffer.from(await response.arrayBuffer()),headers:Object.fromEntries(response.headers)});
    });
    await page.goto(origin);
    await page.locator('#shot').evaluate(img=>img.decode());
    if(javaScriptEnabled){
      await page.screenshot({path:'../target/seo-home.png'});
      await page.click('#scenes button:nth-child(2)');
      await page.locator('#shot').evaluate(img=>img.decode());
    }
    await page.goto(origin+'/library?kind=dictionary');
    await page.locator('.resource a').filter({hasText:'Whitaker'}).first().click();
    await page.waitForSelector('#edition a[download]');
    await page.goto(origin+'/library');
    await page.locator('.resource a').filter({hasText:'First Greek Book'}).first().click();
    await page.waitForSelector('#edition ul');
    await page.setViewportSize({width:375,height:812});
    assert.equal(await page.locator('html').evaluate(e=>e.scrollWidth),375);
    await page.click('#edition .back');
    await page.locator('.trans').filter({hasText:'War in Gaul'}).first().click();
    await page.waitForSelector('#edition blockquote');
    assert.match(await page.title(),/War in Gaul/);
    assert.equal(await page.locator('#copy-edition').isVisible(),javaScriptEnabled);
    assert.deepEqual(errors,[]);
    console.log('Desktop and mobile Library navigation passed with JavaScript',javaScriptEnabled?'enabled':'disabled');
    await page.close();
  }
}finally{await browser.close();}
