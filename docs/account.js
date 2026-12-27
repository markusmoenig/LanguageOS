// SPDX-License-Identifier: MPL-2.0
const menu=document.createElement('details');
menu.className='account';
const summary=document.createElement('summary');
summary.textContent='Account';
const panel=document.createElement('div');
menu.append(summary,panel);
document.querySelector('header nav').append(menu);
function link(label,url){
  const a=document.createElement('a');
  a.href=url;a.textContent=label;panel.append(a);
}
document.addEventListener('click',e=>{if(!menu.contains(e.target))menu.open=false;});
document.addEventListener('keydown',e=>{if(e.key==='Escape')menu.open=false;});
menu.addEventListener('toggle',async()=>{
  if(!menu.open)return;
  panel.textContent='Checking…';
  try{
    const response=await fetch('/api/me',{cache:'no-store'});
    panel.replaceChildren();
    if(response.status===401){
      link('Sign in','/contribute?account=login');
      link('Create account','/contribute?account=signup');
    }else{
      if(!response.ok)throw Error();
      const me=await response.json();
      const who=document.createElement('strong');
      who.textContent=me.name||me.email;panel.append(who);
      if(me.editor)link('Admin','/admin');
      link('My submissions','/contribute#history');
      link('Share an edition','/contribute#upload');
      const button=document.createElement('button');
      button.textContent='Sign out';panel.append(button);
      button.onclick=async()=>{
        button.disabled=true;
        try{
          const r=await fetch('/api/auth/sign-out',{method:'POST',headers:{'Content-Type':'application/json'},body:'{}'});
          if(!r.ok) throw Error();
          location.reload();
        }catch{button.disabled=false;button.textContent='Retry sign out';}
      };
    }
  }catch{panel.textContent='Account unavailable. Try again.';}
});
