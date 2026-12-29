// UI08 · Local development tool. No HTTP listener, project imports, build
// scripts or package installation. Coordinates on this pipe are UTF-16.
import {spawn,execFileSync} from 'node:child_process'
import {realpathSync, statSync} from 'node:fs'
import {extname, isAbsolute, join, relative, resolve, sep} from 'node:path'
import {createInterface} from 'node:readline'
import {fileURLToPath, pathToFileURL} from 'node:url'
import {engine, readProject, stat} from './project.mjs'
import {verify} from './hub.mjs'

const max = 2 * 1024 * 1024
function fileBelow(base, path) {
  const part = relative(base, path)
  if (!part || isAbsolute(part) || part.split(sep).some(p => p.startsWith('.'))) return null
  if (!stat(path)?.isFile() || realpathSync(path) !== path || statSync(path).size > max) return null
  return part
}
function languageFile(root, path, suffix) {
  const file = fileBelow(root, path)
  if (!file?.startsWith('src/') || extname(file) !== suffix) throw Error('Unknown source file')
  return path
}
function location(root, path, pos) {
  const file = fileBelow(root,path)
  if (file?.startsWith('src/')) return {file,...pos}
  const sdk = fileBelow(engine,path)
  if (sdk && /^(ts\/.*\.ts|src\/.*\.rs)$/.test(sdk)) return {file:'@luma/'+sdk,...pos}
  return null
}
const issue = (pos, text, severity) => ({...pos, message:text.slice(0,1024), severity})
function proposals(items, prefix) {
  const query = prefix.toLowerCase()
  const seen = new Set()
  return items.filter(item => {
    if (!item.text || item.text.length > 180 || seen.has(item.text)) return false
    seen.add(item.text)
    return item.text.toLowerCase().startsWith(query)
  }).slice(0,80)
}

async function typescript(root) {
  const {default: ts} = await import('typescript')
  const configFile = join(root, 'tsconfig.json')
  const {config,error} = ts.readConfigFile(configFile,ts.sys.readFile)
  if (error) throw Error('tsconfig.json')
  const configData = ts.parseJsonConfigFileContent(config,ts.sys,root,{},configFile)
  const open = new Map()
  const host = {
    ...ts.sys,
    getScriptFileNames: () => [...new Set([...configData.fileNames,...open.keys()])],
    getScriptVersion(file) {return String(open.get(file)?.version ?? ts.sys.getModifiedTime(file)?.getTime() ?? 0)},
    getScriptSnapshot(file) {
      const text = open.get(file)?.text ?? ts.sys.readFile(file)
      if (text !== undefined) return ts.ScriptSnapshot.fromString(text)
    },
    getCompilationSettings: () => configData.options,
    getCurrentDirectory: () => root,
    getDefaultLibFileName: options => ts.getDefaultLibFilePath(options),
    useCaseSensitiveFileNames: () => ts.sys.useCaseSensitiveFileNames
  }
  const service = ts.createLanguageService(host)
  return {
    close:()=>service.dispose(),
    async query({op,path,text,position,prefix,seq}) {
      if (open.get(path)?.text !== text) open.set(path,{text,version:seq})
      const src = service.getProgram().getSourceFile(path)
      const at = src.getPositionOfLineAndCharacter(position.line,position.character)
      if (op === 'completion') {
        const list = service.getCompletionsAtPosition(path,at,{includeCompletionsForModuleExports:false})
        return {items:proposals((list?.entries??[]).map(e=>({text:e.name,detail:e.kind})),prefix)}
      }
      if (op === 'definition') {
        for (const d of service.getDefinitionAtPosition(path,at)??[]) {
          const file = service.getProgram().getSourceFile(d.fileName)
          if (!file) continue
          const target = location(root,d.fileName,file.getLineAndCharacterOfPosition(d.textSpan.start))
          if (target) return {target}
        }
        return {}
      }
      return {issues:[...service.getSyntacticDiagnostics(path),...service.getSemanticDiagnostics(path)].slice(0,80)
        .map(d=>issue(src.getLineAndCharacterOfPosition(d.start??0),
          'TS'+d.code+' · '+ts.flattenDiagnosticMessageText(d.messageText,' '),d.category===ts.DiagnosticCategory.Error?1:2))}
    }
  }
}

