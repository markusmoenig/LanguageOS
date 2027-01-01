// SPDX-License-Identifier: MPL-2.0
let index;
export async function loadLanguages(embedded){
  if(embedded){index=embedded;return;}
  const response=await fetch('/languages.json');
  if(!response.ok)throw Error('Language index unavailable.');
  index=await response.json();
}
export const output=m=>m.translation_language||m.explanation_language;
export const name=id=>index?.[id]?.[0]||id;
export const direction=m=>[name(m.study_language),name(output(m))].filter(Boolean).join(' → ');
export const keywords=m=>[m.study_language,output(m)].filter(Boolean).map(id=>[id,...(index[id]||[])].join(' ')).join(' ');
const fold=s=>s.normalize('NFKD').replace(/\p{M}/gu,'').trim().toLowerCase();
export function languagePicker(input,onSelect,required=false){
  const list=document.createElement('datalist');
  list.id=input.id+'-choices';
  input.after(list);
  input.setAttribute('list',list.id);
  input.autocomplete='off';
  let ids,counts,selected='';
  function options(){
    const q=fold(input.value);
    const results=[];
    if(q||ids)for(const id of ids||Object.keys(index)){
      const [en,de,native,aliases]=index[id];
      const labels=[en,native,de,id,aliases].filter(Boolean).map(fold);
      const exact=labels.slice(0,aliases? -1:undefined).includes(q);
      if(q&&!labels.some(n=>n.includes(q)))continue;
      results.push({id,en,native,score:input.value.trim()===id?-2:input.value.trim()===en?-1:exact?0:labels.some(n=>n.startsWith(q))?1:2});
    }
    results.sort((a,b)=>a.score-b.score||a.en.localeCompare(b.en));
    list.replaceChildren(...results.slice(0,30).map(({id,en,native})=>{
      const option=document.createElement('option');
      option.value=en;
      option.label=[native!==en&&native,id,counts?.get(id)].filter(Boolean).join(' · ');
      return option;
    }));
    return results[0]?.score<=0?results[0].id:'';
  }
  input.addEventListener('input',()=>{
    selected=options();
    input.setCustomValidity(!selected&&(required||input.value)?'Choose a language from the suggestions.':'');
    if(selected||!input.value)onSelect();
  });
  input.addEventListener('focus',options);
  input.addEventListener('change',()=>{if(selected)input.value=name(selected);});
  return {
    get value(){return selected;},
    set value(id){
      selected=id&&Object.hasOwn(index,id)&&(!ids||ids.includes(id))?id:'';
      input.value=name(selected);input.setCustomValidity('');options();
    },
    choices(items){
      counts=new Map();
      for(const id of items)if(id)counts.set(id,1+(counts.get(id)||0));
      ids=[...counts.keys()];
      if(selected&&!counts.has(selected))this.value='';
      options();
    }
  };
}
