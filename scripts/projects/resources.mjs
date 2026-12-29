import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { engine, stat } from './project.mjs'

function fail(code, path, message) {
  throw Object.assign(Error(message + ' · ' + path), { code, path })
}

// join() üst dizinleri sadeleştirmeden ve lstat() sonraki bileşene erişmeden denetle.
export function file(root, name) {
  let current = resolve(root)
  if (typeof name !== 'string' || !stat(current)?.isDirectory()) {
    fail('RESOURCE_PATH', 'Game.json', 'Normal bir dizin ve göreli dosya yolu gerekiyor')
  }
  const parts = name.split('/')
  for (const part of parts) {
    if (!/^[\p{L}\p{N}_-][\p{L}\p{M}\p{N}._ ()-]*$/u.test(part) || /[. ]$/.test(part)) {
      fail('RESOURCE_PATH', name, 'Geçersiz dosya adı')
    }
  }
  for (const [i, part] of parts.entries()) {
    current = join(current, part)
    const info = stat(current)
    if (!info) fail('RESOURCE_MISSING', name, 'Eksik dosya')
    if (i === parts.length - 1 ? !info.isFile() : !info.isDirectory()) {
      fail('RESOURCE_PATH', name, 'Geçersiz dosya türü veya bağlantı')
    }
  }
  return current
}

// src/model_check/{geometry,material}.rs gibi yalnız varsayılan (yoksa ilk)
// sahnenin kullanılan malzemelerine git. Model doğrulaması Q03'te kalır.
function usedMaterials(doc) {
  const active = new Set()
  if (!doc.scenes?.length) {
    for (const m of doc.materials ?? []) active.add(m)
  } else {
    const nodes = new Set(doc.scenes[doc.scene ?? 0].nodes)
    for (const id of nodes) {
      const node = doc.nodes[id]
      for (const child of node.children ?? []) nodes.add(child)
      if (node.mesh === undefined) continue
      for (const primitive of doc.meshes[node.mesh].primitives) {
        if (primitive.material !== undefined) active.add(doc.materials[primitive.material])
      }
    }
  }
  return active
}

function emits(m) {
  return (m.extensions?.KHR_materials_emissive_strength?.emissiveStrength ?? 1)>0 &&
    m.emissiveFactor?.some(channel=>channel>0)
}

function usedImages(doc) {
  const images = new Set()
  for (const m of usedMaterials(doc)) {
    const pbr = m.pbrMetallicRoughness
    const ext = m.extensions
    const coat = ext?.KHR_materials_clearcoat
    const coated = coat?.clearcoatFactor > 0
    const diffuse = ext?.KHR_materials_diffuse_transmission
    const maps = [pbr?.baseColorTexture, pbr?.metallicRoughnessTexture, m.normalTexture,
      m.occlusionTexture, ext?.KHR_materials_transmission?.transmissionTexture,
      ext?.KHR_materials_volume?.thicknessTexture, ext?.LUMA_lightmap?.texture]
    // M06 ile vernik ve etkin emisyon aynı malzemede önceliklidir.
    if (diffuse?.diffuseTransmissionFactor > 0 && !emits(m) && !coated) {
      maps.push(diffuse.diffuseTransmissionTexture, diffuse.diffuseTransmissionColorTexture)
    } else {
      maps.push(m.emissiveTexture)
    }
    if (coated) maps.push(coat.clearcoatTexture, coat.clearcoatRoughnessTexture)
    for (const map of maps) if (map) images.add(doc.images[doc.textures[map.index].source])
  }
  return images
}

function modelData(path, source, select) {
  let bytes = readFileSync(source)
  if (bytes.toString('utf8', 0, 4) === 'glTF') {
    if (bytes.length < 20 || bytes.readUInt32LE(4) !== 2 || bytes.readUInt32LE(8) !== bytes.length ||
        bytes.toString('utf8', 16, 20) !== 'JSON' || bytes.readUInt32LE(12) % 4 ||
        bytes.readUInt32LE(12) > bytes.length - 20) {
      fail('INVALID_GLB', path, 'GLB başlığı veya JSON uzunluğu geçersiz')
    }
    bytes = bytes.subarray(20, 20 + bytes.readUInt32LE(12))
  }
  try {
    const doc = JSON.parse(new TextDecoder('utf8', { fatal: true }).decode(bytes))
    if (doc.asset.version !== '2.0') throw Error()
    return select(doc)
  } catch {
    fail('GLTF_PARSE', path, 'glTF 2.0 kaynakları okunamadı. model:check ile denetleyin')
  }
}

export function sidecars(path,source){
  const entries=modelData(path,source,doc=>[...(doc.buffers??[]),...usedImages(doc)])
  const names = []
  for (const entry of entries) {
    if (!entry || (entry.uri !== undefined && typeof entry.uri !== 'string')) {
      fail('RESOURCE_PATH', path, 'Yan dosya URI değeri geçersiz')
    }
    const { uri } = entry
    if (uri === undefined || uri.startsWith('data:')) continue
    // src/assets.rs yalnız boşluk için %20 kabul eder. Üst dizinleri çözme.
    const local = uri.replaceAll('%20', ' ').split('/').filter(part => part !== '.').join('/')
    names.push(dirname(path) + '/' + local)
  }
  return names
}

export const sceneFile = name => 'scenes/'+name+'.luma.scene.json'

