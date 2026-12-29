// SPDX-License-Identifier: MPL-2.0
import {libraryPage} from './library-pages.mjs';
import {release} from './release.mjs';
import {neon} from '@neondatabase/serverless';
import {handleAuthRequest,NEON_AUTH_SESSION_COOKIE_NAME,parseCookieValue} from '@neon/auth/server';
import {Problem,parse,requireThat,submit,digest,limit} from './intake.mjs';

const actions = new Set(['sign-in/email','sign-up/email','sign-out','email-otp/send-verification-otp',
  'email-otp/verify-email','email-otp/reset-password','email-otp/request-password-reset','forget-password/email-otp']);
const json = value => Response.json(value,{headers:{'Cache-Control':'private, no-store','X-Content-Type-Options':'nosniff'}});
async function read(request,max){
  requireThat(request.headers.get('content-type')?.split(';')[0]==='application/json','Use JSON.',415);
  requireThat(Number(request.headers.get('content-length')||0)<=max,'Upload is too large.',413);
  let size=0;
  const chunks=[];
  for await(const chunk of request.body??[]){
    size+=chunk.byteLength;
    requireThat(size<=max,'Upload is too large.',413);
    chunks.push(chunk);
  }
  const obj=parse(Buffer.concat(chunks).toString('utf8'));
  requireThat(obj && typeof obj==='object' && !Array.isArray(obj),'Expected a form.');
  return obj;
}

async function session(request,env){
  const token=parseCookieValue(request.headers.get('cookie')||'',NEON_AUTH_SESSION_COOKIE_NAME);
  if(!token) return null;
  // Look up the live session on each private request. Browser-supplied identity fields are never used.
  const check=new Request(env.ORIGIN+'/api/auth/get-session',{headers:{cookie:NEON_AUTH_SESSION_COOKIE_NAME+'='+token}});
  const response=await handleAuthRequest(env.AUTH_URL,check,'get-session');
  if(response.status===401) return null;
  requireThat(response.ok,'Login service unavailable.',503);
  const current=await response.json();
  return current?.session && current.user?.emailVerified===true && current.user.id===current.session.userId ? current.user : null;
}

async function auth(request,env,path){
  const permitted=request.method==='GET'?path==='get-session'||path==='token':actions.has(path);
  requireThat(permitted,'Unknown account operation.',404);
  if(request.method==='POST'){
    const data=await read(request,16384);
    request=new Request(env.ORIGIN+'/api/auth/'+path,{method:'POST',body:JSON.stringify(data),
      headers:{'Content-Type':'application/json',Origin:env.ORIGIN,Cookie:request.headers.get('cookie')||''}});
  }
  const response=await handleAuthRequest(env.AUTH_URL,request,path);
  const headers=new Headers({'Cache-Control':'private, no-store','Content-Type':'application/json','X-Content-Type-Options':'nosniff'});
  for(const value of response.headers.getSetCookie()){
    // Scope the managed session to this host, including in browsers that block third-party cookies.
    if(value.startsWith('__Secure-neon-auth.')) headers.append('Set-Cookie',value.replace(/;\s*Domain=[^;]+/ig,'').replace(/;\s*Path=[^;]+/ig,'')+'; Path=/; Secure; HttpOnly; SameSite=Lax');
  }
  return new Response(response.body,{status:response.status,headers});
}

