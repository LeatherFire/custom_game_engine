// Mevcut oyunları değiştirmeden, J01'in boş klasör denetimiyle yeni bir örnek kur.
import {copyFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {parseArgs} from 'node:util'
import {create,engine} from '../projects/project.mjs'
import {installLamp} from '../projects/fixture.mjs'

export function demo(dir,lang,title='Fener Rotası',id) {
  const {root} = create(dir,lang,title,{starterCharacter:false,id})
  installLamp(root)
  const entry = lang==='ts' ? 'src/main.ts' : 'src/lib.rs'
  copyFileSync(join(engine,'scripts/ui',lang==='ts'?'demo.ts':'demo.rs'),join(root,entry))
  writeFileSync(join(root,'README.md'), '# '+title+'\n\n' +
    'WASD ile bakır küreyi hareket ettir ve üç altın küpü topla. Ayarlar menüsünden tema, hız ve rotayı değiştir. ' +
    'Tab, Shift+Tab ve oklarla gezin. Enter ile seç. Escape ile menüden dön veya oyunu duraklat.\n\n' +
    'Oyun ve arayüz kodu ['+entry+']('+entry+') içinde.\n\n' +
    '```sh\nnode luma.mjs run\nnode luma.mjs run --platform web\nnode luma.mjs diagnose --platform both\nnode luma.mjs package\n```\n')
  return root
}

if (import.meta.main) {
  const {positionals,values} = parseArgs({allowPositionals:true,options:{lang:{type:'string',default:'ts'}}})
  if(positionals.length!==1) throw Error('npm run ui:demo -- DİZİN [--lang ts|rust]')
  console.log(demo(positionals[0],values.lang))
}
