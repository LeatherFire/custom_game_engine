// Package the signed, self-contained app with a double-clickable measurement
// script. The destination Mac can run this offline, without a project checkout.
import { execFileSync } from 'node:child_process'
import { cpSync, mkdtempSync, readFileSync, writeFileSync, chmodSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

if (process.platform !== 'darwin') throw Error('Mac test paketi macOS gerektirir.')
process.chdir(fileURLToPath(new URL('../../', import.meta.url)))
const run = (file,...args) => execFileSync(file,args,{stdio:'inherit'})
const source = name => readFileSync(join('scripts/mac',name),'utf8')
run(process.execPath,'scripts/package-macos.mjs')
const pack = mkdtempSync('output/Luma-Mac-')
const app = join(pack,'Luma.app')
const script = join(pack,'Luma Testi.command')
cpSync('output/Luma.app',app,{recursive:true})
run('codesign','--verify','--deep','--strict',app)
cpSync('scripts/mac/Measure.command',script)
chmodSync(script,0o755)
const html = source('report.html').replace('/* LUMA_METRICS */', () => source('metrics.mjs'))
if (!html.includes('export function parseReport') || html.split('<!--LUMA_DATA-->').length !== 2) {
  throw Error('Ölçüm şablonu eksik.')
}
writeFileSync(join(pack,'Rapor.sablon'),html)
cpSync('scripts/mac/Kullanim.txt',join(pack,'Kullanim.txt'))
run('ditto','-c','-k','--keepParent',pack,pack + '.zip')
console.log('Mac test paketi ·',pack + '.zip')
console.log('Yerel ölçüm ·',script)
