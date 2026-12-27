import {randomUUID} from 'node:crypto'
import {existsSync,lstatSync,mkdirSync,readFileSync,realpathSync,readdirSync,renameSync,statSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {compile,local,scriptIssue,sha} from './compile.mjs'
import {resources} from '../projects/resources.mjs'
import {readProject} from '../projects/project.mjs'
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
    if(!lstatSync(base).isDirectory()) throw Error('Normal bir varlık dizini gerekli.')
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

// AI02 varlığı diskte görebilir. Aynı oyunun dağıtımında da yer alıp almayacağını bildir.
export function packageIssues(root,project,inventory) {
  try {
    const {game} = readProject(root)
    if (game.id !== project.id || game.title !== project.title || game.language !== 'ts') {
      return [{severity:'error',code:'PROJECT_CHANGED',path:'Game.json',message:'Proje değişti. Tanıyı yeniden başlatın.'}]
    }
    const selected = resources(root,game)
    const paths = [...inventory.models.flatMap(m => m.inputs),...inventory.sounds].map(f => f.path)
    return [...new Set(paths)].filter(path => !selected.has(path)).map(path => ({
      severity:'error',code:'ASSET_UNLISTED',path,message:'Bu kaynak Game.json ile seçilen pakette yok.',
    }))
  } catch (e) {
    return [{severity:'error',code:e.code ?? 'MANIFEST',path:e.path ?? 'Game.json',message:e.message}]
  }
}

export function session({root,entry,dir,platforms,steps=8,project}) {
  root=realpathSync(root)
  const sessionId=randomUUID()
  const states=new Map()
  let index=0
  async function run() {
    const id=++index
    const started=clock()
    const compiled=await compile(root,entry,{project:!!project})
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
          // A shared GLB can load correctly while just one instance requests a missing clip.
          const excluded=inventory.lights?.filter(l=>!l.active && l.intensity>0)??[]
          if(excluded.length) {
            attempt.issues.push({severity:'warning',code:'LOCAL_LIGHT_LIMIT',
              lightIds:excluded.map(l=>l.id),
              message:'Yalnızca kamera odağına en yakın '+inventory.lightLimit+' etkin ışık çizildi.'})
          }
          const missing=inventory.lights?.filter(l=>l.active && l.shadow && l.shadowFaces===0)??[]
          if(missing.length) {
            attempt.issues.push({severity:'warning',code:'LOCAL_SHADOW_LIMIT',
              lightIds:missing.map(l=>l.id),
              message:'Gölge atlasında yeterli yer kalmadı. Bu ışıklar gölgesiz çizildi. '+inventory.shadowFaceLimit+' yüzün her spot için biri, her nokta ışığı için altısı gerekir.'})
          }
          for(const object of inventory.objects) if(object.animationError) {
            attempt.issues.push({severity:'error',code:'ANIMATION_CLIP',path:object.path,
              objectIds:[object.id],message:object.animationError})
          }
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
          if(project) {
            for(const issue of packageIssues(root,project,inventory)) {
              const previous=attempt.issues.find(i=>i.code===issue.code &&
                (i.path===issue.path || i.message?.endsWith(' · '+issue.path)))
              if(previous) previous.resource=issue.path
              else attempt.issues.push(issue)
            }
          }
          const png='frame-'+id+'.png'
          renameSync(temp,join(folder,png))
          const sha256=sha(readFileSync(join(folder,png)))
          const revision=sha(JSON.stringify([entry,sourceSha256,bundleSha256,inventory.models.map(m=>m.inputs)]))
          timings.hashMs=ms(hashing)
          frame={frameMs:result.frameMs,id:sessionId+'/'+platform+'/'+id+'/'+steps,attempt:id,revision,sourceSha256,
            bundleSha256,api:attempt.api,steps,loadingRounds,png,sha256,inventory}
          attempt.status=attempt.issues.some(i=>i.severity==='error')?'partial':attempt.issues.length?'warning':'ok'
        }
      }
      const record={schema:1,kind:'scene-diagnostic',project:project?.title,projectId:project?.id,
        session:sessionId,platform,scene:entry,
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
