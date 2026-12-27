// SPDX-License-Identifier: MPL-2.0
// Exercise the public site without writing messages, accounts or uploads.
import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
import {validate} from './intake.mjs';
const url='https://languageos.languageos-library.workers.dev';
const browser=await chromium.launch({channel:'chrome',headless:true});
try{
  const p=await browser.newPage({viewport:{width:1380,height:950}});
  const errors=[];
  p.setDefaultTimeout(9000);
  p.on('pageerror',e=>{console.warn(e.message);errors.push(e.message);});
  p.on('response',res=>{if(res.url().includes('/api/'))console.log(res.status(),new URL(res.url()).pathname);});
  await p.goto(url);
  await p.screenshot({path:'../target/portal.png'});
  await p.waitForSelector('.resource');
  assert.match(await p.innerText('.hero .eyebrow'),/free and open source/i);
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
    const response=await p.request.get(url+'/api/'+endpoint);
    console.log(endpoint,response.status());
    assert.equal(response.status(),expected);
  }
  await p.route('**/api/feedback',route=>route.fulfill({json:{sent:true}}));
  await p.fill('#message','Browser fixture');
  await p.click('#feedbackForm button');
  await p.getByText('Thank you. Your feedback reached the editors.').waitFor();
  await p.goto(url+'/contribute');
  await p.waitForSelector('#authForm');
  assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),375);
  let logged=false,submission;
  await p.route('**/api/**',route=>{
    const req=route.request(),path=new URL(req.url()).pathname;
    let json={};
    if(path.endsWith('/verify-email')){logged=true;json={status:true,user:{id:'user',emailVerified:true,name:'Reader',email:'reader@example.invalid'}};}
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
  for(const field of ['title','author','language','license','rights_holder','source','credit','evidence'])await fill(field,'Example');
  await p.setInputFiles('#txt',{name:'example.txt',mimeType:'text/plain',buffer:Buffer.from('Gallia est omnis divisa.')});
  for(const field of ['rights','human'])await p.check('[name="'+field+'"]');
  await p.click('#upload > button');await p.click('#confirm button');
  await p.getByText('Submitted for editorial review.').waitFor();
  validate(submission.files);
  assert.deepEqual(errors,[]);
  console.log('Public reading, responsive layout, access controls and simulated account/upload passed.');
}finally{await browser.close();}
