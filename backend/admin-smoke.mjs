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
let uploads=[],delivered=false;
const browser=await chromium.launch({channel:'chrome',headless:true});
try{
  const page=await browser.newPage({viewport:{width:1350,height:970}});
  const errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  page.setDefaultTimeout(4000);
  await page.route('**/*',route=>{
    const req=route.request(),url=new URL(req.url()),path=url.pathname;
    if(path==='/api/me')return route.fulfill({json:user});
    if(path==='/api/catalog')return route.fulfill({json:doc});
    if(path==='/api/feedback')return route.fulfill({json:[]});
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
    return route.fulfill({path:'../target/site'+(path==='/admin'?'/admin.html':path)});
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
