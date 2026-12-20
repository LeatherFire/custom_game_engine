// H08 / H11 / H12 · Sabit adımda aynı oyun paketlerini ve aynı kamerayı iki yapıda oynat.
// Bu ölçüm GPU'yu bekler. Canlı FPS ölçümü ayrı tutulur.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { gzipSync, gunzipSync } from 'node:zlib'
import { numbers } from './stats.mjs'

const args = process.argv.slice(2)
const contribution = args[0]==='--contribution'
const coverage = contribution || args[0]==='--coverage'
const reflection = coverage || args[0]==='--reflection'
if (reflection) args.shift()
const [action,src,dst] = args
const output = contribution ? 'output/reflection-contribution/quality' : coverage ? 'output/reflection-coverage/quality' : reflection ? 'output/reflection-cost/quality' : 'output/scroll/quality'
const platforms = ['metal','web']
const read = path => readFileSync(path,'utf8')
const hash = path => createHash('sha256').update(readFileSync(path)).digest('hex')
const history = route => numbers(read('output/gi-cache/'+route+'-cache.tsv'))
const shifts = route => history(route).filter(r=>r.moved && r.frame>0).map(r=>r.frame)
function crossings() {
  assert.equal(shifts('walk').length,14)
  assert.equal(shifts('orbit').length,0)
  // Açılışı sayma. Ardışık iki geçiş için paylaşılan kareyi yalnız bir kez al.
  return [...new Set([31, ...shifts('walk').flatMap(n=>[n-1,n,n+1,n+2]), 546])]
}
const orbit = [31,65,105,125,140,150,158,167,176,187,200,215,264]
// 11,425 s sabit adımda 805 ile 806 arasına düşüyor. Dönüşün önünü,
// sonunu, basamakları, teması, yürüyüşü ve ikinci sahneyi de kapsa.
const turn = Array.from({length:19},(_,i)=>794+i)
const nearGap = [805,806]
const selected = reflection ? {
  live:[120,180,260,360,450,490,555,600,665,700,750,780,...turn,840,870,912],
  car:orbit,
} : {walk:crossings(),orbit}
const routes = Object.keys(selected)
const png = frame => String(frame).padStart(3,'0')+'.png'
const routeMs = (route,frame) => route==='live' ? ((frame-120)*1000/60).toFixed(3) : 'NA'

function capture(build, dir) {
  assert(build && dir,'--capture YAPI YENİ_DİZİN')
  assert(!existsSync(dir),'Yeni bir çıktı dizini seçin')
  const files = ['distance_check','luma.js','luma_bg.wasm']
  const inputs = reflection ? ['dist/game.js','scripts/live/route.tsv'] : ['dist/game.js']
  const signatures = () => Object.fromEntries([...inputs,...files].map(file =>
    [file, hash(inputs.includes(file)?file:join(build,file))]))
  const manifest = signatures()
  mkdirSync(dir,{recursive:true})
  const env = {...process.env, LUMA_IMAGE_BUILD:resolve(build), LUMA_GI_STATS:'1'}
  if (reflection) env.LUMA_REFLECTION_STATS = '1'
  for (const route of routes) {
    const args = ['scripts/walk-motion.mjs',join(dir,route),'--preview']
    if (route==='orbit' || route==='car') args.push('--orbit')
    if (route==='car') args.push('--car')
    if (route==='live') args.push('--live-route')
    execFileSync(process.execPath,args,{
      stdio:'inherit',env:{...env,LUMA_PREVIEW_FRAMES:JSON.stringify(selected[route])},
    })
  }
  execFileSync(process.execPath,['scripts/live/compare-images.mjs','--capture',...routes.map(r=>join(dir,r))],
    {stdio:'inherit',env})
  assert.deepEqual(signatures(),manifest,'Çekim sırasında oyuncu değişti')
  writeFileSync(join(dir,'build.json'),JSON.stringify(manifest,null,2)+'\n')
}

// Metal bütün sayaçları, WebGPU aynı sayaçların yalnız iki maskesini verir.
// Otomobilde geometri ve ışık sabitse bir kare hiç kayıt gerektirmeyebilir.
function reflectionSteps(tsv, platform, route) {
  const rows = numbers(tsv)
  assert.equal(rows.length,selected[route].at(-1)+1)
  for (const [frame,r] of rows.entries()) {
    assert.equal(r.frame,frame)
    assert([r.drawn,r.moved].every(v=>Number.isInteger(v) && v>=0 && v<=63))
    if (r.moved) assert(r.drawn===63 && r.moved===63)
    if (platform==='web') continue
    assert.equal(r.drawn,r.cold|r.moved|r.posed|r.prior|r.changed|r.fallback)
    assert([r.input,r.clipped,r.submitted].every(v=>Number.isSafeInteger(v) && v>=0))
    assert(r.submitted<=r.clipped && r.clipped<=r.input)
    assert(!r.submitted || r.drawn)
    assert(r.relit===63 || (route==='car' && !r.relit && !r.drawn))
  }
  assert.equal(rows[0].drawn,63)
  if (route==='live') assert(rows.some(r=>r.moved))
  return rows
}

