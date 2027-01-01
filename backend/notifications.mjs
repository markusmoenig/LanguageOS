// SPDX-License-Identifier: MPL-2.0
const transient=new Set(['E_RATE_LIMIT_EXCEEDED','E_INTERNAL_SERVER_ERROR','E_EMAIL_SENDING_NOT_READY']);

// Only server-generated IDs appear in mail. Keep user text and files inside Admin.
export async function notifyAdmin(env,kind,id){
  const feedback=kind==='feedback';
  const url=env.ORIGIN+'/admin#'+kind+'/'+encodeURIComponent(id);
  const subject=feedback?'LanguageOS · New feedback':'LanguageOS · New Library upload';
  const summary=feedback?'A reader sent feedback through the website.':'A new Library submission is ready for review.';
  const label=feedback?'Read feedback in Admin':'Review upload in Admin';
  const message={
    from:{email:'admin@notify.languageos.org',name:'LanguageOS'},
    to:'markus@moenig.io',subject,
    text:summary+'\n\n'+label+'\n'+url,
    html:'<p>'+summary+'</p><p><a href="'+url+'">'+label+'</a></p>'
  };
  const delays=[1500,5000];
  for(let attempt=0;;attempt++){
    try{
      await env.ADMIN_EMAIL.send(message);
      return;
    }catch(error){
      const code=error?.code||'unknown';
      if(!transient.has(code)||attempt===delays.length){
        console.error('Admin notification failed',kind,id,code);
        return;
      }
      await new Promise(resolve=>setTimeout(resolve,delays[attempt]));
    }
  }
}
