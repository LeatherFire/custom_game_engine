// AI03. Paths are chosen at process launch. No tool argument becomes a path.
import {createHash} from 'node:crypto'
import {constants, closeSync, fstatSync, lstatSync, openSync, readSync, realpathSync, opendirSync} from 'node:fs'
import {join, resolve} from 'node:path'
import {createConnection} from 'node:net'

export const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const hash = value => typeof value === 'string' && /^[a-f0-9]{64}$/.test(value)
const positive = n => Number.isSafeInteger(n) && n > 0
const sessionName = /^session-[a-zA-Z0-9]{6}$/
const maxReport = 8 * 1024 * 1024
const maxPng = 4 * 1024 * 1024
export class ScopeError extends Error {}
export function check(condition, code = 'INVALID_REPORT') {
  if (!condition) throw new ScopeError(code)
}
const info = path => lstatSync(path, {throwIfNoEntry: false, bigint: true})
const same = (a,b) => a && b && a.dev === b.dev && a.ino === b.ino
const unchanged = (a,b) => same(a,b) && a.size === b.size && a.ctimeNs === b.ctimeNs
function folder(path) {
  const s = info(path)
  check(s?.isDirectory() && realpathSync.native(path) === path, 'SCOPE_CHANGED')
  return () => check(same(s, info(path)) && realpathSync.native(path) === path, 'SCOPE_CHANGED')
}

// Check the opened descriptor too. Never follow symlinks, block on FIFOs,
// return a short read or expose a parse error containing private text.
function read(path, max = maxReport) {
  const before = info(path)
  check(before?.isFile() && before.nlink === 1n && before.size > 0n && before.size <= max &&
    realpathSync.native(path) === path, 'FILE_UNAVAILABLE')
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK)
  try {
    check(unchanged(before, fstatSync(fd,{bigint:true})), 'REPORT_CHANGED')
    const bytes = Buffer.alloc(Number(before.size))
    for (let i=0; i < bytes.length;) {
      const count = readSync(fd, bytes, i, bytes.length - i, i)
      check(count > 0, 'REPORT_CHANGED')
      i += count
    }
    check(unchanged(before, fstatSync(fd,{bigint:true})) && unchanged(before, info(path)) &&
      realpathSync.native(path) === path, 'REPORT_CHANGED')
    return bytes
  } finally { closeSync(fd) }
}

function png(bytes, expected) {
  check(bytes.length >= 33 && bytes.length <= maxPng && sha(bytes) === expected &&
    bytes.subarray(0,16).toString('hex') === '89504e470d0a1a0a0000000d49484452', 'IMAGE_MISMATCH')
  const width=bytes.readUInt32BE(16), height=bytes.readUInt32BE(20)
  check(width && height && width <= 4096 && height <= 4096 && width*height <= 4_194_304, 'IMAGE_SIZE')
  return {bytes, width, height, sha256:expected}
}