export async function api(request,env,connect=neon,identify=session){
  const url=new URL(request.url);
  const post=request.method==='POST';
  requireThat(post || request.method==='GET','Unknown method.',405);
  requireThat(url.origin===env.ORIGIN && (!post || request.headers.get('origin')===env.ORIGIN)
    && !['cross-site','same-site'].includes(request.headers.get('sec-fetch-site')),'Open the form on LanguageOS.',403);
  const route=url.pathname.slice(5);
  if(route==='analytics-policy'){
    requireThat(!post,'Unknown method.',405);
    // Use only Cloudflare's request metadata. Expose the decision, never the
    // country, and keep it out of shared caches and the public HTML.
    const off=request.headers.get('Sec-GPC')==='1'||request.headers.get('DNT')==='1';
    return json({mode:off?'off':request.cf?.country==='US'?'opt-out':'opt-in'});
  }
  if(post){
    const limiter=route==='feedback'?env.FEEDBACK_LIMIT:env.WRITE_LIMIT;
    const {success}=await limiter.limit({key:request.headers.get('cf-connecting-ip')||'local'});
    requireThat(success,'Please wait a minute before trying again.',429);
  }
  if(route.startsWith('auth/')) return auth(request,env,route.slice(5));
  if(route==='catalog'&&!post) return env.PUBLIC_LIBRARY.fetch('https://library/catalog.json');
  const sql=connect(env.PORTAL_DATABASE);
  if(route==='feedback' && post){
    const {message,website}=await read(request,10000);
    requireThat(!website && typeof message==='string' && message.trim().length>=5 && message.length<=1800,'Please write 5–1,800 characters.');
    await sql`INSERT INTO community.feedback(message) VALUES(${message.trim()})`;
    return json({sent:true});
  }
  // A Desk credential is deliberately not a web session. Its only write is intake.
  if(route.startsWith('desk/')){
    const auth=request.headers.get('authorization')||'';
    requireThat(/^Bearer [a-f0-9]{64}$/.test(auth),'Invalid Desk credential.',401);
    const token=digest(auth.slice(7));
    if(post && route==='desk/start'){
      const code=crypto.randomUUID().replaceAll('-','').slice(0,10).toUpperCase();
      await sql`DELETE FROM community.desks WHERE expires_at<=now()`;
      await sql`INSERT INTO community.desks(token,code) VALUES (${token},${code})`;
      return json({code});
    }
    if(post && route==='desk/sign-out'){
      await sql`DELETE FROM community.desks WHERE token=${token}`;
      return json({ok:true});
    }
    const [desk]=await sql`SELECT contributor,display_name FROM community.desks WHERE token=${token} AND expires_at>now()`;
    requireThat(desk,'Desk sign-in expired. Please sign in again.',401);
    if(!post && route==='desk/status')return json({name:desk.display_name});
    requireThat(desk.contributor && post && route==='desk/submit','This Desk cannot perform that operation.',403);
    return json(await submit(sql,env.UPLOADS,desk.contributor,await read(request,limit+16384)));
  }
  const user=await identify(request,env);
  requireThat(user,'Sign in with a verified email address.',401);
  if(post && route==='connect'){
    const {code}=await read(request,1024);
    requireThat(typeof code==='string'&&/^[A-F0-9]{10}$/.test(code),'Enter the ten characters shown on your Desk.');
    const [linked]=await sql`UPDATE community.desks SET contributor=${user.id},display_name=${user.name||user.email||'Reader'},
      expires_at=now()+interval '8 hours',code=NULL
      WHERE code=${code} AND expires_at>now() AND contributor IS NULL RETURNING true AS ok`;
    requireThat(linked,'Expired or incorrect code. Start again on your Desk.',409);
    return json({ok:true});
  }
  if(post && route==='disconnect'){
    await sql`DELETE FROM community.desks WHERE contributor=${user.id}`;
    return json({ok:true});
  }
  const [role]=await sql`SELECT EXISTS(SELECT FROM community.editors WHERE user_id=${user.id}) AS editor, EXISTS(SELECT FROM community.publishers WHERE user_id=${user.id}) AS publisher`;
  const editor=role.editor===true;
  if(route==='me'&&!post) return json({id:user.id,name:user.name,email:user.email,editor,publisher:role.publisher});
  if(route==='submissions'){
    if(post) return json(await submit(sql,env.UPLOADS,user.id,await read(request,limit+16384)));
    return json(await sql`SELECT id,version,manifest,state,digest,bytes,decision,declared_at,published_revision FROM community.submissions
      WHERE contributor=${user.id} ORDER BY declared_at DESC LIMIT 100`);
  }
  if(route==='queue'&&!post && editor){
    const offset=Number(url.searchParams.get('offset')||0);
    requireThat(Number.isSafeInteger(offset)&&offset>=0,'Invalid page.');
    return json(await sql`SELECT * FROM community.review_queue ORDER BY
      CASE state WHEN 'pending' THEN 0 WHEN 'approved' THEN 1 ELSE 2 END, declared_at DESC,id LIMIT 100 OFFSET ${offset}`);
  }
  const dispatch=/^publish\/([a-f0-9-]{36})$/.exec(route);
  if(dispatch && post && editor && role.publisher){
    const {sha}=await read(request,1024);
    return json(await release(sql,dispatch[1],user.id,sha,(...args)=>env.PUBLIC_LIBRARY.promote(...args)));
  }
  if(route==='feedback'&&!post && editor) return json(await sql`SELECT message,created_at FROM community.feedback ORDER BY id DESC LIMIT 200`);
  const match=/^submissions\/([0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12})(\/candidate)?$/.exec(route);
  requireThat(match,'Resource unavailable.',404);
  const id=match[1];
  const candidate=!!match[2];
  requireThat(!candidate||(!post&&editor),'Resource unavailable.',404);
  const [row]=await sql`SELECT digest,candidate_sha,contributor,state FROM community.review_queue WHERE id=${id} AND (contributor=${user.id} OR ${editor})`;
  requireThat(row,'Resource unavailable.',404);
  if(!post){
    requireThat(row.state!=='withdrawn','Upload unavailable.',404);
    const sha=candidate?row.candidate_sha:row.digest;
    if(candidate)requireThat(url.searchParams.get('sha')===sha,'Candidate changed. Refresh the queue.',409);
    const object=await env.UPLOADS.get(sha===row.digest?'submissions/'+id:'reviews/'+id+'/'+sha);
    requireThat(object,'Upload unavailable.',404);
    const bytes=Buffer.from(await object.arrayBuffer());
    requireThat(digest(bytes)===sha,'Stored file failed verification.',409);
    return json(parse(bytes.toString('utf8')));
  }
  const {state,reason,sha}=await read(request,8192);
  const own=row.contributor===user.id;
  requireThat(own?state==='withdrawn':editor&&['approved','changes','rejected'].includes(state),'Decision unavailable.',403);
  requireThat(sha===(own?row.digest:row.candidate_sha),'Reopen the reviewed edition.',409);
  requireThat(own || typeof reason==='string'&&reason.trim().length>=3&&reason.length<=1500,'Enter a review note.');
  const [decision]=await sql`SELECT community.decide(${id}::uuid,${user.id},${sha},${state},${own?null:reason.trim()}) AS ok`;
  requireThat(decision.ok,'Submission changed or review is blocked. Refresh the queue.',409);
  if(own){
    await env.UPLOADS.delete('submissions/'+id);
    let cursor;
    do{
      const page=await env.UPLOADS.list({prefix:'reviews/'+id+'/',cursor});
      if(page.objects.length)await env.UPLOADS.delete(page.objects.map(o=>o.key));
      cursor=page.truncated?page.cursor:undefined;
    }while(cursor);
  }
  return json({state});
}

