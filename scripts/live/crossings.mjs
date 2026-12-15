// H08 · Sabit adımda aynı oyun paketlerini ve aynı kamerayı iki yapıda oynat.
// Bu ölçüm GPU'yu bekler. Canlı FPS ölçümü ayrı tutulur.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { gzipSync, gunzipSync } from 'node:zlib'
import { numbers } from './stats.mjs'

const [action,src,dst] = process.argv.slice(2)
const routes = ['walk','orbit']
const platforms = ['metal','web']
const read = path => readFileSync(path,'utf8')
const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex')
const history = route => numbers(read('output/gi-cache/'+route+'-cache.tsv'))
const shifts = route => history(route).filter(r=>r.moved && r.frame>0).map(r=>r.frame)
assert.equal(shifts('walk').length,14)
assert.equal(shifts('orbit').length,0)
// Açılışı sayma. Ardışık iki geçiş için paylaşılan kareyi yalnız bir kez al.
const walk = [...new Set([31, ...shifts('walk').flatMap(n=>[n-1,n,n+1,n+2]), 546])]
const selected = { walk, orbit:[31,65,105,125,140,150,158,167,176,187,200,215,264] }
const png = frame => String(frame).padStart(3,'0')+'.png'

function capture(build, dir) {
  assert(build && dir,'--capture YAPI YENİ_DİZİN')
  assert(!existsSync(dir),'Yeni bir çıktı dizini seçin')
  const files = ['distance_check','luma.js','luma_bg.wasm']
  const signatures = () => Object.fromEntries(['dist/game.js',...files].map(file =>
    [file, hash(file==='dist/game.js'?file:join(build,file))]))
  const manifest = signatures()
  mkdirSync(dir,{recursive:true})
  const env = {...process.env, LUMA_IMAGE_BUILD:resolve(build), LUMA_GI_STATS:'1'}
  for (const route of routes) {
    const args = ['scripts/walk-motion.mjs',join(dir,route),'--preview']
    if (route==='orbit') args.push('--orbit')
    execFileSync(process.execPath,args,{
      stdio:'inherit',env:{...env,LUMA_PREVIEW_FRAMES:JSON.stringify(selected[route])},
    })
  }
  execFileSync(process.execPath,['scripts/live/compare-images.mjs','--capture',...routes.map(r=>join(dir,r))],
    {stdio:'inherit',env})
  assert.deepEqual(signatures(),manifest,'Çekim sırasında oyuncu değişti')
  writeFileSync(join(dir,'build.json'),JSON.stringify(manifest,null,2)+'\n')
}