// Keep the language server on its normal stdio transport. Wait for index
// progress rather than assuming project discovery finished at initialize.
// The engine may sit next to many unrelated examples or under a large
// checkout. Tell rust-analyzer exactly which workspace roots matter.
function rustProject(root) {
  const base=execFileSync('rustc',['--print','sysroot'],{encoding:'utf8'}).trim()
  const src=join(base,'lib/rustlib/src/rust/library')
  const crates=[], defaults=[]
  const add=(name,file,deps,local=false)=>{
    const index=crates.length
    crates.push({root_module:file,edition:'2024',display_name:name,is_workspace_member:local,deps})
    return {crate:index,name}
  }
  // Declare locally installed standard sources directly. Asking Cargo to
  // resolve std's own development dependencies would need registry access.
  for (const name of ['core','alloc','std']) {
    const file=join(src,name,'src/lib.rs')
    if (stat(file)?.isFile()) defaults.push(add(name,file,[...defaults]))
  }
  const sdk=add('luma_engine',join(engine,'src/lib.rs'),[...defaults])
  const lib=add('island',join(root,'src/lib.rs'),[...defaults,sdk],true)
  if (stat(join(root,'src/main.rs'))?.isFile()) add('game',join(root,'src/main.rs'),[...defaults,sdk,lib],true)
  return {crates}
}
async function rust(root, notify) {
  const child = spawn('rust-analyzer',[],{
    cwd:root, stdio:['pipe','pipe','pipe'],
    env:{...process.env,CARGO_NET_OFFLINE:'true',RUSTUP_AUTO_INSTALL:'0',RA_LOG:'error'}
  })
  const open = new Map(), pending = new Map()
  let next = 0, buffer = Buffer.alloc(0), problem = '', dead = false, ready
  const indexed = new Promise(resolve=>{ready=resolve})
  const write = obj => {
    if (dead) throw Error(problem || 'rust-analyzer stopped')
    const body = JSON.stringify({jsonrpc:'2.0',...obj})
    child.stdin.write('Content-Length: '+Buffer.byteLength(body)+'\r\n\r\n'+body)
  }
  const send = (method,params) => write({method,params})
  const call = (method,params) => new Promise((resolve,reject)=>{
    const id = ++next
    write({id,method,params})
    const timeout = setTimeout(()=>{
      pending.delete(id)
      reject(Error('rust-analyzer timeout · '+method))
    },20000)
    pending.set(id,{resolve,reject,timeout})
  })
  const stop = err => {
    if (dead) return
    dead = true
    if (err) problem = String(err)
    ready()
    for (const p of pending.values()) {
      clearTimeout(p.timeout)
      p.reject(Error(problem || 'rust-analyzer stopped'))
    }
    pending.clear()
    child.stdin.destroy()
    child.kill()
  }
  child.once('error',stop)
  child.once('exit',()=>stop())
  child.stdin.on('error',stop)
  child.stderr.on('data',d=>{problem=(problem+d).slice(-512)})
  function receive({id,method,params,result,error}) {
    if (method === 'experimental/serverStatus' && params.quiescent && params.health!=='error' && !params.message?.includes('Failed to discover workspace')) ready()
    if (method === 'textDocument/publishDiagnostics') {
      const f = open.get(params.uri)
      if (f && params.version === f.version) {
        f.issues = params.diagnostics.slice(0,80).map(d=>issue(d.range.start,d.message,d.severity??1))
        notify({op:'check',seq:f.version,file:f.file,issues:f.issues})
      }
    }
    if (id === undefined) return
    if (method) {
      if (method === 'workspace/configuration') write({id,result:params.items.map(()=>null)})
      else if (['window/workDoneProgress/create','client/registerCapability','client/unregisterCapability'].includes(method)) write({id,result:null})
      else write({id,error:{code:-32601,message:'Method not supported'}})
      return
    }
    const p = pending.get(id)
    if (!p) return
    clearTimeout(p.timeout)
    pending.delete(id)
    if (error) p.reject(Error(error.message))
    else p.resolve(result)
  }
  child.stdout.on('data',chunk=>{
    try {
      buffer=Buffer.concat([buffer,chunk])
      while (buffer.length) {
        const split=buffer.indexOf('\r\n\r\n')
        if (split<0) break
        const size=Number(buffer.toString('ascii',0,split).match(/content-length:\s*(\d+)/i)?.[1])
        if (!Number.isSafeInteger(size) || size>32*max) throw Error('Invalid LSP packet')
        const end=split+4+size
        if (end>buffer.length) break
        receive(JSON.parse(buffer.toString('utf8',split+4,end)))
        buffer=buffer.subarray(end)
      }
    } catch(e){ stop(e) }
  })
  const rootUri = pathToFileURL(root).href
  try {
    await call('initialize',{
      processId:process.pid,rootUri,workspaceFolders:[{name:'Game',uri:rootUri}],
      capabilities:{
        experimental:{serverStatusNotification:true},
        general:{positionEncodings:['utf-16']},
        textDocument:{completion:{completionItem:{snippetSupport:false}},publishDiagnostics:{versionSupport:true}}
      },
      initializationOptions:{
        linkedProjects:[rustProject(root)],
        files:{excludeDirs:['assets','output','target','node_modules','.tools','docs','.git'].map(dir=>join(engine,dir)).filter(dir=>!root.startsWith(dir+'/'))},
        cargo:{buildScripts:{enable:false},autoreload:true,extraEnv:{CARGO_NET_OFFLINE:'true'}},
        checkOnSave:false,procMacro:{enable:false},numThreads:2,cachePriming:{enable:false},
        completion:{autoimport:{enable:false},callable:{snippets:'none'}}
      }
    })
    send('initialized',{})
  } catch(e){stop(e);throw e}
  return {
    close:()=>stop(),
    async query({op,file,path,text,position,prefix,seq}) {
      const uri = pathToFileURL(path).href, version = seq
      const prev = open.get(uri)
      if (!prev || prev.text !== text) {
        open.set(uri,{file,text,version,issues:[]})
        if (!prev) send('textDocument/didOpen',{textDocument:{uri,languageId:'rust',version,text}})
        else send('textDocument/didChange',{textDocument:{uri,version},contentChanges:[{text}]})
      }
      await Promise.race([indexed,new Promise(resolve=>setTimeout(resolve,30000).unref())])
      if (op === 'check') return {issues:open.get(uri).issues}
      const response = await call('textDocument/'+op,{textDocument:{uri},position})
      if (op === 'completion') {
        const items = (response?.items??response??[]).map(e=>({
          text:e.filterText??e.label.split('(')[0],detail:(e.detail??e.label).slice(0,120)
        }))
        return {items:proposals(items,prefix)}
      }
      for (const def of Array.isArray(response)?response:[response]) {
        const url=def?.uri??def?.targetUri
        if (!url?.startsWith('file:')) continue
        const target=location(root,fileURLToPath(url),(def.targetSelectionRange??def.range).start)
        if (target) return {target}
      }
      return {}
    }
  }
}