// Tüm sabit adımları say. Çakışan alt kümeler ayrıca raporlanır.
// Yüzlere gönderilen üçgenler ölçülür. Canlı GPU süreleri ayrı tutulur.
function triangles(add, route, version, before, after) {
  const groups = {all:before}
  const sameMask = r=>r.drawn===after[r.frame].drawn
  if (route==='live') {
    groups.route = before.slice(120,-1) // 0 <= t < 13,2 s
    groups.same_mask = groups.route.filter(sameMask)
    groups.center_moved = groups.route.filter(r=>r.moved)
    groups.center_fixed = groups.route.filter(r=>!r.moved)
    groups.turn = turn.map(frame=>before[frame])
    groups.near_11425_ms = nearGap.map(frame=>before[frame])
  }
  for (const [group,rows] of Object.entries(groups)) {
    assert(rows.length)
    const sum = (run,key) => rows.reduce((n,r)=>n+run[r.frame][key],0)
    const first = sum(before,'submitted'), last = sum(after,'submitted')
    const saved = first-last
    add('triangles',{version,platform:'metal',route,group,frames:rows.length,
      drawn_before:rows.filter(r=>r.drawn).length,drawn_after:rows.filter(r=>after[r.frame].drawn).length,
      mask_changes:rows.length-rows.filter(sameMask).length,centers:rows.filter(r=>r.moved).length,
      input_before:sum(before,'input'),input_after:sum(after,'input'),
      clipped_before:sum(before,'clipped'),clipped_after:sum(after,'clipped'),
      submitted_before:first,submitted_after:last,saved,
      saved_pct:first?(100*saved/first).toFixed(5):'NA',
      fewer:rows.filter(r=>after[r.frame].submitted<r.submitted).length,
      more:rows.filter(r=>after[r.frame].submitted>r.submitted).length})
  }
}

