// Oyuncu paketlerinin gerçek Chrome/WebGPU açılışı. Editör kaynaklarına erişim yok.
import assert from 'node:assert/strict'
import {join} from 'node:path'
import {chrome,play} from '../projects/browser.mjs'
import {serve} from '../projects/run.mjs'

export async function verifyWeb(web,proof,lang){
  const server=await serve(web,0)
  try {
    const url='http://127.0.0.1:'+server.address().port+'/'
    const base=join(proof,lang+'-web')
    const result=await chrome(run=>run('run-code','page=>('+play.toString()+')(page,'+
      JSON.stringify(url)+','+JSON.stringify(base)+',false)'))
    const match=result.match(/J01-(\S+?)-end/)
    assert(match,result.slice(0,400))
    const {format,requests,errors}=JSON.parse(decodeURIComponent(match[1]))
    assert.deepEqual(errors,[])
    assert(!requests.some(f=>f.includes('prefabs/') || f.endsWith('.luma.prefab.json')))
    // TS sahneyi game.js içine gömer, Rust D1 belgesini paket içinden okur.
    const entry=lang==='ts'?'game.js':'scenes/main.luma.scene.json'
    assert(requests.some(f=>f.split('?')[0]===entry),requests.join(', '))
    console.log('WebGPU ·',lang,format,requests.length,'istek')
  } finally {server.close()}
}
