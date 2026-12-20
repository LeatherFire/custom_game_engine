// İki gerçek oyuncuda önce bozuk TS, sonra durumu değiştirmeye çalışan bozuk aday,
// ardından başarılı yenileme. Son hata, hangi durumun gerçekten aktarıldığını bildirir.
import assert from 'node:assert/strict'
import {spawn} from 'node:child_process'
import {once} from 'node:events'
import {mkdtempSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
import {setTimeout as wait} from 'node:timers/promises'
import {chrome} from './browser.mjs'
import {create,json,text} from './project.mjs'

const dir = mkdtempSync(join(tmpdir(),'j01-hot-'))
const {root} = create(join(dir,'Sıcak Ada'),'ts')
const entry = join(root,'src/main.ts')
const original = text(entry)
const code = edit => writeFileSync(entry,original.replace('  scene.sun', `
  scene.ui.mount({id:'panel',kind:'panel',modal:true,children:[
    {id:'accept',kind:'button',text:'Yenilemeyi dene'}
  ]})
  scene.ui.pause(true)
  scene.ui.onAction(({id})=>{ if (id==='accept') scene.state.test = String(scene.state.test) + '-tık' })
  ${edit}
  scene.sun`))
const result = {}
async function check(platform,cli) {
  code("scene.state.test = 'ilk'")
  const child = spawn(process.execPath,['luma.mjs','run','--platform',platform],{cwd:root,stdio:['ignore','pipe','pipe']})
  let log = ''
  for (const stream of [child.stdout,child.stderr]) stream.on('data',b=>{ log+=b })
  const until = async regex=>{
    for(let i=0;i<1200 && child.exitCode===null;i++) {
      if(regex.test(log)) return log.match(regex)[0]
      await wait(100)
    }
    throw Error('Beklenen günlük kaydı gelmedi · '+regex+'\n'+log)
  }
  try {
    if (cli) {
      const url = await until(/http:\/\/127\.0\.0\.1:\d+\//)
      await cli('goto',url)
      await cli('run-code',`async page=>{
        await page.waitForSelector('body[data-ready=true]')
        await page.evaluate(()=>{
          globalThis.events=[]
          const report=console.error
          console.error=(...args)=>{ globalThis.events.push(args.map(String).join(' ')); report(...args) }
        })
      }`)
    } else await until(/Luma \| Metal/)
    const rejected = async stage=>{
      const marker = 'J01-'+stage
      code("scene.ui.remove('panel'); scene.ui.pause(false); const old = scene.state.test; scene.state.test = 'sızdı'; throw Error('J01-'+old)")
      if(cli) await cli('run-code','page=>page.waitForFunction(()=>globalThis.events.some(s=>s.includes("'+marker+'")))')
      else await until(new RegExp('Kept previous game: .*'+marker))
      return marker
    }
    code('const bad: number = "bozuk"')
    await until(/TS2322/)
    const first = await rejected('ilk')
    // Reddedilen adayın kaldırdığı düğme web'de hâlâ odakta ve çalışıyor olmalı.
    if(cli) await cli('run-code',`async page=>{
      await page.keyboard.press('Enter')
      await page.evaluate(async()=>{for(let i=0;i<4;i++) await new Promise(requestAnimationFrame)})
    }`)
    code(`if (scene.state.test !== '${cli?'ilk-tık':'ilk'}') throw Error('Durum kayboldu'); scene.state.test = 'ikinci'`)
    if(cli) {
      // Yeni paketin tarayıcıya gelişini bekle, doğrulamayı son adayın okuduğu durum yapar.
      await until(/Güncellendi · game.js[\s\S]*Güncellendi · game.js/)
      await wait(1300)
    } else await until(/Reloaded dist\/game.js/)
    const next = await rejected('ikinci')
    assert(!log.includes('Durum kayboldu'))
    result[platform] = {type:'TS2322',rejected:first,afterReload:next}
    console.log(platform,result[platform])
  } finally {
    if(child.exitCode===null) {
      const stopped = once(child,'exit')
      child.kill('SIGTERM')
      await stopped
    }
  }
}

try {
  await check('metal')
  await chrome(cli=>check('web',cli))
  if(process.argv[2]) writeFileSync(resolve(process.argv[2],'hot.json'),json(result),{flag:'wx'})
} finally {rmSync(dir,{recursive:true,force:true})}
