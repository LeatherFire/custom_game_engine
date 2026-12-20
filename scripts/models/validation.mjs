// Q03 · Doğrulayıcı geliştirme klasörüne kurulur. Oyuncu paketine girmez.
import { lstatSync, readFileSync, realpathSync } from 'node:fs'
import { basename, dirname, join } from 'node:path'

function relativeName(uri) {
  if (typeof uri !== 'string' || /%(?:2f|5c)/i.test(uri)) return
  let name
  try { name = decodeURIComponent(uri) } catch { return }
  if (/[\\:?#%\x00-\x1f\x7f]/.test(name)) return
  if (name.split('/').some(part => !part || part === '.' || part === '..')) return
  return name
}

// Khronos bazı URI'leri geri çağrıdan önce sadeleştirir. Özgün belgedeki
// güvenli yan dosyaları önceden belirle. Örneğin a/../b.bin, b.bin'i açamaz.
function declaredNames(data) {
  const names = new Set()
  try {
    const glb = data.toString('ascii',0,4) === 'glTF'
    const bytes = glb ? data.subarray(20,20 + data.readUInt32LE(12)) : data
    const doc = JSON.parse(bytes.toString('utf8').replace(/^\uFEFF/,''))
    for (const entries of [doc.buffers,doc.images]) {
      if (!Array.isArray(entries)) continue
      for (const entry of entries) {
        if (!entry?.uri || typeof entry.uri !== 'string' || entry.uri.startsWith('data:')) continue
        const name = relativeName(entry.uri)
        if (name) names.add(name)
      }
    }
  } catch {
    // Bozuk JSON/GLB için ayrıntılı hatayı Khronos raporlasın.
  }
  return names
}

function readSidecar(root, allowed, uri) {
  const name = relativeName(uri)
  if (!name || !allowed.has(name)) throw Error('Dış veya geçersiz model dosyası yolu')
  let path = root
  const parts = name.split('/')
  for (const [i,part] of parts.entries()) {
    path = join(path,part)
    const info = lstatSync(path)
    if (i === parts.length - 1 ? !info.isFile() : !info.isDirectory())
      throw Error('Geçersiz dosya türü veya bağlantı')
  }
  return readFileSync(path)
}

function failure(code, message) {
  return { errors:1, warnings:0, infos:0, hints:0, messages:[{ code, message, severity:0 }] }
}

export async function validate(file) {
  const { validateBytes, version } = await import('../../.tools/q03/validator/node_modules/gltf-validator/module.mjs')
  if (version() !== '2.0.0-dev.3.10') throw Error('Q03 doğrulayıcı sürümü kilit dosyasıyla eşleşmiyor')
  let root, data
  try {
    if (!lstatSync(file).isFile()) return failure('IO_ERROR','Normal bir model dosyası gerekli')
    root = realpathSync(dirname(file))
    data = readFileSync(file)
  } catch {
    return failure('IO_ERROR','Model dosyası okunamadı')
  }
  const allowed = declaredNames(data)
  const options = {
    uri:basename(file), writeTimestamp:false,
    externalResourceFunction:async uri => {
      try { return readSidecar(root,allowed,uri) }
      catch {
        // Dosya sistemi hataları kullanıcının mutlak yolunu içerebilir.
        const key = relativeName(uri)
        throw Error(key && allowed.has(key) ? 'Yan dosya okunamadı · '+key : 'Model dizini dışında veya geçersiz URI')
      }
    },
  }
  let report
  try { report = await validateBytes(data,options) }
  catch { return failure('INVALID_FORMAT','Khronos doğrulayıcısı modeli ayrıştıramadı') }
  const { numErrors:errors, numWarnings:warnings, numInfos:infos, numHints:hints, messages } = report.issues
  return { errors, warnings, infos, hints, messages:messages.map(m => {
    if (m.code === 'NON_RELATIVE_URI') return { ...m, message:'Göreli olmayan URI' }
    return { ...m, message:m.message.replaceAll(root,'[model]') }
  }) }
}
