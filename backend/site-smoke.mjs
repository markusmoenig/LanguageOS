// SPDX-License-Identifier: MPL-2.0
// Exercise the public site without writing messages, accounts or uploads.
import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
import {validate} from './intake.mjs';
const url='https://languageos.org';
const browser=await chromium.launch({channel:'chrome',headless:true});
try{
  const p=await browser.newPage({viewport:{width:1380,height:950}});
  const errors=[];
  // Verify direct startup without adding test traffic to GA.
  const tags=[];
  await p.route('https://www.googletagmanager.com/**',route=>{
    tags.push(route.request().url());
    return route.fulfill({contentType:'text/javascript',body:''});
  });
  p.setDefaultTimeout(9000);
  p.on('pageerror',e=>{console.warn(e.message);errors.push(e.message);});
  p.on('response',res=>{if(res.url().includes('/api/'))console.log(res.status(),new URL(res.url()).pathname);});
  await p.goto(url);
  await p.waitForLoadState('networkidle');
  assert.deepEqual(tags,['https://www.googletagmanager.com/gtag/js?id=G-REG0NW22SY']);
  assert.equal(await p.locator('.analytics-choice').count(),0);
  await p.screenshot({path:'../target/portal.png'});
  await p.waitForSelector('.resource');
  assert.match(await p.innerText('.hero .eyebrow'),/free and open source/i);
  await p.locator('#features').scrollIntoViewIfNeeded();
  for(const button of await p.locator('#features .zoom').all()){
    await button.click();
    await p.locator('#viewer img').evaluate(image=>image.decode());
    await p.click('#viewer button');
  }
  await p.locator('#features').screenshot({path:'../target/features.png'});
  assert.deepEqual(await p.locator('#platforms .platforms h3').allTextContents(),['macOS','Windows','Linux']);
  const devices=await p.locator('#platforms .devices small').allTextContents();
  assert.match(devices.join(' '),/iPad and Android tablets.*Free versions are planned for 1\.0\..*E-ink/s);
  const desktopInfo=await p.innerText('#platforms .platforms');
  await p.locator('#platforms').screenshot({path:'../target/platforms.png'});
  const feedback=await p.locator('#feedback').boundingBox(), platforms=await p.locator('#platforms').boundingBox();
  assert.ok(feedback.y>=platforms.y+platforms.height);
  await p.click('nav a[href="/download"]');
  assert.equal(new URL(p.url()).pathname,'/download');
  await p.waitForSelector('#downloads a[href$="main.zip"]');
  assert.equal(await p.innerText('#downloads .platforms'),desktopInfo);
  assert.deepEqual(await p.locator('#downloads .devices small').allTextContents(),devices);
  await p.screenshot({path:'../target/download.png'});
  await p.setViewportSize({width:375,height:810});
  assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),375);
  await p.screenshot({path:'../target/download-mobile.png'});
  await p.setViewportSize({width:1380,height:950});
  await p.click('nav a[href="/library"]');
  // The server renders books before the catalog enables the other tabs.
  await p.waitForSelector('#filters:enabled');
  const library=await p.evaluate(async()=> (await (await fetch('/api/catalog')).json()).catalog.resources);
  const ids=new Set();
  for(const tab of await p.locator('#kinds button:visible').all()){
    await tab.click();
    for(const href of await p.locator('#shelf a').evaluateAll(links=>links.map(a=>a.href)))ids.add(new URL(href).searchParams.get('edition'));
  }
  assert.deepEqual(ids,new Set(library.map(r=>r.meta.id)));
  await p.click('[data-kind=script]');
  await p.locator('.resource a').filter({hasText:'First Greek Book'}).click();
  await p.waitForSelector('#edition ul');
  assert.match(await p.innerText('#edition ul'),/Alphabet · Script window/);
  await p.click('#edition .back');
  await p.waitForSelector('.resource');
  await p.click('[data-kind=book]');
  await p.fill('#search','Caesar');
  await p.fill('#study','Latin');
  await p.fill('#output','English');
  await p.locator('#library').screenshot({path:'../target/web-library.png'});
  await p.locator('.trans').filter({hasText:'War in Gaul'}).first().click();
  await p.waitForSelector('#edition a[download]');
  assert.match(await p.innerText('#edition blockquote'),/Gaul/);
  const item=library.find(r=>r.meta.id===new URL(p.url()).searchParams.get('edition'));
  const archive=await p.evaluate(async()=>{
    const response=await fetch(document.querySelector('#edition a[download]').href);
    const bytes=await response.arrayBuffer();
    const hash=await crypto.subtle.digest('SHA-256',bytes);
    return Array.from(new Uint8Array(hash),n=>n.toString(16).padStart(2,'0')).join('');
  });
  assert.equal(archive,item.sha256);
  await p.locator('#library').screenshot({path:'../target/web-edition.png'});
  await p.setViewportSize({width:375,height:810});
  const checkWidth=async()=>assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),375);
  await checkWidth();
  await p.click('#edition .back');
  await p.waitForSelector('#search:enabled');
  assert.equal(await p.inputValue('#search'),'Caesar');
  await p.click('#reset');
  await p.click('[data-kind=dictionary]');
  await p.fill('#output','German');
  await checkWidth();
  await p.locator('.resource a').first().click();
  await p.waitForSelector('#edition a[download]');
  await checkWidth();
  await p.goto(url);
  await p.waitForSelector('.resource');
  await p.locator('#features').screenshot({path:'../target/features-mobile.png'});
  await checkWidth();
  await p.setViewportSize({width:1380,height:950});
  await p.click('nav a[href="#community"]');
  await p.locator('#community').screenshot({path:'../target/community.png'});
  assert.equal(await p.locator('#community a[href="/contribute"]').count(),1);
  assert.equal(await p.locator('#community a[href="#feedback"]').count(),1);
  assert.equal(await p.locator('#community a[href*="github.com/markusmoenig/LanguageOS"]').count(),1);
  await p.click('#works button:nth-child(3)');
  await p.selectOption('#translation','German');
  await p.click('#verses button:nth-child(2)');
  await p.click('#save');
  await p.reload();
  await p.click('#notes summary');await p.click('#notes button');
  await p.click('#scenes button:nth-child(2)');
  await p.click('#enlarge');
  await p.click('#viewer button');
  await p.setViewportSize({width:375,height:810});
  await p.evaluate(()=>window.scrollTo(0,0));
  await p.screenshot({path:'../target/mobile.png'});
  assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),375);
  for(const [endpoint,expected] of [['auth/get-session',200],['queue',401],['submissions',401]]){
    const status=await p.evaluate(async path=>(await fetch('/api/'+path)).status,endpoint);
    assert.equal(status,expected);
  }
  await p.route('**/api/feedback',route=>route.fulfill({json:{sent:true}}));
  await p.fill('#message','Browser fixture');
  await p.click('#feedbackForm button');
  await p.getByText('Thank you. Your feedback reached the editors.').waitFor();
  await p.click('.account summary');
  await p.click('.account a[href*="account=login"]');
  await p.goto(url+'/contribute?desk=login');
  await p.waitForSelector('#authForm');
  assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),375);
  let logged=false,submission,connected;
  await p.route('**/api/**',route=>{
    const req=route.request(),path=new URL(req.url()).pathname;
    let json={};
    if(path.endsWith('/verify-email')){logged=true;json={status:true,user:{id:'user',emailVerified:true,name:'Reader',email:'reader@example.invalid'}};}
    if(path==='/api/connect')connected=req.postDataJSON();
    if(path==='/api/me'&&logged)json={name:'Reader',id:'user',email:'reader@example.invalid',editor:false};
    if(path==='/api/submissions'&&req.method()==='GET')json=[];
    if(path==='/api/submissions'&&req.method()==='POST')submission=req.postDataJSON();
    return route.fulfill({json});
  });
  await p.click('#switch');
  const fill=(field,value)=>p.fill('[name="'+field+'"]',value);
  await fill('email','reader@example.invalid');await fill('name','Reader');await fill('password','only-a-fixture');
  await p.click('#proceed');
  await fill('otp','123456');await p.click('#proceed');
  await p.waitForSelector('#upload').catch(async e=>{console.log('Form status',await p.textContent('#status'));throw e;});
  await fill('deskCode','123456ABcd');
  await p.click('#pair button');
  await p.getByText('Desk connected. Return to LanguageOS.').waitFor();
  assert.equal(connected.code,'123456ABCD');
  await p.fill('#textLanguage','日本語');await p.fill('#explanationLanguage','Español');
  for(const field of ['title','author','license','rights_holder','source','credit','evidence'])await fill(field,'Example');
  await p.setInputFiles('#txt',{name:'example.txt',mimeType:'text/plain',buffer:Buffer.from('Gallia est omnis divisa.')});
  for(const field of ['rights','human'])await p.check('[name="'+field+'"]');
  await p.click('#upload > button');await p.click('#confirm button');
  await p.getByText('Submitted for editorial review.').waitFor();
  const meta=validate(submission.files).meta;assert.equal(meta.study_language,'ja');assert.equal(meta.explanation_language,'es');
  assert.deepEqual(errors,[]);
  console.log('Public reading, responsive layout, access controls and simulated account/upload passed.');
}finally{await browser.close();}
