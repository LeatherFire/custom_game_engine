// Verify a fresh preview with Node built-ins. User projects and extra files are never deleted.
import {createHash} from 'node:crypto'
import {execFileSync} from 'node:child_process'
import {lstatSync,readFileSync} from 'node:fs'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'

const root=fileURLToPath(new URL('.',import.meta.url))
const read=path=>readFileSync(join(root,path))
const failures=[]
const seen=new Set()
if(!lstatSync(join(root,'SHA256SUMS')).isFile()) throw Error('Invalid checksum file')
const sums=read('SHA256SUMS').toString().replace(/\n$/,'').split('\n')
for(const row of sums) {
  const match=/^([a-f0-9]{64})  (.+)$/.exec(row)
  if(!match || match[2]!==match[2].normalize('NFC') || seen.has(match[2])) throw Error('Invalid checksum list')
  const [,expected,name]=match
  seen.add(name)
  let current=root
  try {
    for(const part of name.split('/')) {
      if(!part || part==='..' || part==='.' || part.includes('\\')) throw Error('Invalid path')
      current=join(current,part)
      if(lstatSync(current).isSymbolicLink()) throw Error('Symlink')
    }
    if(!lstatSync(current).isFile() || createHash('sha256').update(read(name)).digest('hex')!==expected) {
      throw Error('Changed')
    }
  } catch { failures.push(name) }
}
for(const required of ['VERSION.json','verify.mjs','start.mjs','Web/index.html','Engine/LICENSE','Engine/Cargo.lock']){
  if(!seen.has(required)) failures.push(required)
}
if(failures.length) {
  console.error('Eksik veya değişmiş / Missing or changed\n'+failures.join('\n'))
  process.exitCode=1
} else {
  const version=JSON.parse(read('VERSION.json'))
  if(process.platform==='darwin') {
    for(const path of version.applications){
      if(!/^Mac\/[^/]+\.app$/.test(path)||!seen.has(path+'/Contents/Info.plist'))throw Error('Invalid application')
      execFileSync('codesign',['--verify','--strict','--deep',join(root,path)])
    }
  }
  console.log('Luma '+version.preview+' • '+seen.size+' files OK'+(process.platform==='darwin'?' • '+version.applications.length+' Mac signatures OK':''))
}
