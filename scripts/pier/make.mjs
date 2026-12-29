import {readFileSync,writeFileSync,mkdirSync} from 'node:fs'
import {scenery} from './geometry.mjs'
import assert from 'node:assert/strict'

const folder=new URL('../../assets/pier/',import.meta.url)
const check=process.argv.includes('--check')
if(!check)mkdirSync(folder,{recursive:true})
let total=0
for(const [part,bytes] of Object.entries(scenery())){
  const file=new URL(part+'.glb',folder)
  if(check) assert(bytes.equals(readFileSync(file)),part+' · Run node scripts/pier/make.mjs')
  else writeFileSync(file,bytes)
  total+=bytes.length
}
console.log('Rıhtım 07 · '+total+' bytes')
