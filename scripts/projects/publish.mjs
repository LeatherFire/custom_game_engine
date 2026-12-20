import {createHash} from 'node:crypto'
import {mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {stat, text} from './project.mjs'

export async function publish(dist, id, outputs) {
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
