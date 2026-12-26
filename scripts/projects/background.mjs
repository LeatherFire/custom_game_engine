// Yalnız kendi derlediğiniz güvenilir J01 oyunları için. Finder tıklaması
// veya ayrı bir bilgisayar deneyi değildir. LaunchServices gizli açmayı ister.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {basename,join,resolve} from 'node:path'

export function background(path) {
  const app=resolve(path)
  execFileSync('/usr/bin/codesign',['--verify','--strict','--deep',app])
  const id=execFileSync('/usr/bin/plutil',['-extract','CFBundleIdentifier','raw',join(app,'Contents/Info.plist')],{encoding:'utf8'}).trim()
  assert.match(id,/^local\.luma\.[a-z][a-z0-9-]{0,62}$/)
  const root=mkdtempSync(join(tmpdir(),'luma-hidden-'))
  try {
    const log=join(root,'smoke.txt')
    const home=join(root,'home')
    writeFileSync(log,'')
    mkdirSync(home)
    execFileSync('/usr/bin/open',['-n','-j','-g','-W','--stderr',log,'--env','HOME='+home,
      app,'--args','--smoke'],{timeout:120000})
    const data=readFileSync(log,'utf8')
    assert.match(data,/^Luma \| Metal \| /m)
    assert.match(data,/^Luma \| Smoke \| 24$/m)
    assert.doesNotMatch(data,/Cannot load |RESOURCE_MISSING|MODEL_PREPARE|panicked/)
    return {id,name:basename(app).normalize('NFC'),backend:'Metal',frames:24,launch:'open -n -j -g -W'}
  } finally {
    rmSync(root,{recursive:true,force:true})
  }
}

if(import.meta.main) {
  if(process.argv.length<3)throw Error('node scripts/projects/background.mjs OYUN.app')
  for(const app of process.argv.slice(2))console.log(JSON.stringify(background(app)))
}
