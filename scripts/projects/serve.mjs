import {once} from 'node:events'
import {createServer} from 'node:http'
import {readFileSync} from 'node:fs'
import {extname} from 'node:path'
import {file} from './resources.mjs'

const types = {
  '.html':'text/html; charset=utf-8', '.css':'text/css; charset=utf-8', '.js':'text/javascript; charset=utf-8',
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

export function projectPort(id) {
  if (!id) return 0
  let hash = 0
  for (const c of id) hash = (Math.imul(hash,31) + c.charCodeAt(0)) >>> 0
  return 20000 + hash % 20000
}
