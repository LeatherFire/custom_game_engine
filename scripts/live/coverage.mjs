// H12 · Sabit yüzeyde sırayla çalışan iki aydınlatma yolu. FPS ölçümü değil.
import assert from 'node:assert/strict'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'

const [mode,dir='output/reflection-coverage']=process.argv.slice(2)
assert(['--report','--check'].includes(mode))
const lines=readFileSync(join(dir,'isolated.txt'),'utf8').trim().split('\n')
const header='scene redraw filled pixels empty_pct empty8x8 total8x8 pairs h11_encode_ms h12_encode_ms h11_submit_wait_ms h12_submit_wait_ms h12_faster_pairs'
const rows=[header.replaceAll(' ','\t')]
const median=values=>{
  const v=values.toSorted((a,b)=>a-b)
  return ((v[3]+v[4])/2).toFixed(6)
}
for (const name of ['walk','car']) {
  for (const redraw of [true,false]) {
    assert.equal(lines.shift(),'H12 scene='+name)
    const [,kind,pixels,filled,empty]=lines.shift().match(/^H12 redraw=(true|false) pixels=(\d+) covered=(\d+) empty8x8=(\d+) exact=true$/)
    assert.equal(kind,String(redraw))
    assert(+pixels===6*512*512 && +filled>0 && +filled+empty*64<=+pixels)
    const encode=[[],[]], wait=[[],[]]
    for (let i=1;i<=8;i++) {
      for (const early of [i%2===0,i%2===1]) {
        const row=lines.shift().split(' ')
        assert.deepEqual(row.slice(0,5),['H12',name,kind,String(i),String(early)])
        assert(row.length===7 && row.slice(5).every(x=>Number.isFinite(+x) && +x>0))
        encode[+early].push(+row[5])
        wait[+early].push(+row[6])
      }
    }
    const wins=wait[1].filter((ms,i)=>ms+encode[1][i]<wait[0][i]+encode[0][i]).length
    rows.push([name,kind,filled,pixels,(100*(1-filled/pixels)).toFixed(4),empty,pixels/64,8,
      ...encode.map(median),...wait.map(median),wins].join('\t'))
  }
}
for (const redraw of [true,false]) {
  assert.equal(lines.shift(),'H12 redraw='+redraw+' pixels=262144 covered=1 empty8x8=4095 exact=true')
}
assert.equal(lines.length,0)
const path=join(dir,'isolated.tsv'), text=rows.join('\n')+'\n'
if(mode==='--report') writeFileSync(path,text)
else assert.equal(readFileSync(path,'utf8'),text)
console.log('H12 · 32 izole ölçüm çifti ve tek piksel ·',mode==='--check'?'arşivle eşleşiyor':'rapor yazıldı')
