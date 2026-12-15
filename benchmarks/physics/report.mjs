// Validate independent timing and accuracy runs before publishing the offline comparison.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const dir = process.argv[2] || 'output/physics'
function table(file) {
  const [header, ...lines] = readFileSync(join(dir,file),'utf8').trimEnd().split('\n')
  const keys = header.split('\t')
  return lines.map(line => {
    const row = line.split('\t')
    assert.equal(row.length,keys.length)
    return Object.fromEntries(keys.map((key,i) => {
      const field = row[i]
      if (!['engine','mode','matched_hz','sleep_allowed'].includes(key)) {
        assert(field && Number.isFinite(Number(field)))
        return [key,Number(field)]
      }
      return [key,field]
    }))
  })
}
const median = values => {
  assert.equal(values.length,6)
  values.sort((a,b)=>a-b)
  return (values[2]+values[3])/2
}
const times = table('timing.tsv')
const quality = table('quality.tsv')
const motion = table('motion.tsv')
assert.equal(times.length,288)
assert.equal(quality.length,60)
const summary = []
for (const engine of ['Rapier','Jolt']) for (const mode of ['base','tight','extra']) {
  for (const n of [2,8,512]) {
    const same = r => r.engine === engine && r.mode === mode && r.bodies === n
    const states = quality.filter(same)
    assert.deepEqual(states.map(r=>r.offset_m),n===512?[0,100000]:[0,1000,10000,100000])
    assert(states.every(r=>r.matched_hz === '30,60,120'))
    const far = states.at(-1)
    const last = motion.filter(r=>same(r) && r.offset_m===100000 && r.tick===1200)
    assert.deepEqual(last.map(r=>r.id),Array.from({length:n},(_,i)=>i))
    assert.equal(last.filter(r=>r.asleep).length,far.asleep)
    assert(Math.abs(Math.max(...last.map(r=>Math.abs(r.y_m-(n===2?0:r.id%8)-.5)))*1000-far.height_mm)<1e-6)
    for (const r of states.filter(q=>q.offset_m===0||q.offset_m===100000)) {
      const row = {engine,mode,n,d:r.offset_m,vertical:r.height_mm,lateral:r.drift_mm,
        delta:r.max_offset_delta_mm,late:r.last_second_mm,sleep:r.asleep}
      for (const flag of n===512?[true,false]:[true]) {
        const group = times.filter(t=>same(t)&&t.offset_m===row.d&&t.sleep_allowed===String(flag))
        assert.deepEqual(group.map(t=>t.run),[1,2,3,4,5,6])
        for (const t of group) {
          assert.equal(t.steps,flag?1200:480)
          assert.equal(t.asleep,flag?r.asleep:0)
          assert(t.p50_ns<=t.p95_ns && t.p95_ns<=t.p99_ns && t.p99_ns<=t.max_ns)
          if (flag) {
            assert(Math.abs(t.height_mm-r.height_mm)<1e-6)
            assert(Math.abs(t.drift_mm-r.drift_mm)<1e-6)
          }
        }
        row[flag?'normal':'awake'] = {
          mean:median(group.map(t=>t.mean_ns)), p95:median(group.map(t=>t.p95_ns)),
          worst:Math.max(...group.map(t=>t.max_ns))
        }
      }
      summary.push(row)
    }
  }
}
const source = '// node benchmarks/physics/report.mjs\nconst results = [\n'+
  summary.map(r=>'  '+JSON.stringify(r)).join(',\n')+'\n]\n'
const file = join(dir,'results.js')
if (process.argv.includes('--check')) assert.equal(readFileSync(file,'utf8'),source)
else writeFileSync(file,source)
console.log(quality.length,'quality runs,',times.length,'timed runs,',times.reduce((sum,r)=>sum+r.over_budget,0),'ticks over budget')