// Ham görseller çalışma klasöründe kalır. Arşivde çözülen piksellerin
// imzaları, fark değerleri, sabit adım GI kararları ve girdi kimlikleri var.
function report(root, out, check) {
  const archive = join(out,'images.json.gz')
  const raw = check ? JSON.parse(gunzipSync(readFileSync(archive))) : {}
  const files = new Map()
  function load(file) {
    if (!check) raw[file] = read(join(root,file))
    assert(raw[file], 'Eksik ölçüm · '+file)
    return raw[file]
  }
  function add(file,obj) {
    const keys = Object.keys(obj).join('\t')
    if (!files.has(file)) files.set(file,[keys])
    const lines = files.get(file)
    assert.equal(lines[0],keys)
    lines.push(Object.values(obj).join('\t'))
  }
  const variants = ['base','new']
  if (check ? raw['repeat/build.json'] : existsSync(join(root,'repeat'))) variants.push('repeat')
  const builds = {}
  const inputs = {}
  let pose
  const live = join(out,'../records.json.gz')
  const traces = existsSync(live) && JSON.parse(gunzipSync(readFileSync(live)))
  for (const version of variants) {
    const manifest = builds[version] = JSON.parse(load(version+'/build.json'))
    assert.equal(manifest['dist/game.js'],builds.base['dist/game.js'])
    if (version==='repeat') assert.deepEqual(manifest,builds.new)
    if (version==='new') {
      assert.notEqual(manifest.distance_check,builds.base.distance_check)
      assert.notEqual(manifest['luma_bg.wasm'],builds.base['luma_bg.wasm'])
    }
    const trial = version==='repeat'?'new':version
    const hashes = traces && JSON.parse(traces[trial+'/web-1/run.json']).hashes
    if (hashes) {
      for (const file of ['luma.js','luma_bg.wasm','dist/game.js']) {
        assert.equal(manifest[file],hashes[file],'Canlı turdan farklı yapı · '+file)
      }
    }
    for (const route of routes) {
      const prefix = version+'/'+route+'/'
      const {wasm,input,frames} = JSON.parse(load(prefix+'web-images.json'))
      assert.equal(wasm,manifest['luma_bg.wasm'])
      assert.deepEqual(frames,selected[route].map(png))
      assert.equal(!!input['view.bin'],route==='orbit')
      assert(input['packets.bin'] && input['assets/animation/walker.glb'])
      assert.deepEqual(input,inputs[route]??=input,'Paket, kamera veya model imzası değişti')
      if (hashes) for (const [file,id] of Object.entries(input)) {
        if (file.startsWith('assets/')) assert.equal(hashes[file],id,file)
      }
      const expected = history(route)
      for (const platform of platforms) {
        const skin = JSON.parse(load(prefix+platform+'-skin.json'))
        assert(skin[0]>0 && skin[1]>0)
        assert.deepEqual(skin,pose??=skin)
        const rows = numbers(load(prefix+(platform==='metal'?'gi.tsv':'web-gi.tsv')))
        assert.equal(rows.length,route==='walk'?547:265)
        for (const [frame,r] of rows.entries()) {
          assert.equal(r.frame,frame)
          assert.equal(r.moved,expected[frame].moved,[version,platform,route,frame].join(' '))
          assert([r.changed,r.reuse,r.record].every(x=>x===0 || x===1))
          assert(r.static>0 && r.live>0 && r.bytes>=0 && r.bytes<=64*1024*1024)
          if (r.reuse) {
            assert(r.samples>0 && (version==='base'?8+r.samples*40:16+r.samples*44)<=r.bytes)
          }
          if (frame && r.moved) {
            // Sabit adımda GPU tamamlandı. Her komşu adım bir yama kullanmalı.
            if (version==='base') assert(!r.reuse && !r.record)
            else assert(r.reuse && r.record)
          }
        }
        assert(rows.some(r=>r.reuse))
        const count = key => rows.filter(r=>r[key]).length
        add('steps',{version,platform,route,frames:rows.length,crossings:count('moved')-1,
          record:count('record'),reuse:count('reuse'),both:rows.filter(r=>r.record&&r.reuse).length,
          max_bytes:Math.max(...rows.map(r=>r.bytes))})
      }
    }
  }

  for (const version of variants.slice(1)) for (const platform of platforms) {
    const before = version==='new'?'base':'new'
    const samples = [], jumps = []
    for (const route of routes) {
      const key = [version,platform,route].join('-')+'.tsv'
      if (!check) raw[key] = execFileSync(process.execPath,
        ['scripts/live/compare-images.mjs','--local',platform,join(root,before,route),join(root,version,route)],
        {encoding:'utf8',stdio:['ignore','pipe','inherit']})
      const [head,...lines] = raw[key].trimEnd().split('\n')
      const fields = head.split('\t')
      assert.equal(lines.length,selected[route].length)
      const moved = shifts(route)
      for (const [i,line] of lines.entries()) {
        const values = line.split('\t')
        assert.equal(values.length,fields.length)
        const row = Object.fromEntries(fields.map((k,j)=>[k,values[j]]))
        const frame = +row.frame
        assert.equal(frame,selected[route][i])
        assert.equal(row.temporal_mae_rgb==='NA',i===0)
        const elapsed = i ? frame-selected[route][i-1] : 'NA'
        if (i) assert(+row.temporal_mae_rgb>=0 && +row.temporal_mae_rgb<=510)
        if (moved.includes(frame)) {
          // Geçiş anında gerçekten ardışık iki karenin değişimini kıyasla.
          assert.equal(elapsed,1)
          jumps.push(+row.temporal_mae_rgb)
        }
        assert([row.sha256_rgba_before,row.sha256_rgba_after].every(v=>/^[0-9a-f]{64}$/.test(v)))
        assert(+row.mae_rgb>=0 && +row.peak_rgba<=255)
        assert(+row.tile_mae_rgb>=0 && +row.tile_mae_rgb<=+row.peak_rgba)
        if (+row.peak_rgba) {
          assert(+row.peak_x>=0 && +row.peak_x<1920 && +row.peak_y>=0 && +row.peak_y<1080)
          const a = Buffer.from(row.before_rgba,'hex'), b = Buffer.from(row.after_rgba,'hex')
          assert(a.length===4 && b.length===4)
          assert.equal(Math.max(...a.map((v,j)=>Math.abs(v-b[j]))),+row.peak_rgba)
        }
        assert(+row.changed_pixels<=1920*1080 && +row.changed_pixels>=+row.gt3 &&
          +row.gt3>=+row.gt10 && +row.gt10>=+row.gt32 && +row.gt32>=0)
        // 467. adım hem 465+2 hem de 468-1. İki ilişkisini de sakla.
        const shiftsNear = moved.filter(n=>frame-n>=-1 && frame-n<=2)
        const mark = shiftsNear.map(n=>n+'/'+(frame-n)).join(',') || 'NA'
        add('images',{version,platform,route,grid_and_offset:mark,step_delta:elapsed,...row})
        samples.push(row)
      }
    }
    assert.equal(jumps.length,14)
    const sum = field => samples.reduce((n,r)=>n+(r[field]==='NA'?0:+r[field]),0)
    add('summary',{version,platform,pairs:samples.length,
      mae_rgb:(sum('mae_rgb')/samples.length).toFixed(9),
      peak_rgba:Math.max(...samples.map(r=>+r.peak_rgba)),
      max_tile_mae_rgb:Math.max(...samples.map(r=>+r.tile_mae_rgb)),changed_pixels:sum('changed_pixels'),
      gt3:sum('gt3'),gt10:sum('gt10'),gt32:sum('gt32'),
      temporal_mae_rgb:(sum('temporal_mae_rgb')/(samples.length-routes.length)).toFixed(9),
      crossing_mae_rgb:(jumps.reduce((a,b)=>a+b)/jumps.length).toFixed(9),
      max_crossing_mae_rgb:Math.max(...jumps)})
  }
  // Archive one real crossing as a directly viewable pair. The other
  // comparisons retain measured differences and decoded pixel hashes.
  if (!check) mkdirSync(out,{recursive:true})
  for (const v of ['base','new']) {
    const name=v==='base'?'h07.png':'h08.png'
    const dest=join(out,name)
    if (!check) {
      writeFileSync(dest,readFileSync(join(root,v,'walk/metal/284.png')))
      raw[name]=hash(dest)
    }
    assert.equal(hash(dest),raw[name])
  }
  if (!check) {
    writeFileSync(archive,gzipSync(JSON.stringify(raw),{level:9}))
  }
  for (const [name,lines] of files) {
    const file=join(out,name+'.tsv')
    const text=lines.join('\n')+'\n'
    if (check) assert(read(file)===text,'Güncel olmayan kayıt · '+file)
    else writeFileSync(file,text)
  }
  console.log('H08 · 812 sabit adım ve 14 bölge geçişi ·',files.get('images').length-1,
    'görüntü çifti ·',check?'arşivle eşleşiyor':'rapor yazıldı')
}

if (action==='--capture') capture(src,dst)
else if (action==='--report' && src) report(src,dst||'output/scroll/quality',false)
else if (action==='--check') report(null,src||'output/scroll/quality',true)
else throw Error('--capture YAPI DİZİN / --report KÖK [ÇIKTI] / --check [ÇIKTI]')