// Game.json açık bir liste verir. Dizini taramak taslakları da dağıtırdı.
export function readScenes(project,manifest) {
  const scenes=Object.create(null), seen=new Set()
  if (manifest.scenes===undefined) return scenes
  if (!Array.isArray(manifest.scenes) || manifest.scenes.length>128)
    fail('SCENE_LIST','Game.json','scenes en fazla 128 sahne adı içermeli')
  let total=0
  for (const name of manifest.scenes) {
    if (typeof name!=='string' || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,79}$/.test(name) || seen.has(name.toLowerCase()))
      fail('SCENE_NAME','Game.json','Geçersiz veya yinelenen sahne adı')
    seen.add(name.toLowerCase())
    const path=sceneFile(name), source=file(project,path), size=stat(source).size
    total+=size
    if (size>4194304 || total>16777216) fail('SCENE_SIZE',path,'Sahne veya toplam belge sınırı aşıldı')
    try { scenes[name]=new TextDecoder('utf8',{fatal:true}).decode(readFileSync(source)) }
    catch { fail('SCENE_TEXT',path,'UTF-8 metin gerekli') }
  }
  return scenes
}

export function validateScenes(project,manifest,scenes=readScenes(project,manifest)) {
  if (!Object.keys(scenes).length && manifest.input===undefined) return {}
  // Oyuncu ve editörle aynı Rust denetimi. Komutu yalnız motor kökünde çalıştır.
  const result=spawnSync('cargo',['run','--release','--locked','--quiet','--bin','luma-scene-check'],{
    cwd:engine,input:JSON.stringify({...scenes,$input:manifest.input}),encoding:'utf8',maxBuffer:16*1024*1024,
    env:{...process.env,CARGO_TARGET_DIR:join(engine,'target')},
  })
  if (result.status!==0) fail('SCENE_DOCUMENT','Game.json',result.stderr?.trim().split('\n').at(-1)||'Sahne denetlenemedi')
  const report=JSON.parse(result.stdout)
  const files=new Set(manifest.assets.map(entry=>entry?.path))
  const emitters=new Map()
  for (const [name,{assets}] of Object.entries(report)) {
    for (const path of assets) if (!files.has(path)) {
      fail('SCENE_ASSET',sceneFile(name),'Model veya ses Game.json içinde bulunamadı · '+path)
    }
    // The validated scene cannot reference files outside its manifest. A
    // typo or a renamed material must not result in silently disabled lamps.
    for(const {vehicle:v,id} of JSON.parse(scenes[name]).nodes){
      if(!v?.lamps)continue
      const body=[v.chassis,...(v.panels??[]).flatMap(p=>[p.model,p.upperModel])].filter(Boolean)
      const names=new Set()
      for(const path of body){
        if(!emitters.has(path))emitters.set(path,modelData(path,file(project,path),
          doc=>new Set([...usedMaterials(doc)].filter(emits).map(m=>m.name))))
        for(const m of emitters.get(path))names.add(m)
      }
      for(const role of ['brake','reverse'])for(const key of v.lamps[role]?.materials??[]){
        if(!names.has(key))fail('SCENE_LAMP',sceneFile(name),id+' · Işıklı malzeme bulunamadı · '+key)
      }
    }
  }
  return report
}

export function resources(project, manifest) {
  const files = new Map()
  const occupied = new Map()
  // Aynı isimle farklı dizinler de harf büyüklüğüne duyarsız diskte birleşebilir.
  function reserve(path) {
    let prefix = ''
    for (const part of path.split('/')) {
      prefix += (prefix ? '/' : '') + part
      const key = prefix.normalize('NFC').toLowerCase()
      const slot = prefix === path ? prefix : prefix + '/'
      if (occupied.has(key) && (occupied.get(key) !== slot || prefix === path)) {
        fail('RESOURCE_CONFLICT', path, 'Paket yolu çakışıyor')
      }
      occupied.set(key, slot)
    }
  }
  function add(path, base = project, from = path) {
    reserve(path)
    const source = file(base, from)
    files.set(path, source)
    return source
  }
  reserve('licenses/runtime.txt')
  add('licenses/audio/THIRD-PARTY.txt', engine)
  add('licenses/physics/THIRD-PARTY.txt', engine)
  add('licenses/sky/LICENSE.md', engine, 'assets/sky/LICENSE.md')
  const notices = new Set()
  function notice(path) {
    if (notices.has(path)) return
    const bytes = readFileSync(add(path))
    let content
    try {
      content = new TextDecoder('utf8', { fatal: true }).decode(bytes)
    } catch {
      fail('LICENSE_TEXT', path, 'Lisans bildirimi UTF-8 metin olmalı')
    }
    if (content.includes('\0')) fail('LICENSE_TEXT', path, 'Lisans bildirimi UTF-8 metin olmalı')
    if (!content.trim()) fail('LICENSE_EMPTY', path, 'Boş lisans bildirimi')
    notices.add(path)
  }
  notice('NOTICE.md')
  for (const name of Object.keys(validateScenes(project,manifest))) add(sceneFile(name))
  // Eski Kehribar projesinde tüm varlıklar NOTICE.md içinde kayıtlı.
  const legacy = manifest.schema === undefined
  for (const entry of manifest.assets) {
    const path = legacy ? entry : entry?.path
    if (typeof path !== 'string' || !path.startsWith('assets/')) {
      fail('RESOURCE_PATH', 'Game.json', 'Varlıklar assets/ altında olmalı')
    }
    if (!legacy) {
      if (typeof entry.license !== 'string' || !entry.license.startsWith('licenses/')) {
        fail('LICENSE_REQUIRED', path, 'Varlık ve yan dosyaları için licenses/ altında bir bildirim belirtin')
      }
      notice(entry.license)
    }
    add(path)
  }
  // İki model aynı tamponu veya resmi kullanabilir. Listeye yalnız bir kez girer.
  for (const [path, source] of [...files]) {
    if (!path.startsWith('assets/') || !/\.(gltf|glb)$/i.test(path)) continue
    for (const sidecar of sidecars(path, source)) if (!files.has(sidecar)) add(sidecar)
  }
  return files
}
