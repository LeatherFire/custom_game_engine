// GPU gerektirmeyen denetim. İki hedefin kayıtlarını aynı fiziksel birimlerde karşılaştır.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
const dir = process.argv[2] ?? fileURLToPath(new URL('../../../output/rust-game/',import.meta.url))
function table(name) {
  const [head,...rows] = readFileSync(join(dir,name+'.tsv'),'utf8').trimEnd().split('\n')
  const fields = head.split('\t')
  return rows.map(row=>{
    const values = row.split('\t')
    assert.equal(values.length,fields.length,name)
    return Object.fromEntries(fields.map((f,i)=>[f,values[i]]))
  })
}
const all = new Map()
for (const platform of ['native','web']) {
  const rows = table(platform), timing = table(platform+'-timing')
  assert.equal(rows.length,128)
  assert.equal(timing.length,4)
  for(const d of [0,100000]) for(const lang of ['rust','ts']) {
    const match = row=>+row.distance===d && row.language===lang
    const data = rows.filter(match)
    assert.equal(data.length,32)
    for(const [i,row] of data.entries()) {
      const key = d+'-'+i
      const p = [+row.x,+row.y,+row.z]
      if (!all.has(key)) all.set(key,p)
      assert.equal(+row.frame,i)
      assert.equal(+row.objects,25-Number(i>=12))
      assert.equal(+row.sounds,Number(i>=12))
      const expected = [d*0.6+0.05*(i+1),0.36,-d*0.8]
      assert(p.every((n,j)=>Math.abs(n-expected[j])<1e-6 && Math.abs(n-all.get(key)[j])<1e-6),key)
    }
    const time = timing.find(match)
    assert.equal(+time.frames,32)
    assert(+time.gpu_frames>0 && +time.gpu_frames + +time.gpu_skipped <= 32 && +time.gpu_span_ms>0 && +time.gpu_p95_ms>0)
    if(platform==='native' && lang==='rust') assert(+time.prepare_us>0 && +time.apply_us>0)
  }
  const runs = process.argv[2] ? [''] : platform==='native' ? ['','-2','-3'] : ['','-2']
  for (const suffix of runs) checkIntervals(platform+'-live'+suffix)
}
function checkIntervals(file) {
  const deltas = table(file).map((r,i)=>{
    assert.equal(+r.frame,i)
    const ms=+(r.update_ms ?? r.raf_ms)
    assert(Number.isFinite(ms) && ms>0)
    return ms
  }).sort((a,b)=>a-b)
  assert.equal(deltas.length,120)
  console.log(file,'· 120 aralık · p95',deltas[113],'ms')
}
const jsc = table('jsc')
assert.equal(jsc.length,64)
for(const [i,row] of jsc.entries()) {
  const far = i>=32, frame = i%32
  assert.equal(+row.distance,far?100000:0)
  assert.equal(+row.frame,frame)
  assert.equal(+row.bytes,frame===0 ? (far?2180:1856) : (far?76:64)+(frame===12?216:0))
  assert(+row.jsc_packet_us>=0)
}
const pairs=table('pixels')
assert.equal(pairs.length,24)
for(const d of [0,100000]) for(const i of [0,15,31])
  for(const type of ['metal','web','rust-platform','ts-platform']) {
    const row = pairs.find(r=>+r.distance===d && +r.frame===i && r.comparison===type)
    assert(row && +row.pixels>=0 && +row.pixels<=640*360)
    assert(+row.rgb_mae>=0 && +row.rgb_mae<0.1 && +row.peak>=0 && +row.peak<=10)
  }
console.log('J05-B · 256 adım, 24 görüntü çifti, iki platform, iki dil ve iki uzaklık doğrulandı.')
