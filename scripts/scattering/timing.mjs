// M06 · Önceki ve yeni derlemeyi aynı kalite ayarlarıyla sırayla çalıştır.
// İki ikili de --release --locked --features editor --bin luma-engine ile hazırlandı.
// --bench-frames ölçüm panelini açmadan kamera turunu tamamlar.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync} from 'node:fs'

const check=process.argv[2]==='--check'
const dest='output/scattering/'
const old='.tools/m06/before/bench', current='target/release/luma-engine'
const scenes=['main','atelier']
const header='scene\trun\tframe\tbefore_ns\tafter_ns'
const read=name=>readFileSync(dest+name,'utf8').trimEnd().split('\n')
const summary={}

if(!check) {
  assert.equal(process.argv[2],'--record')
  const hash=path=>createHash('sha256').update(readFileSync(path)).digest('hex')
  const binaries=[old,current]
  const hashes=binaries.map(hash)
  assert.notEqual(...hashes)
  for (const path of binaries) assert.ok(readFileSync(path).includes('LUMA_EDITOR_LANG'),path)
  const output=[header]
  const config={}
  for (const scene of scenes) {
    for(const round of [1,2]) {
      const both=[]
      for(const version of round===1?[0,1]:[1,0]) {
        const text=execFileSync(binaries[version],['--scene',scene,'--bench-frames'],{encoding:'utf8'})
        const settings=text.match(/^Metal .+$/m)[0]
        assert.ok(settings.startsWith('Metal 1920×1080 · '+scene+' · DDGI + SSGI · Local + SSR'))
        config[scene]??=settings
        assert.equal(settings,config[scene])
        both[version]=text.match(/^frames_ns\t([\d,]+)$/m)[1].split(',')
        assert.equal(both[version].length,180)
        console.log(scene,round,version?'güncel':'önceki',text.match(/^mean .+$/m)[0])
      }
      for(let i=0;i<180;i++) output.push([scene,round,i,both[0][i],both[1][i]].join('\t'))
    }
  }
  assert.deepEqual(hashes,binaries.map(hash))
  writeFileSync(dest+'frames.tsv',output.join('\n')+'\n')
  writeFileSync(dest+'timing.json',JSON.stringify({before:hashes[0],after:hashes[1],config},null,2)+'\n')
}
const info=JSON.parse(read('timing.json').join('\n'))
for (const key of ['before','after']) assert.match(info[key],/^[a-f0-9]{64}$/)
assert.notEqual(info.before,info.after)
const frames=read('frames.tsv')
assert.equal(frames.shift(),header)
for (const scene of scenes) {
  assert.ok(info.config[scene].startsWith('Metal 1920×1080 · '+scene+' · DDGI + SSGI · Local + SSR'))
  const results=[[],[]]
  for(const round of [1,2]) for(let i=0;i<180;i++) {
    const [id,t,n,...ns]=frames.shift().split('\t')
    assert.deepEqual([id,+t,+n],[scene,round,i])
    assert.equal(ns.length,2)
    ns.forEach((v,k)=>{
      assert.ok(Number.isSafeInteger(+v) && +v>0)
      results[k].push(+v/1e6)
    })
  }
  summary[scene]=results.map(data=>({
    mean:+(data.reduce((a,b)=>a+b,0)/data.length).toFixed(3),
    p95:+data.sort((a,b)=>a-b)[Math.ceil(0.95*data.length)-1].toFixed(3)
  }))
}
assert.equal(frames.length,0)
const platform=read('platform.tsv')
assert.equal(platform.length,1+4*37)
for(const [i,row] of platform.slice(1).entries()) {
  const [scene,frame,,mae]=row.split('\t')
  assert.equal(scene,['main','lantern','nature','atelier'][Math.floor(i/37)])
  assert.equal(+frame,i%37)
  assert.ok(+mae>=0 && +mae<1)
}
console.log('M06-C · 1080p Metal, ms',summary)
