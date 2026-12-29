// AI02 ve J01 aynı kaynak anlık görüntüsünü denetler. Dosya yayımlama çağırana ait.
import {createHash} from 'node:crypto'
import {SourceMap} from 'node:module'
import {isAbsolute,relative,resolve,sep} from 'node:path'
import {existsSync,realpathSync,readFileSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
import ts from 'typescript'
import {build} from 'esbuild'
import {file, readScenes, sceneFile, validateScenes} from '../projects/resources.mjs'
import {capabilities} from './capabilities.mjs'

const engineFile='ts/engine.ts'
const enginePath=fileURLToPath(new URL('../../'+engineFile,import.meta.url))
export const sha = data => createHash('sha256').update(data).digest('hex')
export function local(root,file) {
  const path=relative(root,resolve(root,file))
  if(!path || path==='..' || path.startsWith('..'+sep) || isAbsolute(path)) throw Error('Proje dışındaki dosya okunamaz.')
  return path.split(sep).join('/')
}

function diagnostic(root,d) {
  const message=ts.flattenDiagnosticMessageText(d.messageText,'\n').replaceAll(enginePath,engineFile).replaceAll(root+'/','')
  const issue={severity:'error',code:'TS'+d.code,message}
  if(d.file && d.start!=null) {
    const {line,character}=d.file.getLineAndCharacterOfPosition(d.start)
    const file=d.file.fileName===enginePath ? engineFile : local(root,d.file.fileName)
    Object.assign(issue,{file,line:line+1,column:character+1})
  }
  return issue
}

// Paketleyicinin ürettiği çağrı proje TS dosyalarında görünmez. Örneğin
// `export default 42` tek başına geçerli TypeScript olsa da oyun kurulumu olamaz.
function validSetup(program,path) {
  const checker=program.getTypeChecker()
  function exported(file,name) {
    const source=program.getSourceFile(file)
    const module=checker.getSymbolAtLocation(source)
    const value=module && checker.getExportsOfModule(module).find(s=>s.name===name)
    return value && checker.getTypeOfSymbolAtLocation(value,source)
  }
  const setup=exported(path,'default')
  const expected=exported(enginePath,'createScene').getCallSignatures()[0].parameters[0]
  return setup && checker.isTypeAssignableTo(setup,checker.getTypeOfSymbol(expected))
}

// Her iki JS motorunda da hatayı üreten paketin satırlarını al. Kullanıcı
// kodunun önüne satır ekleme, kaynak haritasının konumları değişmesin.
const footer=`
;var __diagnosticFactory = ((factory) => {
  const invoke = (f, args) => {
    try { return f(...args) } catch (e) {
      throw String(e) + "\\n" + (e?.stack || "")
    }
  }
  return (...args) => {
    const frame = invoke(factory, args)
    return (...input) => invoke(frame, input)
  }
})(__game.default);
__diagnosticFactory;
//# sourceURL=luma-game.js`

export async function compile(root,entry,{production=false,project=production || existsSync(resolve(root,'tsconfig.json'))}={}) {
  entry=local(root,entry)
  root=realpathSync(root)
  const configDir=project?root:resolve(root,'ts')
  const config=ts.readConfigFile(resolve(configDir,'tsconfig.json'),ts.sys.readFile)
  const options=ts.convertCompilerOptionsFromJson(config.config?.compilerOptions??{},configDir)
  const api=project?enginePath:resolve(root,engineFile)
  const issues=[]
  if(project) {
    // Tür denetimi farklı bir motor sürümüne karşı yapılamaz.
    const {paths,baseUrl}=options.options
    const alias=paths?.luma
    if(!config.error && (!Array.isArray(alias) || alias.length!==1 ||
        typeof alias[0]!=='string' || resolve(baseUrl??root,alias[0])!==api)) {
      issues.push({severity:'error',code:'LUMA_PATH',file:'tsconfig.json',
        message:'paths.luma bu motorun ts/engine.ts dosyasını göstermeli.'})
    } else if (!config.error) {
      // convertCompilerOptionsFromJson, paths tabanını createProgram'a iletmez.
      // Komutun çağrıldığı klasör yerine doğrulanmış motor yolunu sabitle.
      options.options.paths={...paths,luma:[api]}
    }
  }
  const program=ts.createProgram([resolve(root,entry),api],options.options)
  const sources=new Map()
  for(const f of program.getSourceFiles()) {
    if(!program.isSourceFileDefaultLibrary(f) && !program.isSourceFileFromExternalLibrary(f)) {
      if(project && f.fileName!==api && (!f.fileName.startsWith(resolve(root,'src')+sep) ||
          realpathSync(f.fileName)!==f.fileName)) {
        issues.push({severity:'error',code:'PROJECT_SOURCE',message:'Oyun kaynakları bağlantısız olarak src/ altında olmalı.'})
        continue
      }
      sources.set(f.fileName===api?engineFile:local(root,f.fileName),f.text)
    }
  }
  let documents={}, diagnosticBindings
  if(project && existsSync(resolve(root,'Game.json'))) {
    try {
      const manifest=JSON.parse(readFileSync(file(root,'Game.json'),'utf8'))
      documents=readScenes(root,manifest)
      // AI02 runs without a live player. Production gets the effective mapping
      // directly from the host, including user overrides and hot reload.
      if(!production && manifest.input) diagnosticBindings=JSON.stringify(manifest.input)
      for(const [name,source] of Object.entries(documents)) sources.set(sceneFile(name),source)
      validateScenes(root,manifest,documents)
    } catch(error) {
      issues.push({severity:'error',code:error.code??'SCENE_DOCUMENT',file:error.path??'Game.json',message:error.message})
    }
  }
  const files=Array.from(sources.keys()).sort().map(file=>({file,sha256:sha(sources.get(file))}))
  const data={entry,files,sourceSha256:sha(JSON.stringify([entry,files])),issues}
  if(issues.length) return data
  const errors=[config.error,...options.errors,...ts.getPreEmitDiagnostics(program)].filter(Boolean)
  issues.push(...errors.map(d=>diagnostic(root,d)))
  if(project && !issues.length && !validSetup(program,resolve(root,entry))) {
    issues.push({severity:'error',code:'PROJECT_ENTRY',file:entry,
      message:'Varsayılan dışa aktarım Scene alan bir kurulum işlevi olmalı.'})
  }
  if(data.issues.length) return data
  if(!production) data.catalog=capabilities(sources.get(engineFile))
  // Esbuild paketlerken kaynak değişse bile tsc'nin denetlediği metni kullan.
  try {
    const module=project?'luma':'./ts/engine'
    const result=await build({
      absWorkingDir:root,stdin:{resolveDir:root,loader:'ts',sourcefile:production?'game-entry.ts':'diagnostic-entry.ts',contents:
        'import setup from '+JSON.stringify('./'+entry)+'; import {createScene} from "'+module+'"; export default (saved,slot,checkpoint)=>createScene(setup,saved,checkpoint,'+JSON.stringify(documents)+(diagnosticBindings?','+JSON.stringify(diagnosticBindings):'')+')'},
      platform:'neutral',format:'iife',globalName:'__game',target:'es2022',bundle:true,
      write:false,logLevel:'silent',footer:{js:production?'__game.default;':footer},outfile:'game.js',
      sourcemap:production?false:'external',sourcesContent:false,
      plugins:[{name:'checked-input',setup(b) {
        // Sanal yol, motorun makineye özgü adresini paketten ve haritadan uzak tutar.
        if(project) b.onResolve({filter:/^luma$/},()=>({path:resolve(root,engineFile)}))
        b.onLoad({filter:/.*/},({path})=>{
          const name=local(root,path)
          if(!sources.has(name)) return {errors:[{text:'Denetlenmemiş kaynak · '+name}]}
          return {loader:'ts',contents:sources.get(name)}
        })
      }}],
    })
    data.source=result.outputFiles.find(f=>f.path.endsWith('.js')).text
    data.bundleSha256=sha(data.source)
    if(!production) data.map=new SourceMap(JSON.parse(result.outputFiles.find(f=>f.path.endsWith('.map')).text))
  } catch(e) {
    if(!e.errors) throw e
    for(const {text,location} of e.errors) data.issues.push({severity:'error',code:'BUNDLE',message:text,
      ...(location && sources.has(location.file)?{file:location.file,line:location.line,column:location.column+1}:{})})
  }
  return data
}

export function scriptIssue(error,compiled) {
  const issue={severity:'error',code:'SCRIPT',message:error.split('\n')[0]}
  // Chrome ve JSC aynı konumu farklı metinlerle verir. Eşleşmeyen
  // konumları tahmin etme, oyun dosyasını motorun yardımcılarına tercih et.
  for(const [,line,col] of error.matchAll(/luma-game\.js:(\d+):(\d+)/g)) {
    const loc=compiled.map.findEntry(+line-1,+col-1)
    if(!loc.originalSource || !compiled.files.some(f=>f.file===loc.originalSource)) continue
    Object.assign(issue,{file:loc.originalSource,line:loc.originalLine+1,column:loc.originalColumn+1})
    if(issue.file!=='ts/engine.ts') break
  }
  return issue
}
