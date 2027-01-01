// SPDX-License-Identifier: MPL-2.0
// curl -fsS https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry -o target/iana-languages
// node tools/languages.mjs target/iana-languages
import {readFileSync,writeFileSync} from 'node:fs';
const source=readFileSync(process.argv[2],'utf8');
const names=locale=>new Intl.DisplayNames(locale,{type:'language',fallback:'none'});
const english=names('en'),german=names('de');
const languages={};
for(const entry of source.split('%%')){
  if(!entry.includes('Type: language\n')||entry.includes('Deprecated:'))continue;
  const tag=entry.match(/Subtag: ([a-z]{2,3})\n/)?.[1];
  if(!tag||['und','mul','zxx','mis'].includes(tag))continue;
  const descriptions=[...entry.matchAll(/^Description: (.+)$/gm)].map(m=>m[1]);
  const en=english.of(tag)||descriptions[0],de=german.of(tag)||en;
  const native=Intl.DisplayNames.supportedLocalesOf(tag).length?names(tag).of(tag)||'':'';
  languages[tag]=[en,de,native,descriptions.filter(d=>![en,de,native].includes(d)).join(' ')];
}
for(const tag of ['zh-Hans','zh-Hant','sr-Latn','sr-Cyrl','az-Arab','pa-Arab','pa-Guru']){
  languages[tag]=[english.of(tag),german.of(tag),names(tag).of(tag)||'',''];
}
// Alternate search terms for historical language collections.
languages.hbo[3]='Biblical Hebrew';
languages.egy[3]+=' Middle Egyptian';
languages.xcl[3]='Grabar';
if(Object.keys(languages).length<7500) throw Error('Incomplete registry');
writeFileSync('data/languages.json',JSON.stringify(languages,null,0).replaceAll('],"','],\n"')+'\n');
console.log(source.split('\n')[0],process.versions.cldr,Object.keys(languages).length);
