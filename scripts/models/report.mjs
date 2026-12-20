// Sadece görsel olarak incelenen kayıtları yayımla. Normal --check hiçbir dosya yazmaz.
import assert from 'node:assert/strict'
import {copyFileSync,readFileSync,writeFileSync,mkdirSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {join,resolve} from 'node:path'
import {models} from './corpus.mjs'
import {fixtures} from './fixtures.mjs'

const check=process.argv[2]==='--check'
assert(process.argv.length===(check?3:4) && (check || process.argv[2]==='--reviewed'), 'report.mjs --check veya --reviewed DİZİN')
const dest='output/models'
const stage=check?dest:resolve(process.argv[3])
const raw=JSON.parse(readFileSync(join(stage,check?'results.json':'run.json'),'utf8'))
const digest=data=>createHash('sha256').update(data).digest('hex')
const fixed=fixtures()
const notes=check?readFileSync(join(dest,'README.md'),'utf8'):''
const value=x=>x==null?'—':x.toLocaleString('tr-TR',{minimumFractionDigits:1,maximumFractionDigits:1})
const reviews={
  orange:['diagnosed','Kabuk ve meyve çiziliyor. Meyvenin içinden geçen ışığı dağıtan uzantı eksik. Ana dokular kalıyor.'],
  amber:['silent','Dış kabuk görünüyor. İlk bakışta sivrisineği ayırt etmek zor. Kamera açısı ile iç yüzey kırılmasını ayırmak için ek inceleme gerekiyor.'],
  fox:['silent','Özgün ölçekte uzunluk yaklaşık 155 metre. Kadrajı doldurmak için uzaktaki kamera atmosfer nedeniyle soluk bir görüntü veriyor. Ölçek değiştirilmedi. Klip oynatılmadı.'],
  plant:['diagnosed','Yaprak damarları ve saksı görünüyor. Dosyanın noktasal ışıkları ve yapraktan geçen renkli ışık tam olarak uygulanmıyor.'],
  scale:['clear','Pozitif ve negatif ölçek sütunları aynı yüzleri, işaretleri ve malzeme sırasını gösteriyor.'],
  normal:['clear','Aynalı normal ve teğet sütunlarında kabartmalar ile metal yansımaları görünür. İlk karede ters yüzey gözlenmedi.'],
  alpha:['clear','Opak yüzey, yumuşak alfa ve üç farklı maske eşiği görünüyor. Arka plandaki çizgiler saydamlığa göre değişiyor.'],
  uv:['diagnosed','Taban ve ışık yayan doku ayrı UV kümeleri istiyor. Yanlış koordinatla çizim yapılmadan model reddedildi.'],
  draco:['diagnosed','Geometri yalnız Draco sıkıştırmasıyla mevcut. Temel üçgen akışı veya bir çözücü gerekiyor.'],
  avocado:['clear','Çekirdek, iç yüzey ve kabuk birbirinden ayrılıyor. İlk karede belirgin doku veya yön kaybı gözlenmedi.'],
  chair:['clear','Dış tampon ve renk dokusu geldi. Mavi koltukta sırt, minder ve kolçaklar açıkça ayrılıyor.'],
  stool:['clear','Alt klasördeki bağımsız dokularla ahşap damarları ve ayak bağlantıları görünüyor.'],
  fern:['diagnosed','Özgün ad Frond hareketini açıyor. İlk ve 32. kareyi rüzgâr raporunda karşılaştırabilirsiniz.'],
  specimen:['diagnosed','Aynı içerik farklı bir adla sabit kaldı. Luma hareketi otomatik açmadı.'],
  missing:['diagnosed','Yan doku yok. Dosya yoluna, malzemeye ve ilgili düğüme bakın.'],
  index:['diagnosed','Pano, 42 numaralı malzemeye başvuruyor. Dosyada yalnız 0 numaralı malzeme var.'],
  required:['diagnosed','Belge geçerli ancak aydınlatmasız malzeme uzantısı zorunlu.'],
  corrupt:['diagnosed','PNG olarak bildirilen baytlar çözülemiyor.'],
}
// Keep the original Q03 review reproducible while allowing a newly reviewed
// capture to exercise M06. Never accept the old warning on a fresh run.
const legacy=check && !raw.rows.find(r=>r.id==='orange').metal.report.features.diffuseTransmissionMaterials
if(!legacy) {
  reviews.orange[1]='Kabuk ve meyve çiziliyor. Renkli ışık geçişi etkin. Kaynak örnekleme ayarları için uyarı var.'
  reviews.plant[1]='Yaprak damarları ve saksı görünüyor. Renkli ışık geçişi etkin. Yerel ışıklar ve iskeletsiz düğüm animasyonu uygulanmıyor.'
}
const names=[...models,...fixed,{id:'fern'},{id:'specimen'}]
assert.equal(raw.schema,1)
assert.deepEqual(raw.rows.map(r=>r.id),names.map(r=>r.id))
assert.equal(new Set(raw.rows.map(r=>r.path)).size,raw.rows.length)
for(const sha of Object.values(raw.builds)) assert.match(sha,/^[0-9a-f]{64}$/)
const frames=join(dest,'frames')
if(!check) mkdirSync(frames,{recursive:true})
function diff(left,right) {
  return JSON.parse(execFileSync('target/release/examples/model_check',['--compare',join(frames,left),join(frames,right)],{encoding:'utf8'}))
}
for(const row of raw.rows) {
  const {id,path,kind,metal,web}=row
  const original=models.find(m=>m.id===id)
  const fixture=fixed.find(m=>m.id===id)
  const expected=original?'model':fixture?'fixture':'wind'
  assert.equal(kind,expected)
  if(original) {
    for(const k of ['name','source','author','license','licenseUrl']) assert.equal(row[k],original[k])
    assert.equal(path,'assets/q03/'+id+'/'+original.files[0].path)
    assert.equal(row.sha256,original.files[0].sha256)
    if(check) {
      const g=metal.report.gpu
      const cells=[g && metal.ms,g && web.ms,g && g.textureBytes/1024,g && g.geometryBytes/1024]
      assert(notes.includes('| ['+row.name+'](index.html#'+id+') | '+cells.map(value).join(' | ')+' |'),id+' ölçüm tablosu güncel değil')
    }
  } else assert.equal(row.sha256,digest(fixture?.bytes ?? readFileSync('assets/nature/fern.glb')))
  assert(path.startsWith('assets/q03/') && !path.includes('..'))
  for(const {ms,report} of [metal,web]) {
    assert(Number.isFinite(ms) && ms>0 && report.schema===1)
    assert.equal(report.path,path)
    assert.equal(report.status,report.issues.some(i=>i.severity==='error')?'error':report.issues.length?'warning':'ok')
    for(const issue of report.issues) assert(issue.code && issue.message && issue.advice && typeof issue.pointer==='string')
    if(report.status==='error') assert.equal(report.gpu,undefined)
    else assert(report.gpu.geometryBytes>0 && report.gpu.textureBytes>0 && report.gpu.triangles>0)
    const code=fixture?.code ?? ({draco:'UNSUPPORTED_REQUIRED_EXTENSION',uv:'UNSUPPORTED_UV_SETS'})[id]
    if(code) assert(report.status==='error' && report.issues.some(i=>i.code===code))
    else assert.notEqual(report.status,'error')
    if(fixture) {
      const issue=report.issues[0]
      assert.equal(issue.code,fixture.code)
      assert.equal(issue.pointer,({missing:'/images/0/uri',index:'/meshes/0/primitives/0/material',
        required:'/extensionsRequired/0',corrupt:'/textures/0'})[id])
      if(id!=='required') assert.equal(issue.nodeName,'Pano')
      if(id!=='index') assert.equal(issue.materialName,'Yüzey')
    }
    if(original) {
      if(['orange','plant'].includes(id)) {
        assert.equal(report.status,'warning')
        const missing=report.issues.some(i=>i.extension==='KHR_materials_diffuse_transmission' && i.materialName)
        assert.equal(missing,legacy)
        if(!legacy) assert.deepEqual(report.features.diffuseTransmissionMaterials,[id==='orange'?0:1])
      } else if(!code) assert.equal(report.status,'ok',id)
    }
    if(kind==='wind') assert(report.issues.some(i=>i.code==='WIND_NAME_DEPENDENT'))
    if(id==='alpha') assert(!report.issues.some(i=>i.code==='WIND_NAME_DEPENDENT'))
  }
  for(const key of ['status','features','issues','gpu']) assert.deepEqual(metal.report[key],web.report[key],id)
  const files={}
  if(metal.report.status!=='error') {
    for(const platform of ['metal','web']) for(const suffix of kind==='wind'?['','-31']:['']) {
      const name=id+'-'+platform+suffix+'.png'
      const file=join(frames,name)
      if(!check) copyFileSync(join(stage,'frames',name),file)
      const bytes=readFileSync(file)
      assert(bytes.readUInt32BE(16)===768 && bytes.readUInt32BE(20)===512)
      files[name]=digest(bytes)
    }
    if(!check) row.comparison=diff(id+'-metal.png',id+'-web.png')
    assert(row.comparison.mae>=0 && row.comparison.mae<1 && row.comparison.peak<=255 && row.comparison.pixels<=768*512)
  }
  // C'nin girdisi salt okunur. Bir sonraki aşama kaynak ve bütün yan dosyaları
  // birlikte doğrulamalı, sonucu yalnız yeni bir dosyaya yazmalı.
  const source={schema:1,inputs:original?original.files.map(f=>({path:f.path,sha256:f.sha256})):[{path:path.split('/').at(-1),sha256:row.sha256}],
    issues:metal.report.issues.map(({code,pointer,extension})=>({code,pointer,...(extension?{extension}:{})})),derivative:null}
  const [outcome,review]=reviews[id]
  if(!check) {
    row.capture=files
    row.outcome=outcome
    row.review=review
    row.sourceRecord=source
  }
  assert.deepEqual(row.sourceRecord,source)
  assert.deepEqual(row.capture,files)
  assert.deepEqual([row.outcome,row.review],[outcome,review])
  assert.equal(row.validation.errors,['missing','index','corrupt'].includes(id)?1:0)
}
if(!check) raw.wind={}
for(const platform of ['metal','web']) {
  const [a,b]=raw.rows.filter(r=>r.kind==='wind')
  assert.equal(a[platform].report.gpu.wind,'Frond')
  assert.equal(b[platform].report.gpu.wind,'off')
  assert.equal(a.sha256,b.sha256)
  if(!check) raw.wind[platform]=['','-31'].map(s=>diff('fern-'+platform+s+'.png','specimen-'+platform+s+'.png'))
  assert.equal(raw.wind[platform].length,2)
  assert(raw.wind[platform].every(pair=>pair.pixels>0))
}
if(!check) writeFileSync(join(dest,'results.json'),JSON.stringify(raw,null,2)+'\n')
console.log('Q03-B · 12 model, 4 kontrol, yeniden adlandırılmış bitki, iki platform ve kaynak kayıtları doğrulandı.')
