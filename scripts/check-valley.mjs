// A01 · node scripts/check-valley.mjs .tools/valley/frames
// Hazır Metal ve WASM derlemeleriyle 4 × 37 PNG kaydet, 4 eşleşmeyi ölç.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { constants, copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync,
  renameSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { recordWeb, review } from './check-platform.mjs'

const root = fileURLToPath(new URL('../', import.meta.url))
const model = 'assets/nature/valley.glb'
const binary = 'target/release/examples/platform_check'
const layouts = { single: '.tools/valley/single.glb', tiles: model }
const systems = ['metal', 'web']
const output = name => join('results',name)
const copy = (from, to) => copyFileSync(from, to, constants.COPYFILE_FICLONE)
const run = (mode, dir) => execFileSync('./platform_check', [mode, dir, '--valley'], {stdio:'inherit'})

// web/, dist/ ve assets/ sunucunun geçerli çalışma dizininde olmalı.
// Her iki çekim aynı dosyaları ve aynı oyun içi model yolunu kullanır.
function prepare() {
  const shared = ['web/index.html', 'web/app.js', 'dist/game.js', 'dist/host.js',
    'dist/luma.js', 'dist/luma_bg.wasm', ...readdirSync(join(root,'assets/nature'))
      .filter(name => name.endsWith('.glb') && name !== 'valley.glb').sort()
      .map(name => 'assets/nature/' + name)]
  const sources = new Map(shared.map(file => [file,file]))
  sources.set('platform_check', binary)
  for (const [layout,file] of Object.entries(layouts)) sources.set(layout+'.glb', file)
  const hashes = new Map()
  for (const [local,source] of sources) {
    mkdirSync(dirname(local), {recursive:true})
    copy(join(root,source), local)
    hashes.set(source, createHash('sha256').update(readFileSync(local)).digest('hex'))
  }
  if (hashes.get(layouts.single) === hashes.get(layouts.tiles)) throw Error('İki vadi modeli aynı')
  writeFileSync(output('build.txt'), [...hashes].map(([file,hash]) => hash+'  '+file).join('\n')+'\n')
}

function compare(pair) {
  run('--compare',pair)
  review(pair,['valley'])
}

async function capture(layout) {
  console.log(layout, '· Metal / WebGPU')
  copy(layout+'.glb', model)
  const pair = output(layout)
  mkdirSync(pair)
  run('--record',pair)
  const route = join(pair, 'route.tsv')
  if (layout === 'single') copy(route,output('route.tsv'))
  else if (!readFileSync(route).equals(readFileSync(output('route.tsv')))) throw Error('Kamera rotaları farklı')
  await recordWeb(pair,['valley'],false,true,false)
  compare(pair)
}

function compareLayouts(system) {
  console.log(system, '· tek parça / bölünmüş')
  const pair = output(system)
  mkdirSync(pair)
  copy(output('route.tsv'),join(pair,'route.tsv'))
  // --compare iki dizinin adını sabit bekler. Yalnızca yerel karşılaştırma
  // sırasında ilk dizin tek parçayı, ikincisi bölünmüş araziyi gösterir.
  const a = join(pair,'metal'), b = join(pair,'web')
  symlinkSync(join('..','single',system),a,'dir')
  symlinkSync(join('..','tiles',system),b,'dir')
  compare(pair)
  unlinkSync(a)
  unlinkSync(b)
}

async function main() {
  if (process.platform !== 'darwin') throw Error('Metal çekimi için macOS gerekir')
  const dir = resolve(process.argv[2] ?? '.tools/valley/frames')
  const results = ['build.txt','route.tsv', ...Object.keys(layouts), ...systems]
  mkdirSync(dir,{recursive:true})
  const existing = readdirSync(dir).find(name => results.includes(name))
  if (existing) throw Error('Önceki kaydı korumak için yeni bir klasör seçin · '+join(dir,existing))
  const cwd = process.cwd()
  const stage = mkdtempSync(join(dir,'.run-'))
  try {
    process.chdir(stage)
    mkdirSync('results')
    prepare()
    for (const layout of Object.keys(layouts)) await capture(layout)
    for (const system of systems) compareLayouts(system)
    for (const name of results) renameSync(output(name),join(dir,name))
    console.log('Kayıtlar ·',dir)
  } finally {
    process.chdir(cwd)
    rmSync(stage,{recursive:true,force:true})
  }
}

await main()
