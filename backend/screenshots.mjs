// SPDX-License-Identifier: MPL-2.0
import sharp from 'sharp';

// Preserve the original Desk captures in documentation. Encode only the website copies.
export async function screenshots(html){
  for(const name of ['white-watchword','parallel','notebook-clippings','widget-references','widget-notebook','widget-script','widget-sticky','widget-parallel']){
    const image=sharp('documentation/'+name+'.png');
    const {width,height}=await image.metadata();
    if(name==='white-watchword'){
      await image.clone().resize(1200,750,{fit:'contain',background:'#faf7ef'})
        .jpeg({quality:90,mozjpeg:true}).toFile('target/site/desk-preview.jpg');
    }
    await image.webp({quality:92,smartSubsample:true}).toFile('target/site/'+name+'.webp');
    const size=html.includes('src="/'+name+'.png" width=')?'':' width="'+width+'" height="'+height+'"';
    html=html.replaceAll('src="/'+name+'.png"','src="/'+name+'.webp"'+size);
  }
  return html;
}