function latest(base) {
  const it = opendirSync(base)
  let name, stamp = -1n
  try {
    for (let i=0, item; (item = it.readSync()); i++) {
      check(i < 4096, 'CHOOSE_SESSION')
      if (!item.isDirectory() || !sessionName.test(item.name)) continue
      const time = info(join(base,item.name))?.birthtimeNs
      if (time > stamp) { name = item.name; stamp = time }
    }
  } finally { it.closeSync() }
  check(name, 'NO_SESSION')
  return name
}
function validateFrame(report, d) {
  const n = d?.attempt
  check(positive(n) && positive(d.steps) && d.steps <= 120 &&
    d.id === [report.session,report.platform,n,d.steps].join('/') &&
    d.png === 'frame-'+n+'.png' && hash(d.revision) && hash(d.sha256) &&
    hash(d.sourceSha256) && hash(d.bundleSha256) && d.inventory?.schema === 1 &&
    Array.isArray(d.inventory.objects) && Array.isArray(d.inventory.models) &&
    d.revision === sha(JSON.stringify([report.scene,d.sourceSha256,d.bundleSha256,d.inventory.models.map(m=>m.inputs)])) &&
    (d.frameMs === undefined || (Number.isFinite(d.frameMs) && d.frameMs >= 0)), 'FRAME_MISMATCH')
}
function validateAttempt(r) {
  const a=r.attempt
  check(positive(a?.id) && Array.isArray(a.files) && a.sourceSha256===sha(JSON.stringify([r.scene,a.files])) &&
    (!a.api || (hash(a.api.sourceSha256) && a.files.some(f=>f.file==='ts/engine.ts' && f.sha256===a.api.sourceSha256))) &&
    Array.isArray(a.issues) && ['ok','warning','partial','error'].includes(a.status) && typeof r.stale==='boolean')
}
function projectReport(dir, platform, game, session) {
  const bytes = read(join(dir,'latest.json'))
  const r = JSON.parse(bytes)
  check(r.schema === 1 && r.projectId === game.id && r.project === game.title &&
    r.platform === platform, 'SCOPE_MISMATCH')
  if (game.language === 'rust') {
    check(r.kind === 'cargo-check' && r.frame === null && Array.isArray(r.issues) &&
      ['error','warning','ok'].includes(r.status))
    return {key:sha(bytes), scope:session, status:r.status, issues:r.issues,
      attempt:{sourceSha256:r.sourceSha256}, stale:false, frame:null}
  }
  check(r.kind === 'scene-diagnostic' && r.scene === 'src/main.ts' &&
    typeof r.session === 'string' && /^[a-f0-9-]{36}$/.test(r.session))
  const a=r.attempt, d=r.displayed, g=r.lastGood
  validateAttempt(r)
  check(bytes.equals(read(join(dir,'attempt-'+a.id+'.json'))),'ATTEMPT_MISMATCH')
  if (d) {
    validateFrame(r,d)
    if (r.stale) {
      check(d.attempt < a.id && a.status === 'error' && a.frameId === null, 'FRAME_MISMATCH')
      const original=JSON.parse(read(join(dir,'attempt-'+d.attempt+'.json')))
      validateAttempt(original)
      check(original.scene===r.scene && original.attempt.sourceSha256===d.sourceSha256 &&
        original.attempt.bundleSha256===d.bundleSha256 && original.attempt.api?.sourceSha256===d.api?.sourceSha256 &&
        original.schema === 1 && original.session === r.session && original.platform === platform &&
        original.projectId === game.id && original.attempt?.id === d.attempt &&
        original.attempt.frameId === d.id && !original.stale &&
        JSON.stringify(original.displayed) === JSON.stringify(d), 'FRAME_MISMATCH')
    } else {
      check(a.status !== 'error' && a.frameId === d.id && a.id === d.attempt &&
        a.sourceSha256 === d.sourceSha256 && a.bundleSha256 === d.bundleSha256 &&
        a.api?.sourceSha256 === d.api?.sourceSha256, 'FRAME_MISMATCH')
    }
  } else check(d === null && a.frameId === null && a.status === 'error' && !r.stale)
  if (g) {
    const n=Number(g.id?.split('/')[2])
    check(d && positive(n) && n <= d.attempt && g.report === 'attempt-'+n+'.json' &&
      g.png === 'frame-'+n+'.png' && hash(g.sha256) && hash(g.revision), 'FRAME_MISMATCH')
    const good = n === d.attempt ? d : JSON.parse(read(join(dir,'attempt-'+n+'.json')))
    if (n !== d.attempt) validateAttempt(good)
    const actual = n === d.attempt ? good : good.displayed
    if (n !== d.attempt) check(good.schema===1 && good.scene===r.scene && good.attempt.id===n && good.session === r.session && good.projectId === game.id &&
      good.platform === platform && ['warning','ok'].includes(good.attempt.status) &&
      good.attempt.frameId === g.id && !good.stale, 'FRAME_MISMATCH')
    validateFrame(r,actual)
    check(g.id === actual.id && g.revision === actual.revision && g.sha256 === actual.sha256 &&
      actual.attempt === n, 'FRAME_MISMATCH')
  }
  return {key:sha(bytes), scope:r.session, status:a.status, issues:a.issues, stale:r.stale,
    attempt:{id:a.id,sourceSha256:a.sourceSha256,frameId:a.frameId,requestMs:r.timings?.requestMs},
    lastGood:g && {id:g.id,revision:g.revision}, frame:d, typeHash:d?.api?.sourceSha256}
}

