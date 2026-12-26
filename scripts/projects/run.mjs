import {once} from 'node:events'
import {spawn} from 'node:child_process'
import {createServer} from 'node:http'
import {readFileSync,rmSync,watch} from 'node:fs'
import {extname,join} from 'node:path'
import {bundle,prepare,writeBundle} from './build.mjs'
import {file} from './resources.mjs'

const types = {
  '.html':'text/html; charset=utf-8', '.js':'text/javascript; charset=utf-8',
  '.wasm':'application/wasm', '.gltf':'model/gltf+json', '.glb':'model/gltf-binary',
  '.wav':'audio/wav', '.png':'image/png', '.jpg':'image/jpeg',
}

// Yalnız bu çalıştırmaya ayrılmış oyun kopyasını sun. Proje kaynakları ve diğer çıktılar dışarıda.
export async function serve(dir, port=0) {
  const server = createServer((req,res) => {
    if (!['GET','HEAD'].includes(req.method)) return res.writeHead(405).end()
    try {
      if (req.headers.host !== '127.0.0.1:' + server.address().port || !req.url.startsWith('/')) throw Error()
      const path = decodeURIComponent(req.url.split('?')[0].slice(1)) || 'index.html'
      const bytes = readFileSync(file(dir,path))
      res.writeHead(200,{'Content-Type':types[extname(path)] ?? 'application/octet-stream',
        'Content-Length':bytes.length,'Cache-Control':'no-store','X-Content-Type-Options':'nosniff'})
      res.end(req.method === 'HEAD' ? undefined : bytes)
    } catch { res.writeHead(404).end() }
  })
  server.listen(port,'127.0.0.1')
  await once(server,'listening')
  return server
}

export async function execute(command,args,cwd) {
  const child = spawn(command,args,{cwd,stdio:'inherit'})
  const stop = () => child.kill('SIGTERM')
  process.once('SIGINT',stop)
  process.once('SIGTERM',stop)
  try {
    const [code,signal] = await once(child,'exit')
    if (code !== 0 && !['SIGINT','SIGTERM'].includes(signal)) process.exitCode = code ?? 1
  } finally {
    process.off('SIGINT',stop)
    process.off('SIGTERM',stop)
  }
}

async function watchGame(root,dir,platform,initial) {
  let timer, version = 0, closed = false
  const watcher = watch(join(root,'src'),{recursive:true},(_,name) => {
    if (name && !name.endsWith('.ts')) return
    const revision = ++version
    clearTimeout(timer)
    timer = setTimeout(async () => {
      try {
        const source = await bundle(root)
        if (closed || revision !== version) return
        writeBundle(dir,source,platform)
        console.log('Güncellendi · game.js')
      } catch (error) {
        if (!closed && revision === version) console.error(error.message)
      }
    },150)
  })
  const stop = () => { closed = true; clearTimeout(timer); watcher.close() }
  // İlk Cargo derlemesi sürerken kaydedilen değişikliği de al.
  try {
    const current = await bundle(root)
    if (!version && current !== initial) writeBundle(dir,current,platform)
    return stop
  } catch (error) { stop(); throw error }
}

export function projectPort(id) {
  if (!id) return 0
  let hash = 0
  for (const c of id) hash = (Math.imul(hash,31) + c.charCodeAt(0)) >>> 0
  return 20000 + hash % 20000
}

export async function run(project,platform,options) {
  const {dir,artifact,source} = await prepare(project,[platform],true)
  let close
  try {
    if (project.game.language === 'ts' && !options.smoke) close = await watchGame(project.root,dir,platform,source)
    if (platform === 'metal') {
      await execute(artifact,options.smoke ? ['--smoke'] : [],dir)
    } else {
      // Web storage is origin-scoped. Give each project a stable default origin on restart.
      const port = options.port ?? projectPort(project.game.id)
      const server = await serve(dir,Number(port)).catch(error => {
        if (error.code === 'EADDRINUSE') throw Error('Port kullanımda · ' + port +
          '. Önceki oturumu kapatın veya --port seçin. Başka portta kayıtlar ayrıdır.')
        throw error
      })
      const stop = () => server.close()
      process.once('SIGINT',stop)
      process.once('SIGTERM',stop)
      console.log('http://127.0.0.1:' + server.address().port + '/')
      await once(server,'close')
      process.off('SIGINT',stop)
      process.off('SIGTERM',stop)
    }
  } finally {
    close?.()
    if (dir !== project.root) rmSync(dir,{recursive:true,force:true})
  }
}
