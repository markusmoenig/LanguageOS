// SPDX-License-Identifier: MPL-2.0
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import assert from 'node:assert/strict';
import portal from './portal.mjs';
import {origin,editionPath,sitePage} from './seo.mjs';

const file=name=>readFileSync(new URL('../'+name,import.meta.url),'utf8');
const {catalog}=JSON.parse(file('data/catalog/catalog.json'));
const html=file('docs/library.html').replace('<!-- controls -->',file('docs/index.html').split('<!-- catalog -->')[1].split('<!-- /catalog -->')[0]);
function page(path,data=catalog,method='GET'){
  return portal.fetch(new Request(origin+path,{method}),{
    ORIGIN:origin,
    PUBLIC_LIBRARY:{fetch:async url=>{
      assert.equal(url,'https://library/catalog.json');
      return Response.json({catalog:data});
    }},
    ASSETS:{fetch:async request=>new Response(request.url.endsWith('components.json')?'{}':html,
      {headers:{'Content-Type':'text/html','Content-Security-Policy':"script-src 'self'",ETag:'stale'}})}
  });
}
function structured(html){
  return JSON.parse(html.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/)[1]);
}
test('live sitemap and plain HTML cover every public edition, including translations',async()=>{
  const xml=await(await page('/sitemap.xml')).text();
  assert.doesNotMatch(xml,/admin|account=|api\/|desk=|\/updates/);
  const linked=new Set();
  for(const route of ['/library','/library?kind=dictionary','/library?kind=grammar','/library?kind=script']){
    const listing=await(await page(route)).text();
    assert.equal(structured(listing).url,origin+route);
    for(const [,url] of listing.matchAll(/href="(\/library\?edition=[^"]+)"/g))linked.add(url);
  }
  const titles=new Set();
  for(const {meta} of catalog.resources){
    const path=editionPath(meta.id);
    assert(linked.has(path));
    assert(xml.includes('<loc>'+origin+path+'</loc>'));
    const res=await page(path+'&q=ignored');
    assert.equal(res.status,200);
    assert.equal(res.headers.get('etag'),null);
    assert.equal(res.headers.get('Content-Security-Policy'),"script-src 'self' https://www.googletagmanager.com/gtag/js");
    const text=await res.text();
    assert(text.includes('rel="canonical" href="'+origin+path+'"'));
    assert(text.includes('property="og:url" content="'+origin+path+'"'));
    assert.equal(structured(text).name,meta.title);
    assert.equal((text.match(/<h1>/g)||[]).length,1);
    assert.match(text,/download=.*\.losbook\.zip/);
    assert.doesNotMatch(text,/Opening the Library/);
    titles.add(text.match(/<title>(.*?)<\/title>/)[1]);
  }
  assert.equal(titles.size,catalog.resources.length);
  assert.equal((await page('/library?edition=absent')).status,404);
  assert.equal((await page('/library?q=book')).headers.get('X-Robots-Tag'),'noindex, follow');
  assert.equal((await page('/admin')).headers.get('X-Robots-Tag'),'noindex');
  assert.equal((await page('/library',catalog,'HEAD')).body,null);
});
test('only the public reading and download pages allow the Google tag',async()=>{
  for(const path of ['/','/download','/library','/privacy','/contribute?account=login','/admin']){
    const res=await page(path);
    const allowed=['/','/download','/library'].includes(path);
    assert.equal(res.headers.get('Content-Security-Policy').includes('googletagmanager.com'),allowed);
    if(!allowed&&path!=='/privacy')assert(!file('docs/'+path.slice(1).split('?')[0]+'.html').includes('analytics.js'));
  }
});
test('newly published editions appear immediately and untrusted catalog text stays inert',async()=>{
  const title='</script><script>alert(1)</script>$& "Ω"';
  const meta={...catalog.resources[0].meta,title,id:'new.book',source:'javascript:alert(2)'};
  const latest={resources:[{...catalog.resources[0],meta,preview:title}]};
  const path=editionPath(meta.id);
  assert((await(await page('/sitemap.xml',latest)).text()).includes(path));
  const body=await(await page(path,latest)).text();
  assert.doesNotMatch(body,/<script>alert|href="javascript:/);
  assert.equal(structured(body).name,title);
  assert.match(body,/&lt;script&gt;alert/);
});
test('public static pages have a single canonical, description, preview and valid schema',()=>{
  for(const name of ['index','contribute','download','privacy']){
    const path=name==='index'?'/':'/'+name;
    const body=sitePage(file('docs/'+name+'.html'),path,'0.1.0');
    assert.equal((body.match(/rel="canonical"/g)||[]).length,1);
    assert.equal((body.match(/name="description"/g)||[]).length,1);
    assert(body.includes('property="og:url" content="'+origin+path+'"'));
    assert.match(body,/summary_large_image/);
    const data=structured(body);
    if(name==='index')assert.equal(data['@graph'][1].softwareVersion,'0.1.0');
  }
});
