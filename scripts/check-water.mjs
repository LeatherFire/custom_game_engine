// W06 · Tek GPU'da sıralı çalıştır. Arşivdeki ölçümlerin üstüne yazma.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { closeSync, mkdirSync, mkdtempSync, openSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parseArgs } from 'node:util'
import { scenes, metal, detail } from './water/metal.mjs'
import { web } from './water/web.mjs'
import { report } from './water/report.mjs'

const { values } = parseArgs({options: {report: {type:'string'}}})
process.chdir(fileURLToPath(new URL('../', import.meta.url)))
if (process.platform !== 'darwin') throw Error('Metal ölçümü için macOS gerekir.')
process.env.CARGO_BUILD_JOBS ??= '2'
mkdirSync('.tools', {recursive:true})
const root = values.report ?? mkdtempSync('.tools/water-')
console.log('Ham ölçümler ·', root)
if (!values.report) {
  const run = (cmd,...args) => execFileSync(cmd,args,{stdio:'inherit'})
  const target = JSON.parse(execFileSync('cargo',['metadata','--locked','--format-version=1','--no-deps'])).target_directory
  const player = relative(process.cwd(), join(target,'release/luma-engine'))
  run(process.execPath, 'scripts/bundle.mjs')
  run('cargo','build','--release','--locked','--bin','luma-engine')
  const files = [player,'dist/game.js','dist/host.js', ...readdirSync('assets/nature').filter(n => n.endsWith('.glb'))
    .sort().map(name => join('assets/nature',name))]
  const hashes = files.map(path => createHash('sha256').update(readFileSync(path)).digest('hex')+'  '+path)
  writeFileSync(join(root,'run-hash.txt'), hashes.join('\n')+'\n')
  metal(join(root,'metal'),player)

  mkdirSync(join(root,'frames'))
  let built = false
  for (const scene of scenes) {
    for (const mode of ['wet','dry']) {
      const log = join(root,'frames',scene+'-'+mode+'.txt')
      console.log('Çekim ·', log)
      const fd = openSync(log,'w')
      try {
        execFileSync(process.execPath, ['scripts/check-platform.mjs','--scene',scene,
          ...(mode === 'dry' ? ['--dry'] : []), ...(built ? ['--no-build'] : [])], {stdio:['ignore',fd,fd]})
        built = true
      } finally {
        closeSync(fd)
      }
    }
  }
  await web(join(root,'web'))
  detail(join(root,'detail'),player)
}
const out = join(root,'report')
report(root,out)
const viewer = readFileSync('output/water/index.html','utf8')
writeFileSync(join(out,'index.html'),viewer.replace('href="README.md">Ölçüm notları', 'href="summary.tsv">Ölçüm tablosu'))
console.log('Karşılaştırma ·', join(out,'index.html'))
