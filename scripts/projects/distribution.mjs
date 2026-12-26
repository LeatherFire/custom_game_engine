// Yalnız dağıtım derlemelerinde rustc'nin kaynak konumlarını nötr adlarla yaz.
// Geliştirme, sıcak yenileme ve hata ayıklama gerçek konumlarını korur.
import {readFileSync,realpathSync} from 'node:fs'
import {homedir} from 'node:os'
import {basename,isAbsolute,join} from 'node:path'

export function buildPaths(...roots) {
  const paths=new Set()
  // cargo run/test exports these defaults to the editor. Finder and a plain
  // node invocation often omit them. Keep the same remaps (and artifact
  // paths inside binaries) for both ways of launching the project tools.
  const home=homedir()
  const cargo=process.env.CARGO_HOME || join(home,'.cargo')
  const rustup=process.env.RUSTUP_HOME || join(home,'.rustup')
  for (const path of [home,cargo,rustup,...roots]) {
    if(!path || !isAbsolute(path) || path.length<=3)continue
    if(path.includes('\x1f'))throw Error('Derleme yolunda Cargo ayırıcısı var.')
    paths.add(path)
    try { paths.add(realpathSync(path)) } catch (e) { if(e.code!=='ENOENT')throw e }
  }
  return [...paths]
}

export function distribution(paths,env=process.env) {
  // Cargo bağımsız değişkenlerini ayıran karakter boşluklu Mac yollarını korur.
  const flags=env.CARGO_ENCODED_RUSTFLAGS?.split('\x1f').filter(Boolean) ??
    env.RUSTFLAGS?.trim().split(/\s+/).filter(Boolean) ?? []
  const remap=paths.map((path,i)=>'--remap-path-prefix='+path+'=/luma/'+i)
  return {...env,CARGO_ENCODED_RUSTFLAGS:[...flags,...remap].join('\x1f')}
}

export function checkBuildPaths(file,paths) {
  const bytes=readFileSync(file)
  if(paths.some(p=>bytes.includes(p+'/'))) throw Error('Dağıtımda yerel yol bulundu · '+basename(file))
}
