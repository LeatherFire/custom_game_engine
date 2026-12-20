import {randomUUID} from 'node:crypto'
import {existsSync,mkdirSync,readFileSync,realpathSync,readdirSync,renameSync,statSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {compile,local,scriptIssue,sha} from './compile.mjs'
import * as hosts from './hosts.mjs'

const json=x=>JSON.stringify(x,null,2)+'\n'
const clock=()=>performance.now()
const ms=start=>+(clock()-start).toFixed(3)
function stamp(file) {
  const s=statSync(file,{bigint:true,throwIfNoEntry:false})
  return s?.isFile() ? [s.dev,s.ino,s.size,s.ctimeNs,s.mtimeNs].join('-') : undefined
}
// Değişebilen bir dosyanın yeni baytlarını eski karenin özeti olarak yayımlama.
// Önce yalnız üstveriyi oku. SHA-256 hesabı yalnız kullanılan girdiler içindir.
export function assetReader(root) {
  const base=join(root,'assets')
  const initial=new Map(), cache=new Map()
  if(existsSync(base)) {
    for(const f of readdirSync(base,{recursive:true,withFileTypes:true})) {
      if(f.isSymbolicLink()) throw Error('Tanı dizininde sembolik bağlantı kullanmayın · '+f.name)
      const name=join(f.parentPath,f.name)
      if(f.isFile()) initial.set(name,stamp(name))
    }
  }
  return path=>{
    if(cache.has(path)) return cache.get(path)
    const file=resolve(root,path)
    if(file!==base && !local(root,file).startsWith('assets/')) throw Error('Geçersiz varlık yolu.')
    const before=initial.get(file)
    let bytes=null
    try {
      if(before && before===stamp(file)) bytes=readFileSync(file)
    } catch(e) {
      if(!['ENOENT','EISDIR','EACCES','EPERM'].includes(e.code)) throw e
    }
    const changed=before!==stamp(file) || (before && !bytes)
    const record={path,status:changed?'changed':bytes?'ok':'missing',sha256:!changed && bytes?sha(bytes):null}
    cache.set(path,record)
    return record
  }
}

// Bir adayın giriş dosyası, görüntüsü ve kimlikleri tek bir kayıt içinde.
// Tam bir görüntü yoksa eski kareye yeni sürüm numarası verme.
export function transition(previous,attempt,frame) {
  const fresh=!!frame
  const displayed=frame || previous?.displayed || null
  const lastGood=fresh && ['ok','warning'].includes(attempt.status)
    ? {id:frame.id,revision:frame.revision,png:frame.png,sha256:frame.sha256,report:'attempt-'+attempt.id+'.json'}
    : previous?.lastGood ?? null
  return {attempt:{...attempt,frameId:frame?.id??null},stale:!!displayed && !fresh,displayed,lastGood}
}

export function session({root,entry,dir,platforms,steps=8}) {
  root=realpathSync(root)
  const sessionId=randomUUID()
  const states=new Map()
  let index=0
  async function run() {
    const id=++index
    const started=clock()
    const compiled=await compile(root,entry)
    const compileMs=ms(started)
    const {files,sourceSha256,bundleSha256,catalog,source}=compiled
    const records={}
    for(const platform of platforms) {
      const folder=join(dir,platform)
      mkdirSync(folder,{recursive:true})
      const temp=join(folder,'capture.png')
      if(!states.has(platform)) states.set(platform,{})
      const state=states.get(platform)
      const attempt={id,files,sourceSha256,bundleSha256:bundleSha256??null,issues:[...compiled.issues],status:'error'}
      const timings={compileMs}
      let frame=null
      if(catalog) {
        const name='api-'+catalog.sha256+'.json'
        if(!existsSync(join(folder,name))) writeFileSync(join(folder,name),json(catalog))
        attempt.api={file:name,sourceSha256:catalog.sha256}
      }
      if(source && !attempt.issues.length) {
        state.host??=await hosts[platform](root,temp)
        const read=assetReader(root)
        const start=clock()
        const result=await state.host.capture(source,steps)
        timings.requestMs=ms(start)
        if(result.error) attempt.issues.push(scriptIssue(result.error,compiled))
        else {
          const {inventory,renderMs,inventoryMs,pngMs,loadingRounds=0}=result
          Object.assign(timings,{renderMs,inventoryMs,pngMs})
          const hashing=clock()
          for(const model of inventory.models) {
            model.inputs=[...new Set(model.inputs??[model.path])].map(read)
            for(const issue of model.report?.issues??[]) {
              attempt.issues.push({...issue,path:model.path,objectIds:model.objectIds})
            }
            if(!model.loaded && model.report?.status!=='error') {
              attempt.issues.push({severity:'error',code:'MODEL_PENDING',path:model.path,objectIds:model.objectIds,
                message:'Model çizime hazır değil.'})
            }
            for(const f of model.inputs) if(f.status==='changed') {
              attempt.issues.push({severity:'error',code:'RESOURCE_CHANGED',path:f.path,
                message:'İstek sırasında dosya değişti. Özeti kullanmadan yeniden deneyin.'})
            }
          }
          const png='frame-'+id+'.png'
          renameSync(temp,join(folder,png))
          const sha256=sha(readFileSync(join(folder,png)))
          const revision=sha(JSON.stringify([entry,sourceSha256,bundleSha256,inventory.models.map(m=>m.inputs)]))
          timings.hashMs=ms(hashing)
          frame={id:sessionId+'/'+platform+'/'+id+'/'+steps,attempt:id,revision,sourceSha256,
            bundleSha256,api:attempt.api,steps,loadingRounds,png,sha256,inventory}
          attempt.status=attempt.issues.some(i=>i.severity==='error')?'partial':attempt.issues.length?'warning':'ok'
        }
      }
      const record={schema:1,kind:'scene-diagnostic',session:sessionId,platform,scene:entry,
        ...transition(state.record,attempt,frame),timings}
      const data=json(record)
      writeFileSync(join(folder,'attempt-'+id+'.json'),data,{flag:'wx'})
      writeFileSync(join(folder,'latest.tmp'),data)
      renameSync(join(folder,'latest.tmp'),join(folder,'latest.json'))
      state.record=records[platform]=record
    }
    return records
  }
  return {run,async close(){
    for(const state of states.values()) await state.host?.close()
  }}
}
