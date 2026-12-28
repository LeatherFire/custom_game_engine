import {execFileSync} from 'node:child_process'
import {randomUUID} from 'node:crypto'
import {constants, copyFileSync, lstatSync, mkdirSync, readFileSync, readdirSync, realpathSync, writeFileSync} from 'node:fs'
import {basename, join, relative, resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

export const engine = realpathSync(fileURLToPath(new URL('../../', import.meta.url)))
export const stat = path => lstatSync(path, {throwIfNoEntry:false})
export const text = path => readFileSync(path, 'utf8')
export const json = data => JSON.stringify(data, null, 2) + '\n'

export function directory(path) {
  if (!stat(path)) mkdirSync(path)
  if (!stat(path)?.isDirectory()) throw Error('Normal bir dizin gerekiyor · ' + path)
  return path
}

function titleOf(title) {
  if (typeof title !== 'string' || title !== title.trim() ||
      !/^[\p{L}\p{N}][\p{L}\p{N} _-]{0,79}$/u.test(title.normalize('NFC'))) {
    throw Error('Oyun adı 1–80 karakter olmalı. Harf, sayı, boşluk, alt çizgi ve tire kullanın.')
  }
  return title.normalize('NFC')
}

const validId = id => typeof id === 'string' && /^[a-z][a-z0-9-]{0,62}$/.test(id)

export function readProject(source) {
  if (!stat(resolve(source))?.isDirectory()) throw Error('Oyun dizini bulunamadı · ' + source)
  const root = realpathSync(source)
  const path = join(root,'Game.json')
  if (!stat(path)?.isFile()) throw Error('Game.json bulunamadı · ' + root)
  const game = JSON.parse(text(path))
  game.title = titleOf(game.title)
  if (!Array.isArray(game.assets)) throw Error('Game.json içinde assets dizisi gerekiyor.')
  // J05'in ilk manifesti yalnız Cargo oyunlarında geçerli.
  const legacy = game.schema === undefined && game.language === undefined && game.id === undefined
  if (legacy && stat(join(root,'Cargo.toml'))?.isFile()) {
    game.language = 'rust'
  } else if (game.schema !== 1 || !['ts','rust'].includes(game.language) ||
             !validId(game.id)) {
    throw Error('Game.json şema 1, geçerli id ve ts veya rust dili gerekiyor.')
  }
  if (root === engine) throw Error('Motor klasörünü oyun olarak kullanmayın.')
  for (const dir of ['.luma','target','assets','src','licenses','scenes']) {
    const info = stat(join(root,dir))
    if (info && !info.isDirectory()) throw Error('Geçersiz proje dizini · ' + dir)
  }
  return {root, game}
}

export function create(source, language, name, {starterCharacter=true, id='game-'+randomUUID()}={}) {
  if (!['ts','rust'].includes(language)) throw Error('--lang ts veya --lang rust seçin.')
  const dest = resolve(source)
  const title = titleOf(name ?? basename(dest))
  if (!validId(id)) throw Error('Geçersiz proje kimliği.')
  if (!stat(dest)) mkdirSync(dest, {recursive:true})
  if (!stat(dest)?.isDirectory() || readdirSync(dest).length) {
    throw Error('Bu dizin boş değil veya bir bağlantı. Mevcut proje korunuyor · ' + dest)
  }
  const root = realpathSync(dest)
  const path = relative(root,engine).split('\\').join('/')
  const dep = path.startsWith('.') ? path : './' + path
  const template = file => text(join(engine,'scripts/projects/templates',file))
  const write = (file, data) => writeFileSync(join(root,file), data, {flag:'wx'})
  const rust = language === 'rust'
  for (const dir of ['assets','licenses','src']) mkdirSync(join(root,dir))
  const game = {schema:1,id,title,language,assets:[]}
  // scene.character() uses the built-in walker. Keep it explicit and removable
  // in the manifest. Purpose-built demos supply their own full asset list.
  if (!rust && starterCharacter) {
    const path='assets/animation/walker.glb', license='licenses/walker.md'
    mkdirSync(join(root,'assets/animation'))
    copyFileSync(join(engine,path),join(root,path),constants.COPYFILE_EXCL)
    write(license,'Luma · Geçit / Walker · MPL 2.0\n'+
      'https://github.com/LeatherFire/custom_game_engine/blob/main/assets/animation/walker.md\n'+
      'https://github.com/LeatherFire/custom_game_engine/blob/main/scripts/walker.mjs\n'+
      'https://mozilla.org/MPL/2.0/\n')
    game.assets.push({path,license})
  }
  write('Game.json',json(game))
  write('NOTICE.md','# ' + title + '\n\nBaşlangıç geometrisi Luma ile üretildi. Ortam, ses, fizik ve bağımlılık bildirimleri licenses/ altında. Luma motorunun MPL 2.0 lisansı ve kaynak adresi dağıtımda licenses/runtime.txt içindedir. Motoru değiştirdiyseniz dağıtırken değişiklikleriniz dahil ilgili motor kaynaklarına erişim sağlayın.\n')
  write('.gitignore','/.luma/\n/target/\n/dist/\n.DS_Store\n')
  // Çalıştırıcının konumu değişirse yalnız proje içindeki göreli motor yolunu güncelle.
  const entry = rust ? 'src/lib.rs' : 'src/main.ts'
  write('README.md', '# ' + title + '\n\n' +
    'WASD ile bakır küreyi mavi karenin üzerine götür. Oyunu `' + entry + '` içinde değiştir. ' +
    (rust ? 'Değişiklikten sonra yeniden çalıştır.' : 'Kaydedilen TS değişiklikleri otomatik yüklenir.') +
    '\n\nBu dizinde aşağıdaki komutları kullan.\n\n```sh\nnode luma.mjs run\nnode luma.mjs run --platform web\nnode luma.mjs diagnose --platform both\nnode luma.mjs package\n```\n\n' +
    (!rust && starterCharacter ? 'Yerleşik karakteri kullanmak için `scene.character()` çağır. Kullanmayacaksan `walker.glb` satırını Game.json içinden çıkarabilirsin.\n\n' : '') +
    'Modelleri ve WAV dosyalarını assets/ altına, lisanslarını licenses/ altına koy. Game.json içinde assets dizisine örneğin `{"path":"assets/kule.gltf","license":"licenses/kule.md"}` ekle. Yan dosyalar göreli yollarından bulunur.\n')
  write('luma.mjs', 'import {fileURLToPath} from "node:url"\n' +
    'import {main} from ' + JSON.stringify(dep + '/scripts/luma.mjs') + '\n' +
    'process.chdir(fileURLToPath(new URL(".", import.meta.url)))\nawait main()\n')
  if (rust) {
    write('Cargo.toml',template('Cargo.toml.in').replace('__PACKAGE__',id).replace('__ENGINE__',()=>JSON.stringify(dep)))
    write('src/main.rs',template('main.rs').replace('__GAME_TITLE__',title))
    write(entry,template('lib.rs'))
    // Mevcut motor sürümlerini koru, örneklere ve editöre özgü bağımlılıkları Cargo ayıklasın.
    copyFileSync(join(engine,'Cargo.lock'),join(root,'Cargo.lock'),constants.COPYFILE_EXCL)
    const args = ['tree','--depth','0','--edges','normal']
    const opts = {cwd:root,env:{...process.env,CARGO_TARGET_DIR:join(root,'target')}}
    try { execFileSync('cargo',[...args,'--offline'],{...opts,stdio:'pipe'}) }
    catch { execFileSync('cargo',args,{...opts,stdio:['ignore','ignore',2]}) }
  } else {
    const {compilerOptions} = JSON.parse(text(join(engine,'ts/tsconfig.json')))
    compilerOptions.paths = {luma:[dep + '/ts/engine.ts']}
    compilerOptions.types = []
    write('tsconfig.json', json({compilerOptions,include:['src/**/*.ts']}))
    write(entry,template('main.ts'))
  }
  return {root,game}
}
