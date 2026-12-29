import {copyFileSync,readFileSync} from 'node:fs'
import {join} from 'node:path'

export function withHints(root,language) {
  const file=language==='ts'?'hints.ts':'hints.rs'
  copyFileSync(new URL(file,import.meta.url),join(root,'src',file))
  return root
}

// The editor's "+ Driving" preset and newly created games share one file.
// Each project owns its copy, including project-specific rebindings.
const preset=JSON.parse(readFileSync(new URL('./driving.json',import.meta.url),'utf8'))
export function driving(circuit=false){
  const result=structuredClone(preset)
  if(!circuit)for(const action of ['change','up','down'])delete result[action]
  return result
}
