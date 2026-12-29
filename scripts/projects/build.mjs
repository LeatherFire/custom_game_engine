// Her iki hedef aynı seçilmiş kaynakları alır. Yalnız geliştirme dizinindeki JS değişebilir.
import {execFileSync} from 'node:child_process'
import {copyFileSync, existsSync, readFileSync, mkdirSync, mkdtempSync, renameSync, rmSync, writeFileSync} from 'node:fs'
import {dirname, join, relative} from 'node:path'
import {buildSync} from 'esbuild'
import {compile} from '../diagnostics/compile.mjs'
import {directory, engine, text} from './project.mjs'
import {file, resources} from './resources.mjs'
import {writeNotices} from './notices.mjs'
import {checkInputs,publish} from './publish.mjs'
import {buildPaths,checkBuildPaths,distribution} from './distribution.mjs'

const wasm = 'wasm32-unknown-unknown'
const run = (tool, ...args) => execFileSync(tool, args, {stdio:['ignore',2,2]})
const valid = name => typeof name === 'string' && /^[A-Za-z0-9][A-Za-z0-9_-]*$/.test(name)

export function describe({root,game}, platforms) {
  const rust = game.language === 'rust'
  const cwd = rust ? root : engine
  const target = directory(join(cwd,'target'))
  const manifest = file(cwd,'Cargo.toml')
  file(cwd,'Cargo.lock')
  const options = {cwd, env:{...process.env,CARGO_TARGET_DIR:target},encoding:'utf8',
    stdio:['ignore','pipe',2],maxBuffer:64*1024*1024}
  const metadata = JSON.parse(execFileSync('cargo', ['metadata','--locked','--format-version=1','--no-deps'], options))
  const pkg = metadata.packages.find(p => p.manifest_path === manifest)
  const lib = pkg?.targets.find(t => t.crate_types.includes('cdylib'))?.name
  const bin = rust ? pkg?.name : 'luma-player'
  if (!valid(pkg?.name) || (platforms.includes('web') && !valid(lib)) ||
      (platforms.includes('metal') && !pkg.targets.some(t => t.kind.includes('bin') && t.name === bin))) {
    throw Error('Cargo paketinin adını, bin ve cdylib hedeflerini kontrol edin.')
  }
  const id = game.id ?? pkg.name
  return {root,game,rust,cwd,options,bin,lib,target,id,version:pkg.version.split(/[-+]/)[0]}
}

function build(info, platform) {
  const {bin,options} = info
  const web = platform === 'web'
  const args = web ? ['--lib','--target',wasm] : ['--bin',bin]
  const out = execFileSync('cargo',['build','--locked','--release','--message-format=json-render-diagnostics',...args],options)
  return builtFile(info,platform,out)
}

export function builtFile({bin,lib,target,cwd},platform,out) {
  const web = platform === 'web'
  // Cargo özellikleri bağımlılık ağacında birleşebilir. Derlenmiş motoru kontrol et.
  const artifacts = out.split('\n').filter(s => s.startsWith('{')).map(s => JSON.parse(s))
    .filter(a => a.reason === 'compiler-artifact')
  const engines = artifacts.filter(a => a.target.src_path === join(engine,'src/lib.rs'))
  if (!engines.length || engines.some(a => a.features.some(f => f !== 'default'))) {
    throw Error('Dağıtım için aynı Luma motorunu editör ve deney özellikleri kapalı derleyin.')
  }
  // build.target yapılandırılmışsa düz release/ altında eski bir oyuncu kalabilir.
  const game = artifacts.find(a => a.manifest_path === join(cwd,'Cargo.toml') &&
    a.target.name === (web ? lib : bin) && a.target.kind.includes(web ? 'cdylib' : 'bin'))
  const path = web ? game?.filenames.find(p => p.endsWith('.wasm')) : game?.executable
  const name = path && relative(target,path)
  const expected = web ? [wasm + '/release/' + lib + '.wasm'] :
    ['release/' + bin,'aarch64-apple-darwin/release/' + bin]
  if (!expected.includes(name)) throw Error('Cargo hedefi veya çıktı dizini uyuşmuyor.')
  return file(target,name)
}

export async function bundle(root) {
  const result = await compile(root,'src/main.ts',{production:true})
  if (result.issues.length) throw Error(result.issues.map(i =>
    [i.file,i.line,i.column,i.code,i.message].filter(Boolean).join(' · ')).join('\n'))
  return result.source
}

function stageFiles(files, dir) {
  for (const [name,src] of files) {
    const dest = join(dir,name)
    mkdirSync(dirname(dest), {recursive:true})
    copyFileSync(src, dest)
  }
}

export function writeBundle(dir,source,platform) {
  const folder = platform === 'web' ? dir : directory(join(dir,'dist'))
  const next = join(folder,'game.tmp')
  writeFileSync(next,source)
  renameSync(next,join(folder,'game.js'))
}

// A Rust library with no #[wasm_bindgen] entry still compiles. Refuse
// to publish such a build over a working package.
export function checkRustEntry(bytes) {
  const exports=WebAssembly.Module.exports(new WebAssembly.Module(bytes))
  if(!exports.some(e=>e.kind==='function' && e.name==='start'))
    throw Error('Rust WebGPU · src/lib.rs içinde #[wasm_bindgen] ile start(canvas) dışa aktarılmalı. Missing web entry point.')
}

