// SPDX-License-Identifier: MPL-2.0
// Only the three public pages can start GA. Privacy manages the choice locally.
const measurement='G-REG0NW22SY';
const preference='languageos.analytics';
const pages=new Map([['/','LanguageOS'],['/library','Library'],['/download','Download LanguageOS']]);
const path=location.pathname;
const settings=document.querySelector('#analytics-settings');
let started=false,mode='pending';
function choice(){
  try{return localStorage.getItem(preference);}catch{return 'blocked';}
}
async function policy(){
  if(navigator.globalPrivacyControl===true||navigator.doNotTrack==='1')return 'off';
  try{
    const response=await fetch('/api/analytics-policy',{
      cache:'no-store',credentials:'omit',referrerPolicy:'no-referrer',signal:AbortSignal.timeout(3500)
    });
    if(response.ok){
      const {mode}=await response.json();
      if(mode==='opt-out'||mode==='off')return mode;
    }
  }catch{/* Missing or unavailable policy requires an explicit choice. */}
  return 'opt-in';
}
function start(){
  if(location.origin!=='https://languageos.org'||!pages.has(path))return;
  window['ga-disable-'+measurement]=false;
  if(started)return;
  started=true;
  const layer=window.dataLayer=[];
  function tag(){layer.push(arguments);}
  tag('consent','default',{analytics_storage:'granted',ad_storage:'denied',
    ad_user_data:'denied',ad_personalization:'denied'});
  // Set these before initialization so the stream's automatic configuration
  // cannot send the actual URL, Library filters, titles or referring paths.
  tag('set',{
    page_location:location.origin+path,page_title:pages.get(path),
    page_referrer:document.referrer?new URL(document.referrer).origin:'',
    allow_google_signals:false,allow_ad_personalization_signals:false,
    cookie_domain:'none',cookie_expires:180*86400,cookie_flags:'SameSite=Lax;Secure',
    send_page_view:false
  });
  tag('js',new Date());
  tag('config',measurement,{send_page_view:false});
  tag('event','page_view',{send_to:measurement});
  const script=document.createElement('script');
  script.async=true;
  script.src='https://www.googletagmanager.com/gtag/js?id='+measurement;
  document.head.append(script);
  document.addEventListener('click',event=>{
    const link=event.target.closest('a[data-desktop]');
    if(!link||window['ga-disable-'+measurement])return;
    const file=new URL(link.href).pathname.split('/').pop();
    tag('event','file_download',{file_name:file,file_extension:file.split('.').pop(),
      link_text:link.dataset.desktop,link_url:link.href});
  });
}
function stop(){
  window['ga-disable-'+measurement]=true;
  try{
    const cookies=document.cookie.split('; ');
    for(const name of ['_ga','_ga_'+measurement.slice(2)]){
      if(cookies.some(c=>c.startsWith(name+'=')))document.cookie=name+'=; Path=/; Max-Age=0; Secure; SameSite=Lax';
    }
  }catch{/* Cookies are blocked in this browser. */}
}
const panel=settings||document.createElement('aside');
panel.hidden=true;
panel.className='analytics-choice';
panel.setAttribute('aria-label','Optional analytics');
const text=document.createElement('p');
text.setAttribute('role','status');
panel.append(text);
const optOut=document.createElement('button');
if(!settings){
  text.append('Allow Google Analytics cookies to count visits and download clicks? ');
  const more=document.createElement('a');
  more.href='/privacy#analytics';
  more.textContent='Details';
  text.append(more);
  document.body.append(panel);
  const manage=document.createElement('a');
  manage.href=more.href;
  manage.textContent='Analytics settings';
  optOut.hidden=true;
  optOut.textContent='Turn off analytics';
  optOut.addEventListener('click',()=>save('decline'));
  document.querySelector('footer').append(manage,optOut);
}
function save(value){
  try{localStorage.setItem(preference,value);}catch{
    mode='blocked';
  }
  update();
}
function update(){
  if(mode==='pending')return;
  const value=choice();
  const blocked=value==='blocked'||mode==='blocked';
  const enabled=!blocked&&mode!=='off'&&value!=='decline'&&
    (value==='allow'||(value===null&&mode==='opt-out'));
  optOut.hidden=!enabled;
  if(settings){
    panel.hidden=false;
    text.textContent=blocked?'Analytics is off. This browser cannot save your choice.':
      mode==='off'?'Analytics is off because of your browser’s privacy signal.':
      enabled?'Analytics is on in this browser.':'Analytics is off in this browser.';
    for(const button of settings.querySelectorAll('button'))button.disabled=blocked||mode==='off';
  }else{
    panel.hidden=blocked||mode!=='opt-in'||value==='allow'||value==='decline';
  }
  if(enabled)start();
  else stop();
}
for(const [value,label] of [['decline','Decline'],['allow','Allow']]){
  const button=document.createElement('button');
  button.className='outline';
  button.textContent=label;
  button.addEventListener('click',()=>save(value));
  panel.append(button);
}
window.addEventListener('storage',event=>{
  if(event.key===preference||event.key===null)update();
});
async function refresh(){
  mode='pending';
  window['ga-disable-'+measurement]=true;
  mode=await policy();
  update();
}
window.addEventListener('pageshow',event=>{if(event.persisted)refresh();});
refresh();