function differences(samples) {
  const sum = field => samples.reduce((n,r)=>n+(r[field]==='NA'?0:+r[field]),0)
  const intervals = samples.filter(r=>r.temporal_mae_rgb!=='NA').length
  return {pairs:samples.length,mae_rgb:(sum('mae_rgb')/samples.length).toFixed(9),
    peak_rgba:Math.max(...samples.map(r=>+r.peak_rgba)),
    max_tile_mae_rgb:Math.max(...samples.map(r=>+r.tile_mae_rgb)),changed_pixels:sum('changed_pixels'),
    gt3:sum('gt3'),gt10:sum('gt10'),gt32:sum('gt32'),
    temporal_mae_rgb:(sum('temporal_mae_rgb')/intervals).toFixed(9)}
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
  if (reflection && !contribution) assert(variants.includes('repeat'),'Yansıma için yeni yapının ikinci çekimi gerekli')
  const builds = {}
  const inputs = {}
  const work = {}, hashesAfter = {}
  let pose
  const live = join(out,'../records.json.gz')
  const traces = existsSync(live) && JSON.parse(gunzipSync(readFileSync(live)))
  const carTraces = contribution ? traces : coverage && JSON.parse(gunzipSync(readFileSync(join(out,'../car-records.json.gz'))))
  if (coverage) assert(traces,'Çam Geçidi arşivi eksik')
  for (const version of variants) {
    const manifest = builds[version] = JSON.parse(load(version+'/build.json'))
    assert.equal(manifest['dist/game.js'],builds.base['dist/game.js'])
    if (reflection) assert.equal(manifest['scripts/live/route.tsv'],hash('scripts/live/route.tsv'))
    if (version==='repeat') assert.deepEqual(manifest,builds.new)
    if (version==='new') {
      assert.notEqual(manifest.distance_check,builds.base.distance_check)
      assert.notEqual(manifest['luma_bg.wasm'],builds.base['luma_bg.wasm'])
    }
    const trial = version==='repeat'?'new':version
    const hashes = traces && JSON.parse(traces[(contribution?'walk/':'')+trial+'/web-1/run.json']).hashes
    if (hashes) {
      for (const file of Object.keys(manifest).filter(f=>f!=='distance_check')) {
        assert.equal(manifest[file],hashes[file],'Canlı turdan farklı yapı · '+file)
      }
    }
    for (const route of routes) {
      const prefix = version+'/'+route+'/'
      const {wasm,input,frames} = JSON.parse(load(prefix+'web-images.json'))
      assert.equal(wasm,manifest['luma_bg.wasm'])
      assert.deepEqual(frames,selected[route].map(png))
      assert.equal(!!input['view.bin'],route!=='walk')
      assert(input['packets.bin'] && input[route==='car'?'assets/car/concept.glb':'assets/animation/walker.glb'])
      assert.deepEqual(input,inputs[route]??=input,'Paket, kamera veya model imzası değişti')
      const assets = route==='car' ? carTraces && JSON.parse(carTraces[(contribution?'car/':'')+trial+'/web-1/run.json']).hashes : hashes
      if (assets) {
        assert.equal(assets['luma_bg.wasm'],wasm)
        assert.equal(assets['dist/game.js'],manifest['dist/game.js'])
        for (const [file,id] of Object.entries(input)) {
          if (file.startsWith('assets/')) assert.equal(assets[file],id,file)
        }
      }
      const expected = !reflection && history(route)
      for (const platform of platforms) {
        if (route!=='car') {
          const skin = JSON.parse(load(prefix+platform+'-skin.json'))
          assert(skin[0]>0 && skin[1]>0)
          assert.deepEqual(skin,pose??=skin)
        }
        const path = prefix+(platform==='metal'?'':'web-')
        const rows = numbers(load(path+'gi.tsv'))
        assert.equal(rows.length,selected[route].at(-1)+1)
        for (const [frame,r] of rows.entries()) {
          assert.equal(r.frame,frame)
          if (expected) assert.equal(r.moved,expected[frame].moved,[version,platform,route,frame].join(' '))
          assert([r.moved,r.changed,r.reuse,r.record].every(x=>x===0 || x===1))
          assert(r.bytes>=0 && r.bytes<=64*1024*1024)
          if (route==='car') assert(r.static>=0 && r.live>=0)
          else assert(r.static>0 && r.live>0)
          if (r.reuse) {
            assert(r.samples>0 && (!reflection && version==='base'?8+r.samples*40:16+r.samples*44)<=r.bytes)
          }
          if (!reflection && frame && r.moved) {
            // Sabit adımda GPU tamamlandı. Her komşu adım bir yama kullanmalı.
            if (version==='base') assert(!r.reuse && !r.record)
            else assert(r.reuse && r.record)
          }
        }
        if (route!=='car') assert(rows.some(r=>r.reuse))
        assert(rows[0].static>0 && rows[0].moved)
        const faces = reflection && reflectionSteps(load(path+'reflections.tsv'),platform,route)
        if (reflection) {
          // Yeni eleme çizim maskesini değiştirebilir. Rota ve merkezler sabit.
          const key = '/'+platform+'/'+route
          const base = work['base'+key]
          if (base) for (const [i,r] of rows.entries()) {
            assert.equal(r.moved,base.rows[i].moved,'Bölge değişti · '+key+' '+i)
            assert.equal(faces[i].moved,base.faces[i].moved,'Merkez değişti · '+key+' '+i)
          }
          if (coverage && base) assert.deepEqual(faces,base.faces,'H12 yüz seçimlerini değiştirdi · '+key)
          if (version==='repeat') assert.deepEqual(faces,work['new'+key].faces,'Yansıma tekrarı · '+key)
          work[version+key] = {rows,faces}
        }
        const count = key => rows.filter(r=>r[key]).length
        add('steps',{version,platform,route,frames:rows.length,crossings:count('moved')-1,
          record:count('record'),reuse:count('reuse'),both:rows.filter(r=>r.record&&r.reuse).length,
          max_bytes:Math.max(...rows.map(r=>r.bytes)),
          ...reflection && {draws:faces.filter(r=>r.drawn).length,centers:faces.filter(r=>r.moved).length,
            full_draws:faces.filter(r=>r.drawn===63).length}})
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
      const suffix = '/'+platform+'/'+route
      const trace = work[version+suffix], previous = work[before+suffix]
      const scene = []
      if (reflection && platform==='metal') triangles(add,route,version,previous.faces,trace.faces)
      const moved = reflection ? trace.rows.filter(r=>r.moved && r.frame).map(r=>r.frame) : shifts(route)
      for (const [i,line] of lines.entries()) {
        const values = line.split('\t')
        assert.equal(values.length,fields.length)
        const row = Object.fromEntries(fields.map((k,j)=>[k,values[j]]))
        const frame = +row.frame
        assert.equal(frame,selected[route][i])
        assert.equal(row.temporal_mae_rgb==='NA',i===0)
        const elapsed = i ? frame-selected[route][i-1] : 'NA'
        if (i) assert(+row.temporal_mae_rgb>=0 && +row.temporal_mae_rgb<=510)
        if (reflection ? elapsed===1 : moved.includes(frame)) {
          // H08 bölge geçişi ve H11 kamera dönüşünde ardışık adımlar.
          assert.equal(elapsed,1)
          jumps.push(+row.temporal_mae_rgb)
        }
        assert([row.sha256_rgba_before,row.sha256_rgba_after].every(v=>/^[0-9a-f]{64}$/.test(v)))
        const id = [platform,route,frame].join('/')
        if (version==='repeat') assert.equal(row.sha256_rgba_before,hashesAfter[id])
        else hashesAfter[id] = row.sha256_rgba_after
        assert.equal(row.sha256_rgba_before===row.sha256_rgba_after,+row.changed_pixels===0)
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
        let extra
        if (reflection) {
          const face = trace.faces[frame]
          const old = previous.faces[frame]
          const gi = trace.rows[frame]
          if (route==='live' && nearGap.includes(frame)) {
            assert(face.moved===63 && face.drawn===63 && gi.reuse)
          }
          extra = {route_ms:routeMs(route,frame),gi_record:gi.record,gi_reuse:gi.reuse,
            reflection_moved:face.moved,drawn_before:old.drawn,drawn_after:face.drawn,
            submitted_before:old.submitted??'NA',submitted_after:face.submitted??'NA',
            saved:platform==='metal'?old.submitted-face.submitted:'NA'}
        }
        add('images',{version,platform,route,...extra,grid_and_offset:mark,step_delta:elapsed,...row})
        scene.push(row)
      }
      if (reflection) add('scenes',{version,platform,route,...differences(scene)})
      if (coverage && route==='car') {
        // Both renderers show the car at 31..140. At sample 150 the orbit
        // has reached the courtyard wall. Never count that as visible paint.
        const visible=scene.filter(r=>+r.frame<=140)
        assert.equal(visible.length,5)
        add('car',{version,platform,view:'visible',...differences(visible)})
        const blocked=scene.slice(visible.length)
        add('car',{version,platform,view:'wall',...differences(
          blocked.map((r,i)=>i?r:{...r,temporal_mae_rgb:'NA'}))})
      }
      samples.push(...scene)
    }
    assert.equal(jumps.length,reflection?turn.length-1:14)
    const metric = reflection ? 'consecutive_mae_rgb' : 'crossing_mae_rgb'
    add('summary',{version,platform,...differences(samples),
      [metric]:(jumps.reduce((a,b)=>a+b)/jumps.length).toFixed(9),
      ['max_'+metric]:Math.max(...jumps)})
  }
  // Diğer karelerin farkları ve piksel imzaları arşivde kalır.
  if (!check) mkdirSync(out,{recursive:true})
  for (const v of ['base','new']) {
    const name = (contribution ? ['h11','h12b'] : coverage ? ['h11','h12'] : reflection ? ['h08','h11'] : ['h07','h08'])[v==='base'?0:1]+'.png'
    const dest=join(out,name)
    if (!check) {
      const sample = reflection ? 'live/metal/806.png' : 'walk/metal/284.png'
      writeFileSync(dest,readFileSync(join(root,v,sample)))
      raw[name]=hash(dest)
    }
    assert.equal(hash(dest),raw[name])
    if (coverage) {
      const paint = 'car-'+name
      const path = join(out,paint)
      if (!check) {
        writeFileSync(path,readFileSync(join(root,v,'car/metal/105.png')))
        raw[paint]=hash(path)
      }
      assert.equal(hash(path),raw[paint])
    }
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
  const label = reflection ? (contribution?'H12-B':coverage?'H12':'H11')+' · 1178 sabit adım ve 2 sahne ·' : 'H08 · 812 sabit adım ve 14 bölge geçişi ·'
  console.log(label,files.get('images').length-1,
    'görüntü çifti ·',check?'arşivle eşleşiyor':'rapor yazıldı')
}

if (action==='--capture') capture(src,dst)
else if (action==='--report' && src) report(src,dst||output,false)
else if (action==='--check') report(null,src||output,true)
else throw Error('[--reflection|--coverage|--contribution] --capture YAPI DİZİN / --report KÖK [ÇIKTI] / --check [ÇIKTI]')