function webPlayer(info, dir, artifact, dev) {
  const ts = !info.rust
  const base = join(engine,'web',ts ? 'project' : 'rust')
  const cli = join(engine,'.tools/wasm-bindgen')
  run(existsSync(cli) ? cli : 'wasm-bindgen','--target','web','--no-typescript',
    '--out-name',ts ? 'luma' : 'game','--out-dir',dir,artifact)
  if(!ts)checkRustEntry(readFileSync(join(dir,'game_bg.wasm')))
  let html = text(file(base,'index.html')).replaceAll('__GAME_TITLE__',info.game.title)
  if (!dev) html = html.replace('<title>', '<link rel="license" href="./licenses/runtime.txt">\n<title>')
  if (dev && ts) {
    html = html.replace('<html lang="tr">','<html lang="tr" data-dev>')
    copyFileSync(file(engine,'ts/host.js'),join(dir,'host.js'))
  }
  if (ts) html = html.replace('<html ', '<html data-game-id="' + info.id + '" ')
  writeFileSync(join(dir,'index.html'),html)
  // Ortak girdi modülünü aynı player.js içinde taşı. Oyun ve WASM
  // girişleri dağıtımda ayrı kaldığı için dinamik yüklenir.
  buildSync({
    absWorkingDir:engine,
    entryPoints:[file(base,'player.js')], outfile:join(dir,'player.js'),
    bundle:true, format:'esm', target:'es2022', charset:'utf8',
    define: {__LUMA_SCENES__: JSON.stringify(info.game.scenes ?? []),__LUMA_INPUT__:JSON.stringify(info.game.input??null)},
    external:['./game.js','./luma.js','./host.js'],
  })
}

function sign(info, dir, artifact) {
  const {bin,id,version,game} = info
  const contents = join(dir,'Contents')
  mkdirSync(join(contents,'MacOS'))
  copyFileSync(artifact,join(contents,'MacOS',bin))
  const plist = join(contents,'Info.plist')
  writeFileSync(plist,JSON.stringify({
    CFBundleName:game.title,CFBundleIdentifier:'local.luma.' + id.replaceAll('_','-'),CFBundleExecutable:bin,
    CFBundlePackageType:'APPL',CFBundleShortVersionString:version,CFBundleVersion:version,
    CFBundleInfoDictionaryVersion:'6.0',NSHighResolutionCapable:true,
  }))
  run('plutil','-convert','xml1',plist)
  run('codesign','--force','--sign','-','--timestamp=none',dir)
  run('codesign','--verify','--strict',dir)
}

// Geliştirmede imzalı çıktıya dokunma.
export async function prepare(project, platforms, dev=false) {
  const {root,game} = project
  if (platforms.includes('metal') && process.platform !== 'darwin') throw Error('Metal için macOS gerekiyor.')
  const unchanged = dev ? null : checkInputs(root)
  const info = describe(project,platforms)
  const paths = dev ? [] : buildPaths(engine,info.cwd)
  if (!dev) info.options.env = distribution(paths,info.options.env)
  if (dev && info.rust && platforms[0] === 'metal') {
    resources(root,game)
    return {dir:root,artifact:build(info,'metal')}
  }
  const source = info.rust ? null : await bundle(root)
  const parent = directory(join(root,dev ? '.luma' : 'dist'))
  const tmp = mkdtempSync(join(parent,'.inputs-'))
  try {
    const selected = resources(root,game)
    stageFiles(selected,tmp)
    // İki hedef de aynı dosya anlık görüntüsünden çıkar. Ara değişiklikte eksik veya fazla yan dosya yayımlama.
    const staged = resources(tmp,game)
    if (selected.size !== staged.size || [...staged.keys()].some(path => !selected.has(path))) {
      throw Error('Hazırlık sırasında varlık listesi değişti.')
    }
    const outputs = platforms.map(platform => {
      const web = platform === 'web'
      const name = web ? 'web' : game.title + '.app'
      return [name,async dir => {
        const dest = web || dev ? dir : join(dir,'Contents/Resources')
        mkdirSync(dest,{recursive:true})
        stageFiles([...selected.keys()].map(path => [path,join(tmp,path)]),dest)
        if (!web && game.input) writeFileSync(join(dest,'input.json'),JSON.stringify(game.input))
        if (info.rust && !web && game.scenes?.length) writeFileSync(join(dest,'scene-list.json'),JSON.stringify(game.scenes))
        if (!info.rust) {
          writeBundle(dest,source,platform)
          if (!web) {
            writeFileSync(join(dest,'title.txt'),game.title)
            writeFileSync(join(dest,'game-id.txt'),game.id)
          }
        }
        const artifact = build(info,platform)
        if (!dev) writeNotices(info.cwd,platform,dest)
        if (web) webPlayer(info,dest,artifact,dev)
        else if (!dev) sign(info,dir,artifact)
        if (!dev) {
          const program = web ? join(dest,info.rust ? 'game_bg.wasm' : 'luma_bg.wasm') : join(dir,'Contents/MacOS',info.bin)
          checkBuildPaths(program,paths)
        }
        return artifact
      }]
    })
    if (!dev) return await publish(parent,info.id,outputs,unchanged)
    const dir = mkdtempSync(join(parent,'run-'))
    try {
      const artifact = await outputs[0][1](dir)
      return {dir,artifact,source}
    } catch (error) {
      rmSync(dir,{force:true,recursive:true})
      throw error
    }
  } finally {
    rmSync(tmp,{force:true,recursive:true})
  }
}