export async function language(project, notify=()=>{}) {
  const root = project.path
  verify(readProject(root),project)
  const ts = project.language==='ts'
  const server=await (ts?typescript(root):rust(root,notify))
  return {
    close:server.close,
    async query(request) {
      const {seq,op,file,text,position} = request
      if (!Number.isSafeInteger(seq) || !['definition','completion','check'].includes(op)
          || typeof text!=='string' || Buffer.byteLength(text)>max
          || !Number.isInteger(position.line) || !Number.isInteger(position.character)) throw Error('Invalid request')
      const path=languageFile(root,resolve(root,file),ts?'.ts':'.rs')
      const line = text.split('\n')[position.line]
      if (line===undefined || position.character<0 || position.character>line.length) throw Error('Invalid position')
      const prefix = line.slice(0,position.character).match(/[\p{L}\p{N}_$]+$/u)?.[0]??''
      return {op,seq,file,...await server.query({...request,prefix,path})}
    }
  }
}

if (import.meta.main) {
  let lines
  const out=x=>process.stdout.write(JSON.stringify(x)+'\n')
  let server
  try {
    const project = JSON.parse(process.argv[2])
    server=await language(project,out)
    lines=createInterface({input:process.stdin,crlfDelay:Infinity})
    out({op:'ready'})
    for await (const line of lines) {
      let r
      try {
        r=JSON.parse(line)
        out(await server.query(r))
      } catch(e) {out({seq:r?.seq,op:r?.op,file:r?.file,error:e.message})}
    }
  } catch(e) {out({op:'error',error:e.message})}
  finally {server?.close();lines?.close()}
}