// Only public pages with analytics controls can load the Google tag.
function publicPage(asset){
  const policy=asset.headers.get('Content-Security-Policy');
  if(!policy||!asset.ok)return asset;
  const response=new Response(asset.body,asset);
  response.headers.set('Content-Security-Policy',policy
    .replace("script-src 'self'","script-src 'self' https://www.googletagmanager.com/gtag/js")
    .replace("connect-src 'self'","connect-src 'self' https://*.google-analytics.com https://analytics.google.com https://www.googletagmanager.com")
    .replace("img-src 'self'","img-src 'self' https://*.google-analytics.com https://www.googletagmanager.com"));
  return response;
}

export default {async fetch(request,env){
  try{
    const url=new URL(request.url);
    if(url.origin!==env.ORIGIN){
      // Keep old links and www on one HTTPS origin. Never forward an account or upload body.
      requireThat(request.method==='GET'||request.method==='HEAD','Use the secure LanguageOS site.',403);
      return Response.redirect(env.ORIGIN+url.pathname+url.search,308);
    }
    if(url.pathname==='/library'||url.pathname==='/sitemap.xml'){
      requireThat(['GET','HEAD'].includes(request.method),'Unknown method.',405);
      const page=await libraryPage(request,env,url);
      return url.pathname==='/library'?publicPage(page):page;
    }
    if(url.pathname.startsWith('/api/')){
      const result=await api(request,env);
      const response=new Response(result.body,result);
      response.headers.set('X-Robots-Tag','noindex');
      return response;
    }
    if(url.pathname.startsWith('/packages/')){
      requireThat(['GET','HEAD'].includes(request.method),'Unknown method.',405);
      requireThat(/^\/packages\/[a-f0-9]{64}\.losbook\.zip$/.test(url.pathname),'Unknown package.',404);
      const resource=await env.PUBLIC_LIBRARY.fetch('https://library'+url.pathname,{method:request.method});
      const response=new Response(resource.body,resource);
      if(response.ok) response.headers.set('Content-Disposition','attachment');
      return response;
    }
    if(url.pathname.startsWith('/updates/')){
      requireThat(['GET','HEAD'].includes(request.method),'Unknown method.',405);
      if(['/updates/stable.json','/updates/mac/appcast.xml'].includes(url.pathname)){
        const asset=await env.ASSETS.fetch(request);
        const response=new Response(asset.body,asset);
        response.headers.set('Cache-Control','no-store');
        return response;
      }
      const dmg=/^\/updates\/mac\/LanguageOS-(\d+\.\d+\.\d+)\.dmg$/.exec(url.pathname);
      if(dmg)return Response.redirect(`https://github.com/markusmoenig/LanguageOS/releases/download/v${dmg[1]}/LanguageOS-${dmg[1]}.dmg`,302);
      const asset=/^\/updates\/(v\d+\.\d+\.\d+)\/(LanguageOS-(?:macos-arm64|macos-x64|linux-x64|windows-x64)\.zip)$/.exec(url.pathname);
      requireThat(asset,'Unknown update path.',404);
      return Response.redirect('https://github.com/markusmoenig/LanguageOS/releases/download/'+asset[1]+'/'+asset[2],302);
    }
    const asset=await env.ASSETS.fetch(request);
    if(url.pathname==='/'||url.pathname==='/download')return publicPage(asset);
    if(url.pathname==='/admin'||(url.pathname==='/contribute'&&(url.searchParams.has('desk')||url.searchParams.has('account')))){
      const response=new Response(asset.body,asset);
      response.headers.set('X-Robots-Tag','noindex');
      return response;
    }
    return asset;
  }catch(err){
    const handled=err instanceof Problem;
    return Response.json({error:handled?err.message:'Service unavailable. Please try again later.'},
        {status:handled?err.status:503,headers:{'Cache-Control':'no-store'}});
  }
}};
