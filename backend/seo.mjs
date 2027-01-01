// SPDX-License-Identifier: MPL-2.0
// Public URLs and page metadata shared by the static build and the Library Worker.
export const origin='https://languageos.org';
export const pages=['/','/download','/library','/contribute','/editor','/privacy'];
export const editionPath=id=>'/library?'+new URLSearchParams({edition:id});
export const escapeHTML=value=>String(value).replace(/[&<>"']/g,c=>({
  '&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'
})[c]);

export function metadata(path,title,description,schema){
  const url=origin+path;
  const image=origin+'/desk-preview.jpg';
  const alt='The LanguageOS reading desk with a Greek lesson, alphabet, dictionary and notebook';
  const tags=[
    ['og:type','website'],['og:site_name','LanguageOS'],['og:title',title],
    ['og:description',description],['og:url',url],['og:image',image],
    ['og:image:type','image/jpeg'],['og:image:width','1200'],['og:image:height','750'],
    ['og:image:alt',alt],['twitter:card','summary_large_image'],['twitter:title',title],
    ['twitter:description',description],['twitter:image',image],['twitter:image:alt',alt]
  ];
  const html=[
    '<title>'+escapeHTML(title)+'</title>',
    '<meta name="description" content="'+escapeHTML(description)+'">',
    '<link rel="canonical" href="'+escapeHTML(url)+'">',
    ...tags.map(([key,value])=>'<meta '+(key.startsWith('og:')?'property':'name')+'="'+key+'" content="'+escapeHTML(value)+'">')
  ];
  if(schema){
    const data=JSON.stringify({'@context':'https://schema.org',...schema}).replaceAll('<','\\u003c');
    html.push('<script type="application/ld+json">'+data+'</script>');
  }
  return html.join('\n');
}

export function sitePage(html,path,version){
  const title=html.match(/<title>(.*?)<\/title>/)[1];
  const description=html.match(/<meta name="description" content="([^"]+)">/)[1];
  const schema=path==='/'?{'@graph':[
    {'@type':'WebSite','@id':origin+'/#website',url:origin+'/',name:'LanguageOS',inLanguage:'en'},
    {'@type':'SoftwareApplication',name:'LanguageOS',url:origin+'/',description,
      applicationCategory:'EducationalApplication',operatingSystem:'macOS, Windows, Linux',
      license:'https://www.mozilla.org/MPL/2.0/',screenshot:origin+'/desk-preview.jpg',
      offers:{'@type':'Offer',price:0,priceCurrency:'USD'},
      ...(version?{softwareVersion:version,downloadUrl:origin+'/download'}:{})}
  ]}:{'@type':'WebPage',name:title,description,url:origin+path,isPartOf:{'@id':origin+'/#website'}};
  return html.replace(/<title>.*?<\/title>\s*<meta name="description" content="[^"]+">/,
    ()=>metadata(path,title,description,schema));
}
