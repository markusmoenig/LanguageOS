// SPDX-License-Identifier: MPL-2.0
// Only the three public pages can start GA. Privacy manages the choice locally.
const measurement='G-REG0NW22SY';
const preference='languageos.analytics';
const pages=new Map([['/','LanguageOS'],['/library','Library'],['/download','Download LanguageOS']]);
const path=location.pathname;
const settings=document.querySelector('#analytics-settings');
let started=false;
function start(){
  if(location.origin!=='https://languageos.org'||!pages.has(path))return;
  window['ga-disable-'+measurement]=false;
  if(started)return;
  started=true;
  const layer=window.dataLayer ??= [];
  function tag(){layer.push(arguments);}
  tag('consent','default',{ad_storage:'denied',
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
  tag('config',measurement,{anonymize_ip:true,send_page_view:false});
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
function update(){
  const signal=navigator.globalPrivacyControl===true||navigator.doNotTrack==='1';
  let enabled=false;
  try{enabled=!signal&&localStorage.getItem(preference)!=='decline';}
  catch{
    if(settings)settings.textContent='Analytics is off because browser storage is unavailable.';
    stop();
    return;
  }
  if(enabled)start();
  else stop();
  if(!settings)return;
  if(signal){
    settings.textContent='Analytics is off because of your browser’s privacy signal.';
    return;
  }
  const button=document.createElement('button');
  button.className='outline';
  button.textContent=enabled?'Turn off analytics':'Turn on analytics';
  button.addEventListener('click',()=>{
    try{
      if(enabled)localStorage.setItem(preference,'decline');
      else localStorage.removeItem(preference);
    }catch{
      settings.textContent='This browser could not save your choice.';
      return;
    }
    update();
  });
  settings.replaceChildren(button);
}
window.addEventListener('storage',event=>{
  if(event.key===preference||event.key===null)update();
});
window.addEventListener('pageshow',event=>{if(event.persisted)update();});
update();
