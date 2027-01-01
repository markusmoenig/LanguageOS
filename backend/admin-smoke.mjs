// SPDX-License-Identifier: MPL-2.0
// Run after building the site. All site requests are intercepted, including decisions.
import {chromium} from 'playwright-core';
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const doc=JSON.parse(readFileSync('../data/catalog/catalog.json'));
const manifest=doc.catalog.resources[0].meta;
const user={editor:false,publisher:false,id:'editor'};
const row={id:'fixture',manifest,edition:manifest.id,version:manifest.version,declared_at:'2025-02-01',
  contributor:'reader',digest:'a'.repeat(64),candidate_sha:'b'.repeat(64),state:'pending',
  report:'<script>throw Error()</script>',changes:'Example correction',ready:true,base_revision:14,current_revision:14};
let uploads=[],delivered=false,signedIn=true;
const browser=await chromium.launch({channel:'chrome',headless:true});
try{
  const page=await browser.newPage({viewport:{width:1350,height:970}});
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  page.setDefaultTimeout(4000);
  await page.route('**/*',route=>{
    const req=route.request(),url=new URL(req.url()),path=url.pathname;
    if(path==='/api/me')return route.fulfill(signedIn?{json:user}:{status:401,json:{error:'Sign in'}});
    if(path==='/api/catalog')return route.fulfill({json:doc});
    if(path==='/api/feedback')return route.fulfill({json:[
      {id:'2',created_at:'2026-12-25',message:'Newer feedback'},
      {id:'1',created_at:'2026-12-24',message:'Selected feedback'}
    ]});
    if(path==='/api/queue')return route.fulfill({json:uploads});
    if(path==='/api/submissions/fixture/candidate'){
      assert.equal(url.searchParams.get('sha'),row.candidate_sha);
      return route.fulfill({json:{'manifest.json':JSON.stringify(manifest)}});
    }
    if(path==='/api/submissions/fixture'){
      assert.equal(req.postDataJSON().sha,row.candidate_sha);
      row.state=req.postDataJSON().state;
      return route.fulfill({json:{}});
    }
    if(path==='/api/publish/fixture'){
      assert.equal(req.postDataJSON().sha,row.candidate_sha);
      assert.equal(row.state,'approved');
      delivered=true;row.state='published';
      return route.fulfill({json:{edition:row.edition,revision:15}});
    }
    if(!/^\/[\w.-]+$/.test(path))return route.abort();
    return route.fulfill({path:'../target/site'+(path==='/admin'||path==='/contribute'?path+'.html':path)});
  });
  await page.goto('https://example.invalid/admin');
  await page.getByText(/does not have editor access/).waitFor();
  assert.equal(await page.locator('#workspace').isVisible(),false);
  assert.equal(await page.getByText('Contact').getAttribute('href'),'mailto:markus@moenig.io');
  user.editor=user.publisher=true;
  await page.click('#refresh');
  await page.getByText('All caught up.').waitFor();
  await page.getByRole('button',{name:/Published/}).click();
  await page.getByText('View in Library').waitFor();
  await page.screenshot({path:'../target/admin.png'});
  signedIn=false;
  await page.goto('https://example.invalid/admin?test#feedback/1');
  await page.locator('#status a').waitFor();
  signedIn=true;
  await page.locator('#status a').click();
  await page.locator('#detail').getByText('Selected feedback').waitFor();
  assert.equal(new URL(page.url()).pathname,'/admin');
  const targetId='c13d4547-4b8e-47f3-8266-41541b634ff1';
  uploads=[row,{...row,id:targetId}];
  await page.goto('https://example.invalid/admin#upload/'+targetId);
  await page.locator('#detail').getByText(targetId).waitFor();
  assert.equal(await page.locator('#entries button[aria-current=true]').count(),1);
  console.log('Admin notifications selected the correct upload and feedback after sign-in.');
  uploads=[row];
  await page.click('#refresh');
  await page.getByRole('button',{name:/Inbox/}).click();
  assert.equal(await page.getByText('Approve for release').isVisible(),false);
  await page.getByText('Inspect corrected files').click();
  await page.fill('textarea','Checked this test.');
  page.once('dialog',d=>d.accept());
  await page.getByText('Approve for release').click();
  await page.getByText('Publish now').waitFor();
  assert(!delivered);
  await page.setViewportSize({width:375,height:820});
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),375);
  await page.getByText('Publish now').click();
  await page.getByText(/in revision 15/).waitFor();
  assert(delivered);
  assert.deepEqual(errors,[]);
  console.log('Admin access, inspection, approval, publication and mobile layout passed with isolated APIs.');
}finally{await browser.close();}
