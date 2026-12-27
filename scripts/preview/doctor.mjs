// Kurulum değiştirmeden sürüm ve hedefleri denetler. npm ci öncesinde de çalışır.
import {existsSync,readFileSync} from 'node:fs'
import {spawnSync} from 'node:child_process'
import {join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const engine=fileURLToPath(new URL('../../',import.meta.url))
export function versions(root=engine) {
  const text=path=>readFileSync(join(root,path),'utf8')
  const match=(path,re)=>{
    const result=text(path).match(re)
    if(!result) throw Error('Sürüm okunamadı · '+path)
    return result[1]
  }
  const core=match('Cargo.toml',/^version = "(\d+\.\d+\.\d+)"$/m)
  const wasm=match('Cargo.lock',/^name = "wasm-bindgen"\s+version = "([^"]+)"/m)
  const template=match('scripts/projects/templates/Cargo.toml.in',/^wasm-bindgen = "=([^"]+)"/m)
  if(template!==wasm) throw Error('Rust örneği ve motor farklı wasm-bindgen sürümleri kullanıyor.')
  return {core,wasm,preview:core+'-preview.3.1'}
}
// Cargo.lock'taki wide 1.8.0, iki hedefte de en az 1.90 istiyor.
export function rustCompatible(version) {
  const match=/^(\d+)\.(\d+)\.(\d+)/.exec(version)
  return !!match && (+match[1]>1 || (+match[1]===1 && +match[2]>=90))
}

export const nodeRequirement=('main' in import.meta) && process.features.typescript ? null :
  'Node.js 22.18+ (22.x) veya 24.2+ kullanın. · Use Node.js 22.18+ (22.x) or 24.2+ with TypeScript enabled.'

export function doctor(root=engine) {
  const {core,wasm,preview}=versions(root)
  const probe=(command,...args)=>{
    const r=spawnSync(command,args,{encoding:'utf8',timeout:20000})
    return r.status===0?r.stdout.trim():''
  }
  const local=join(root,'.tools/wasm-bindgen')
  const node=process.versions.node
  const rust=probe('rustc','--version').split(' ')[1]
  const cargo=probe('cargo','--version').split(' ')[1]
  const npm=probe('npm','--version')
  const binding=probe(existsSync(local)?local:'wasm-bindgen','--version').split(' ')[1]
  const target=probe('rustup','target','list','--installed').split(/\s+/).includes('wasm32-unknown-unknown')
  const xcode=['swift','clang','iconutil','codesign','plutil','ditto'].every(name=>!!probe('xcrun','--find',name))
  const mac=process.platform==='darwin' && process.arch==='arm64'
  const issues=[]
  if(!mac) issues.push('Mac uygulamalarını Apple Silicon üzerinde arm64 Node ile oluşturun.')
  if(!xcode) issues.push('Xcode komut satırı araçlarını kurun · xcode-select --install')
  if(nodeRequirement) issues.push(nodeRequirement)
  if(!npm) issues.push('npm kurulumunu kontrol edin.')
  if(!cargo || !rust) issues.push('Rust ve Cargo için rustup kurun. Denenen sürüm 1.93.1.')
  else if(!rustCompatible(rust)) issues.push('wide 1.8.0 için Rust 1.90 veya üstü gerekiyor. Denenen sürüm 1.93.1.')
  if(!target) issues.push('rustup target add wasm32-unknown-unknown')
  if(binding!==wasm) issues.push('cargo install wasm-bindgen-cli --locked --version '+wasm)
  return {preview,core,system:process.platform+'-'+process.arch,node,npm,rust,cargo,xcode,target,
    wasmBindgen:binding??null,requiredBindgen:wasm,issues}
}
if(import.meta.main ?? (process.argv[1] && resolve(process.argv[1])===fileURLToPath(import.meta.url))) {
  const result=doctor()
  console.log(JSON.stringify(result,null,2))
  if(result.issues.length) process.exitCode=1
}
