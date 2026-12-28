import {createHash} from 'node:crypto'
import {lstatSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {stat, text} from './project.mjs'

// Check the inputs again immediately before the first rename. Do not publish
// a mixture of files from different edits, or try to revert the user's edits.
export function checkInputs(root) {
  function snapshot() {
    const list=[]
    function inspect(path) {
      const s=lstatSync(path,{bigint:true,throwIfNoEntry:false})
      if (!s) return
      if (s.isSymbolicLink()) throw Error('Paket girdisinde bağlantı · '+path)
      if (s.isDirectory()) {
        for (const name of readdirSync(path).sort()) inspect(join(path,name))
      } else {
        list.push([path,s.dev,s.ino,s.size,s.mtimeNs,s.ctimeNs].map(String))
      }
    }
    for (const name of ['src','assets','licenses','scenes','Game.json','Cargo.toml','Cargo.lock','build.rs','tsconfig.json']) {
      inspect(join(root,name))
    }
    return JSON.stringify(list)
  }
  const start=snapshot()
  return ()=>{
    if (snapshot()!==start) throw Error('Paket hazırlanırken kaynaklar değişti. Tekrar deneyin. · Project changed during packaging.')
  }
}

export async function publish(dist, id, outputs, check=()=>{}) {
  // İmzalı paketin dışında bir üretim kaydı sakla. Sonradan eklenen, değişen
  // veya başka bir projeye ait dosyaların üzerine otomatik yazma.
  function receipt(dir) {
    if (!stat(dir)?.isDirectory()) throw Error('Çıktı dizini geçersiz · ' + dir)
    function inspect(path) {
      return readdirSync(path).sort().map(name => {
        const item = join(path, name)
        const info = stat(item)
        if (info.isDirectory()) return [name, inspect(item)]
        if (!info.isFile()) throw Error('Geçersiz paket dosyası · ' + item)
        return [name, createHash('sha256').update(readFileSync(item)).digest('hex')]
      })
    }
    return JSON.stringify({ package: id, files: inspect(dir) })
  }
  function checkOutput(name) {
    const dir = join(dist, name)
    const record = join(dist, '.' + name + '.luma.json')
    if (!stat(dir) && !stat(record)) return
    if (!stat(record)?.isFile() || text(record) !== receipt(dir)) {
      throw Error('Mevcut çıktı bu projeye ait değil veya değiştirilmiş · ' + dir)
    }
  }
  for (const [name] of outputs) checkOutput(name)
  const stage = mkdtempSync(join(dist, '.luma-'))
  const moves = []
  function move(from, to) {
    renameSync(from, to)
    moves.push([from, to])
  }
  let preserve = false
  try {
    for (const [name, build] of outputs) {
      const dir = join(stage, name)
      await build(dir)
      writeFileSync(join(stage, '.' + name + '.luma.json'), receipt(dir))
    }
    check()
    for (const [name] of outputs) {
      checkOutput(name)
      for (const part of [name, '.' + name + '.luma.json']) {
        const dest = join(dist, part)
        if (stat(dest)) move(dest, join(stage, 'old-' + part))
        move(join(stage, part), dest)
      }
    }
  } catch (error) {
    preserve = true
    for (const [from, to] of moves.reverse()) renameSync(to, from)
    preserve = false
    throw error
  } finally {
    if (!preserve) rmSync(stage, { force: true, recursive: true })
    else console.error('Önceki kopyalar saklandı · ' + stage)
  }
  return outputs.map(([name]) => join(dist,name))
}
