// AI02-B · Yalnız güvenilen projelerde kullan. cargo check derleme betiklerini
// çalıştırabilir. Oyunu başlatmaz ve hiçbir görüntü için kanıt oluşturmaz.
import {readScenes,sceneFile,file,validateScenes} from '../projects/resources.mjs'
import {spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {existsSync, readFileSync, readdirSync, realpathSync} from 'node:fs'
import {basename, dirname, isAbsolute, join, relative, resolve, sep} from 'node:path'
import {fileURLToPath} from 'node:url'

function localPath(root, path) {
  if (sep==='/' && (/^[a-z]:/i.test(path) || path.includes('\\'))) return
  const name = relative(root, resolve(root, path))
  if (!isAbsolute(name) && name !== '..' && !name.startsWith('..' + sep)) return name.split(sep).join('/')
}

// Bu kimlik oyun kaynağı içindir. Bağımlılıkların derleme kimliği değildir.
function sourceHash(root) {
  const files = ['Cargo.toml','Cargo.lock','build.rs'].filter(f=>existsSync(join(root,f)))
  if (existsSync(join(root,'src'))) {
    for (const f of readdirSync(join(root,'src'), {recursive:true, withFileTypes:true})) {
      if (f.isFile() && f.name.endsWith('.rs')) files.push(localPath(root,join(f.parentPath,f.name)))
    }
  }
  if (existsSync(join(root,'Game.json'))) {
    const manifest=JSON.parse(readFileSync(file(root,'Game.json'),'utf8'))
    if (manifest.scenes) files.push('Game.json', ...Object.keys(readScenes(root,manifest)).map(sceneFile))
  }
  const hash = createHash('sha256')
  for (const file of files.sort()) {
    const data = readFileSync(join(root,file))
    hash.update(file + '\0' + data.length + '\0').update(data)
  }
  return hash.digest('hex')
}

// Ham stderr, rendered, kaynak satırları ve package_id makine yolları içerebilir.
function issue(root, severity, code, message, span) {
  const safe = /[/\\]/.test(message) ? 'Yol içeren ayrıntı için yerel Cargo çıktısını kontrol edin.' : message
  const row = {severity, code, message:safe}
  const file = span && localPath(root, span.file_name)
  if (file) Object.assign(row, {file, line:span.line_start, column:span.column_start})
  return row
}

export function checkCargo(manifest='games/amber/Cargo.toml',platform='metal') {
  const report = {schema:1, kind:'cargo-check', platform, status:'error', manifest:null, sourceSha256:null, frame:null, issues:[]}
  const fail = (code,message) => {
    report.issues.push({severity:'error',code,message})
    return report
  }
  if (basename(manifest)!=='Cargo.toml') return fail('CARGO_MANIFEST','Cargo.toml yolunu verin.')
  if (!['metal','web'].includes(platform)) return fail('CARGO_PLATFORM','Hedef metal veya web olmalı.')
  try {
    const root = realpathSync(dirname(manifest))
    report.manifest = localPath(process.cwd(),join(root,'Cargo.toml')) || 'Cargo.toml'
    if (!existsSync(join(root,'Cargo.toml'))) return fail('CARGO_MANIFEST','Cargo.toml bulunamadı.')
    report.sourceSha256 = sourceHash(root)
    if (existsSync(join(root,'Game.json'))) {
      try { validateScenes(root,JSON.parse(readFileSync(file(root,'Game.json'),'utf8'))) }
      catch (error) {return fail(error.code??'SCENE_DOCUMENT',error.message)}
    }
    const target = platform==='web' ? ['--target','wasm32-unknown-unknown','--lib'] : []
    const run = spawnSync('cargo',['check','--manifest-path','Cargo.toml','--offline','--locked','--message-format=json',...target],{
      cwd:root, encoding:'utf8', maxBuffer:32*1024*1024, env:{...process.env,CARGO_TARGET_DIR:join(root,'target')},
    })
    if (run.error) return fail('CARGO_EXEC','Cargo çalıştırılamadı veya çıktı sınırı aşıldı.')
    if (sourceHash(root)!==report.sourceSha256) return fail('SOURCE_CHANGED','Denetim sırasında kaynak değişti. Tekrar deneyin.')
    let built = false
    for (const line of run.stdout.split('\n')) {
      if (!line.startsWith('{')) continue
      let row
      try { row = JSON.parse(line) } catch { continue }
      if (row.reason==='build-finished') built = row.success === true
      const m = row.message
      if (row.reason!=='compiler-message' || !['error','warning'].includes(m?.level)) continue
      const primary = m.spans.find(s=>s.is_primary) || m.spans[0]
      const text = primary?.label ? m.message+' · '+primary.label : m.message
      report.issues.push(issue(root,m.level,m.code?.code ?? 'RUSTC',text,primary))
    }
    if (report.issues.some(i=>i.severity==='error')) return report
    if (run.status!==0 || !built) {
      // Cargo.toml ayrıştırma ve kilit dosyası hataları JSON'dan önce gelir.
      const msg = run.stderr.match(/^error: (.+)$/m)?.[1] || 'Cargo denetimi tamamlanamadı.'
      if (msg.includes('--locked')) return fail('CARGO_LOCK','Cargo.lock eksik veya güncel değil. Kilit dosyasını denetleyin.')
      const loc = run.stderr.match(/^\s*--> (.+):(\d+):(\d+)$/m)
      report.issues.push(issue(root,'error','CARGO_CHECK',msg,loc && {file_name:loc[1],line_start:+loc[2],column_start:+loc[3]}))
      return report
    }
    report.status = report.issues.length ? 'warning' : 'ok'
    return report
  } catch {
    return fail('CARGO_INPUT','Proje kaynaklarını ve erişim izinlerini kontrol edin.')
  }
}

if (process.argv[1]===fileURLToPath(import.meta.url)) {
  const report = checkCargo(process.argv.length>3 ? '' : process.argv[2])
  console.log(JSON.stringify(report,null,2))
  if (report.status==='error') process.exitCode=2
}