// Pick exactly one session once, even if a second diagnose --watch starts.
export function projectScope(input, requested) {
  check(info(resolve(input))?.isDirectory(), 'INVALID_ROOT')
  const root=realpathSync.native(input)
  const manifest=join(root,'Game.json')
  const bytes=read(manifest,256*1024)
  const game=JSON.parse(bytes)
  check(game.schema===1 && typeof game.id==='string' && ['ts','rust'].includes(game.language) && /^[a-z][a-z0-9-]{0,62}$/.test(game.id) &&
    typeof game.title==='string' && /^[\p{L}\p{N}][\p{L}\p{N} _-]{0,79}$/u.test(game.title.normalize('NFC')), 'INVALID_GAME')
  const base=join(root,'.luma','diagnostics')
  const guards=[folder(root),folder(join(root,'.luma')),folder(base)]
  const session=requested ?? latest(base)
  check(sessionName.test(session), 'INVALID_SESSION')
  const dir=join(base,session)
  guards.push(folder(dir))
  const targets=new Map()
  let identity
  const description={mode:'report',project:game.title,projectId:game.id,language:game.language,session}
  function guard() {
    for (const verify of guards) verify()
    check(bytes.equals(read(manifest,256*1024)), 'SCOPE_CHANGED')
  }
  function report(platform) {
    guard()
    check(['metal','web'].includes(platform),'PLATFORM_UNAVAILABLE')
    const path=join(dir,platform)
    check(info(path)?.isDirectory(),'PLATFORM_UNAVAILABLE')
    if (!targets.has(platform)) targets.set(platform,folder(path))
    targets.get(platform)()
    const data=projectReport(path,platform,game,session)
    guard()
    targets.get(platform)()
    identity ??= data.scope
    check(data.scope === identity,'SESSION_CHANGED')
    return data
  }
  // Bind the protocol UUID before the first request, if already published.
  for (const target of ['metal','web']) {
    const part=join(dir,target)
    if (info(part)) {
      targets.set(target,folder(part))
      if (info(join(part,'latest.json'))) report(target)
    }
  }
  return {
    async status() {
      guard()
      return {...description,platforms:['metal','web'].filter(p=>info(join(dir,p))?.isDirectory())}
    },
    async capture(platform,image) {
      const data=report(platform)
      if (image) {
        check(data.frame,'NO_FRAME')
        const file=join(dir,platform,'frame-'+data.frame.attempt+'.png')
        data.image=png(read(file,maxPng),data.frame.sha256)
      }
      guard()
      targets.get(platform)()
      return {...data,platform,description}
    },
    async valid(pin) { return report(pin.platform).key===pin.key },
  }
}

// A private UNIX socket carries three fixed, authenticated requests, not MCP.
// Never accept a host name, port, socket path or command from the client.
function request(socket, secret, op) {
  return new Promise((resolve,reject)=>{
    const connection=createConnection({path:socket})
    const parts=[]
    let length=0
    const fail=()=>{ connection.destroy(); reject(new ScopeError('SESSION_CLOSED')) }
    const timeout=setTimeout(fail,5000)
    connection.once('close',()=>clearTimeout(timeout))
    connection.once('error',fail)
    connection.once('connect',()=>connection.write(secret+op))
    connection.on('data',bytes=>{
      length+=bytes.length
      if(length>maxReport+maxPng) fail()
      else parts.push(bytes)
    })
    connection.once('end',()=>{
      try {
        const data=Buffer.concat(parts)
        const size=data.readUInt32BE(0)
        check(size>0 && size<=maxReport && 4+size<=data.length)
        const report=JSON.parse(data.toString('utf8',4,4+size))
        check(report.schema===1)
        if(report.error) {
          check(['BUSY','DENIED','TOO_LARGE','NOT_READY'].includes(report.error))
          reject(new ScopeError(report.error))
        } else {
          check(op==='I' ? data.length>4+size : data.length===4+size)
          resolve({report, bytes:data.subarray(4+size)})
        }
      } catch { fail() }
    })
  })
}

export function editorScope(token) {
  check(typeof token==='string' && hash(token), 'SESSION_REQUIRED')
  const root='/private/tmp/luma-'+token.slice(0,32), path=join(root,'view')
  const guard=folder(root), socket=info(path)
  const owner=BigInt(process.getuid())
  check(info(root).uid===owner && !(info(root).mode & 0o077n) &&
    socket?.isSocket() && socket.uid===owner && !(socket.mode & 0o077n),'SESSION_CLOSED')
  let session
  async function ask(op) {
    guard()
    check(same(socket,info(path)), 'SESSION_CLOSED')
    const {report:r,bytes}=await request(path,token.slice(32),op)
    check(hash(r.session) && r.session!==token,'SESSION_CLOSED')
    session ??=r.session
    check(r.session===session,'SESSION_CLOSED')
    return {r,bytes}
  }
  const describe=r=>({mode:'editor',session:r.session,scene:r.scene,images:r.images,platforms:['metal']})
  return {
    async status(){return describe((await ask('?')).r)},
    async capture(platform,image) {
      check(platform==='metal','PLATFORM_UNAVAILABLE')
      const {r,bytes}=await ask(image?'I':'S')
      check(r.frame?.id===session+'/metal/'+r.sequence && hash(r.frame.revision) &&
        r.frame.inventory?.schema===1 && Array.isArray(r.issues),'FRAME_MISMATCH')
      return {...r,platform,description:describe(r),
        image:image?png(bytes,r.frame.sha256):null,typeHash:r.typeHash,key:r.frame.id}
    },
    async valid(pin) {
      const {r}=await ask('?')
      check(r.session===pin.description.session && (!pin.image || r.images),'SESSION_CLOSED')
      return r.sequence===pin.sequence
    },
  }
}
