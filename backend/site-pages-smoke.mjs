// SPDX-License-Identifier: MPL-2.0
// Exercise the built site through the actual portal handler, without private API access.
import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import portal from './portal.mjs';
import {origin} from './seo.mjs';

const site='../target/site';
const policy=readFileSync(site+'/_headers','utf8').match(/Content-Security-Policy: (.*)/)[1];
const mime={js:'text/javascript',html:'text/html',json:'application/json',css:'text/css',webp:'image/webp',svg:'image/svg+xml'};
const env={ORIGIN:origin,ASSETS:{fetch:async request=>{
  const url=new URL(request.url),path=url.pathname;
  assert(/^\/[\w.-]*$/.test(path));
  const file=path==='/'?'/index.html':path.includes('.')?path:path+'.html';
  return new Response(readFileSync(site+file),{headers:{
    'Content-Type':mime[file.split('.').pop()]||'application/octet-stream',
    'Content-Security-Policy':policy,'Referrer-Policy':'same-origin'
  }});
}},PUBLIC_LIBRARY:{fetch:async()=>new Response(readFileSync('../data/catalog/catalog.json'),{headers:{'Content-Type':'application/json'}})}};
const browser=await chromium.launch({channel:'chrome',headless:true});
try{
  for(const javaScriptEnabled of [false,true]){
    const page=await browser.newPage({javaScriptEnabled,viewport:{width:1360,height:960}});
    page.setDefaultTimeout(5000);
    const errors=[];
    const tags=[];
    page.on('pageerror',e=>errors.push(e.message));
    await page.route('**/*',async route=>{
      const url=route.request().url();
      if(url==='https://www.googletagmanager.com/gtag/js?id=G-REG0NW22SY'){
        tags.push(url);
        return route.fulfill({contentType:'text/javascript',body:'document.cookie="_ga=fixture; Path=/; Secure";'});
      }
      assert.equal(new URL(url).origin,origin);
      const request=new Request(url);
      const response=await portal.fetch(request,env);
      await route.fulfill({status:response.status,body:Buffer.from(await response.arrayBuffer()),headers:Object.fromEntries(response.headers)});
    });
    await page.goto(origin);
    await page.locator('#shot').evaluate(img=>img.decode());
    for(const [name,href] of [
      ['Facebook','https://www.facebook.com/profile.php?id=61597810607576'],
      ['Bluesky','https://bsky.app/profile/languageos.org']
    ]){
      for(const section of ['.hero','#community']){
        const link=page.locator(section).getByRole('link',{name,exact:true});
        assert.equal(await link.getAttribute('href'),href);
        assert(await link.isVisible());
      }
      assert(readFileSync('../README.md','utf8').includes(`[${name}](${href})`));
    }
    if(javaScriptEnabled){
      await page.waitForFunction(()=>document.cookie.includes('_ga=fixture'));
      assert.equal(tags.length,1);
      assert.equal(await page.locator('.analytics-choice').count(),0);
      assert.equal(await page.evaluate(()=>localStorage.getItem('languageos.analytics')),null);
      await page.screenshot({path:'../target/seo-home.png'});
      for(const [width,height] of [[320,700],[375,812],[940,768],[1024,768],[1366,768],[1360,960]]){
        await page.setViewportSize({width,height});
        assert.equal(await page.locator('html').evaluate(e=>e.scrollWidth),width);
        if(width>=375){
          const box=await page.locator('.social').boundingBox();
          assert(box.y+box.height<=height,`Social links below the fold at ${width}×${height}`);
        }
        if(width===375)await page.screenshot({path:'../target/social-mobile.png'});
      }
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
    if(javaScriptEnabled){
      const before=tags.length;
      const tagResponse=()=>page.waitForResponse(r=>r.url().includes('googletagmanager.com/gtag/js'));
      const libraryTag=tagResponse();
      await page.goto(origin+'/library?q=personal-search#private');
      await libraryTag;
      const config=await page.evaluate(()=>window.dataLayer.find(item=>item[0]==='set')[1]);
      assert.equal(config.page_location,origin+'/library');
      assert.equal(config.page_title,'Library');
      assert.equal(config.allow_google_signals,false);
      // Implicit page views may use the full request URL during tag startup.
      assert.equal(config.send_page_view,false);
      assert.deepEqual(await page.evaluate(()=>window.dataLayer.slice(0,5).map(a=>a[0]==='event'?a[1]:a[0])),
        ['consent','set','js','config','page_view']);
      assert.equal(await page.evaluate(()=>window.dataLayer.find(a=>a[0]==='config')[2].anonymize_ip),true);
      const downloadTag=tagResponse();
      await page.goto(origin+'/download');
      await downloadTag;
      assert.equal(tags.length,before+2);
      const builds=await page.locator('[data-desktop]').all();
      assert.equal(builds.length,5);
      await page.evaluate(()=>document.addEventListener('click',e=>e.preventDefault()));
      for(const build of builds)await build.click();
      const files=await page.evaluate(()=>window.dataLayer.filter(item=>item[1]==='file_download').map(item=>item[2].file_name));
      assert.equal(files.length,builds.length);
      assert.equal(new Set(files).size,5);
      assert(files.every(file=>/^LanguageOS-.*\.(zip|dmg)$/.test(file)));
      await page.goto(origin+'/privacy#analytics');
      const toggle=page.locator('#analytics-settings button');
      await toggle.click();
      assert.equal(await toggle.textContent(),'Turn on analytics');
      assert(!(await page.context().cookies()).some(c=>c.name==='_ga'));
      await page.goto(origin);
      await page.waitForLoadState('networkidle');
      assert.equal(tags.length,before+2,'Saved declines must prevent Google requests');
      assert.equal(await page.locator('.analytics-choice').count(),0);
      await page.goto(origin+'/privacy#analytics');
      await toggle.click();
      assert.equal(await toggle.textContent(),'Turn off analytics');
      assert.equal(tags.length,before+2,'Privacy must not start GA');
      const homeTag=tagResponse();
      await page.goto(origin);
      await homeTag;
      await page.addInitScript(()=>{
        const signal=new URLSearchParams(location.search).get('signal');
        Object.defineProperty(navigator,'doNotTrack',{value:signal==='doNotTrack'?'1':null});
        Object.defineProperty(navigator,'globalPrivacyControl',{value:signal==='globalPrivacyControl'});
      });
      for(const name of ['doNotTrack','globalPrivacyControl']){
        await page.goto(origin+'/?signal='+name);
        await page.waitForLoadState('networkidle');
        assert.equal(tags.length,before+3,name+' should prevent analytics');
      }
      console.log('Direct GA startup, private queries, download clicks, opt-out and browser signals passed');
    }
    assert.deepEqual(errors,[]);
    console.log('Desktop and mobile Library navigation passed with JavaScript',javaScriptEnabled?'enabled':'disabled');
    await page.close();
  }
}finally{await browser.close();}
