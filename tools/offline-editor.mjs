// SPDX-License-Identifier: MPL-2.0
// A self-contained copy for editors preparing a book without a connection.
import {readFile,mkdir,writeFile} from 'node:fs/promises';
import {build} from '../backend/node_modules/esbuild/lib/main.js';
const languages=await readFile('data/languages.json','utf8');
const result=await build({entryPoints:['backend/editor.js'],platform:'browser',format:'iife',
  minify:true,bundle:true,write:false,define:{EDITOR_LANGUAGES:languages}});
const css=await readFile('docs/editor.css','utf8');
const icon=(await readFile('docs/book.svg')).toString('base64');
const offline=(await readFile('docs/editor.html','utf8'))
  .replaceAll('/book.svg','data:image/svg+xml;base64,'+icon)
  .replace('<link rel="stylesheet" href="/editor.css">',()=>'<style>'+css+'</style>')
  .replace('<script type="module" src="/editor.js"></script>','')
  .replaceAll('href="/','href="https://languageos.org/')
  .replace('</body>',()=>'<script>'+result.outputFiles[0].text+'</script></body>');
await mkdir('target',{recursive:true});
await writeFile('target/LanguageOS-Editor.html',offline);
