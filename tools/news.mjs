// SPDX-License-Identifier: MPL-2.0
// Render the same plain-text feed shipped with the Desk, including for readers without JavaScript.
import {escapeHTML as esc,editionPath} from '../backend/seo.mjs';

const dateFormat=new Intl.DateTimeFormat('en-GB',{day:'numeric',month:'short',year:'numeric',timeZone:'UTC'});
export function renderNews(posts){
  const articles=posts.map(({id,date,category,title,body,action,editions=[]})=>{
    if(action&&!['editor','download'].includes(action))throw Error('Unknown news link');
    const heading=action?'<a href="/'+action+'">'+esc(title)+'</a>':esc(title);
    const groups=new Map();
    for(const item of editions){
      if(!groups.has(item.language))groups.set(item.language,[]);
      groups.get(item.language).push('<li><a href="'+esc(editionPath(item.id))+'">'+esc(item.title)+'</a></li>');
    }
    const links=groups.size?'<details><summary>Browse all '+editions.length+' additions</summary><div class="additions">'+
      Array.from(groups,([language,items])=>'<div><h4>'+esc(language)+'</h4><ul>'+items.join('')+'</ul></div>').join('')+
      '</div></details>':'';
    return '<article id="'+esc(id)+'"><div class="dateline"><time datetime="'+esc(date)+'">'+
      dateFormat.format(new Date(date))+'</time>'+esc(category)+'</div><div><h3>'+heading+
      '</h3><p>'+esc(body)+'</p>'+links+'</div></article>';
  });
  return '<section id="news" class="wrap" aria-labelledby="news-title"><h2 id="news-title">What’s new</h2>'+
    '<div class="updates">'+articles.join('\n')+'</div></section>';
}
