// Yalnız denetim oturumunda derle. Oyuncunun dist/game.js dosyasına dokunma.
import {createHash} from 'node:crypto'
import {SourceMap} from 'node:module'
import {isAbsolute,relative,resolve,sep} from 'node:path'
import {realpathSync} from 'node:fs'
import ts from 'typescript'
import {build} from 'esbuild'
import {capabilities} from './capabilities.mjs'

export const sha = data => createHash('sha256').update(data).digest('hex')
export function local(root,file) {
  const path=relative(root,resolve(root,file))
  if(!path || path==='..' || path.startsWith('..'+sep) || isAbsolute(path)) throw Error('Proje dışındaki dosya okunamaz.')
  return path.split(sep).join('/')
}

function diagnostic(root,d) {
  const issue={severity:'error',code:'TS'+d.code,message:ts.flattenDiagnosticMessageText(d.messageText,'\n').replaceAll(root+'/','')}
  if(d.file && d.start!=null) {
    const {line,character}=d.file.getLineAndCharacterOfPosition(d.start)
    Object.assign(issue,{file:local(root,d.file.fileName),line:line+1,column:character+1})
  }
  return issue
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

export async function compile(root,entry) {
  entry=local(root,entry)
  root=realpathSync(root)
  const config=ts.readConfigFile(resolve(root,'ts/tsconfig.json'),ts.sys.readFile)
  const options=ts.convertCompilerOptionsFromJson(config.config?.compilerOptions??{},resolve(root,'ts'))
  const program=ts.createProgram([resolve(root,entry),resolve(root,'ts/engine.ts')],options.options)
  const sources=new Map()
  for(const f of program.getSourceFiles()) {
    if(!program.isSourceFileDefaultLibrary(f) && !program.isSourceFileFromExternalLibrary(f)) {
      sources.set(local(root,f.fileName),f.text)
    }
  }
  const files=Array.from(sources.keys()).sort().map(file=>({file,sha256:sha(sources.get(file))}))
  const errors=[config.error,...options.errors,...ts.getPreEmitDiagnostics(program)].filter(Boolean)
  const data={entry,files,sourceSha256:sha(JSON.stringify([entry,files])),issues:errors.map(d=>diagnostic(root,d))}
  if(data.issues.length) return data
  data.catalog=capabilities(sources.get('ts/engine.ts'))
  // Esbuild paketlerken kaynak değişse bile tsc'nin denetlediği metni kullan.
  try {
    const result=await build({
      absWorkingDir:root,stdin:{resolveDir:root,loader:'ts',sourcefile:'diagnostic-entry.ts',contents:
        'import setup from '+JSON.stringify('./'+entry)+'; import {createScene} from "./ts/engine"; export default saved=>createScene(setup,saved)'},
      platform:'neutral',format:'iife',globalName:'__game',target:'es2022',bundle:true,
      write:false,logLevel:'silent',footer:{js:footer},outfile:'diagnostic.js',sourcemap:'external',sourcesContent:false,
      plugins:[{name:'checked-input',setup(b) {
        b.onLoad({filter:/.*/},({path})=>{
          const name=local(root,path)
          if(!sources.has(name)) return {errors:[{text:'Denetlenmemiş kaynak · '+name}]}
          return {loader:'ts',contents:sources.get(name)}
        })
      }}],
    })
    data.source=result.outputFiles.find(f=>f.path.endsWith('.js')).text
    data.bundleSha256=sha(data.source)
    data.map=new SourceMap(JSON.parse(result.outputFiles.find(f=>f.path.endsWith('.map')).text))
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
