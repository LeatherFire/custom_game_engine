// H06 · The same H01 route in both players. No replacement of dist/ or
// the developer's player even if the test is interrupted.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { existsSync, statSync } from 'node:fs'
import { join, resolve } from 'node:path'

assert.equal(process.argv.length,5,'node scripts/live/paired.mjs BASE NEW OUTPUT')
const [base,next,output] = process.argv.slice(2).map(p=>resolve(p))
const builds = {base, new:next}
// Reverse order on the second pair. Start the two platforms on opposite versions.
const pairs = [
  ['metal-1','base'], ['web-1','new'],
  ['web-2','base'], ['metal-2','new'],
  ['metal-3','base'], ['web-3','new'],
]
for (const [version,dir] of Object.entries(builds)) {
  for (const file of ['luma-live','luma.js','luma_bg.wasm']) assert(statSync(join(dir,file)).isFile())
  for (const [name] of pairs) assert(!existsSync(join(output,version,name)),'Önceki ölçüm korunuyor')
}
for (const [name,first] of pairs) {
  for (const version of [first,first==='base'?'new':'base']) {
    console.log(version,name)
    execFileSync(process.execPath,['scripts/live/run.mjs',join(output,version),name],{
      stdio:'inherit',env:{...process.env,LUMA_LIVE_BUILD:builds[version]},
    })
  }
}
