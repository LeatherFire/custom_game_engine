import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { existsSync } from 'node:fs'
import { readFile, realpath } from 'node:fs/promises'
import { createServer } from 'node:http'
import { extname, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const types = {
  '.wav': 'audio/wav',
  '.txt': 'text/plain; charset=utf-8',
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript',
  '.wasm': 'application/wasm', '.glb': 'model/gltf-binary', '.gltf': 'model/gltf+json',
  '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg',
}

// Only publish the gallery and its named assets. The output folder also holds the Mac app.
const sharedScenes = ['car', 'architecture', 'nature', 'studio', 'chrome']
const baseScenes = ['metal', 'lantern', ...sharedScenes]
const nativeScenes = [...baseScenes, 'studio-blue']
const skyScenes = ['sky', 'sunset']
const opticsScenes = [...baseScenes, 'sky', 'hall', 'atelier']
const browserScenes = ['three', 'three-lit', 'web', 'web-model', ...sharedScenes, 'studio-blue', ...skyScenes, 'hall', 'atelier', 'atelier-detail']
const archivedScenes = ['metal', 'lantern', 'car', 'architecture', 'nature', 'atelier', 'atelier-detail']
const lightingScenes = ['metal', 'chrome', 'atelier-detail', 'atelier', 'car', 'architecture', 'hall', 'studio']
const gallery = new Set([
  'compare.html', 'alignment.js', 'sky-later.png', 'hall.png', 'atelier.png', 'opaque/atelier.png',
  'atelier-detail.png', 'dof/atelier-detail.png',
  'wind-shadows/previous.png', 'wind-shadows/current.png',
  'horizon/metal.png', 'horizon/lantern.png',
  ...skyScenes.map(id => `${id}.png`),
  ...opticsScenes.flatMap(id => [`simple/${id}.png`, `dof/${id}.png`]),
  ...[...nativeScenes, ...skyScenes].map(id => `static/${id}.png`),
  ...nativeScenes.flatMap(id => [`${id}.png`, `ssgi/${id}.png`, `ssr/${id}.png`]),
  ...archivedScenes.map(id => `before/${id}.png`),
  ...lightingScenes.map(id => `light-before/${id}.png`),
  ...browserScenes.map(id => `playwright/${id}.png`),
])

export function isGalleryFile(file) {
  return gallery.has(file)
}

export async function resource(url) {
  const path = decodeURIComponent(url.split('?')[0])
  if (!path.startsWith('/') || path.includes('\\') || path.split('/').includes('..')) {
    throw new Error('Invalid path')
  }
  let dir = 'dist'
  let file = path.slice(1)
  if (['/', '/index.html', '/app.js'].includes(path)) {
    dir = 'web'
    file ||= 'index.html'
  } else if (path.startsWith('/compare/')) {
    dir = 'output'
    file = path.slice('/compare/'.length) || 'compare.html'
    if (!isGalleryFile(file)) throw new Error('Invalid gallery path')
  } else if (path.startsWith('/assets/')) {
    dir = 'assets'
    file = path.slice('/assets/'.length)
  } else if (path.startsWith('/three/')) {
    dir = 'node_modules/three/build'
    file = path.slice('/three/'.length)
  } else if (['/reference/three.html', '/reference/three.mjs'].includes(path)) {
    dir = 'reference'
    file = path.slice('/reference/'.length)
  }
  const root = await realpath(dir)
  const target = await realpath(resolve(root, file))
  if (!target.startsWith(root + sep)) throw new Error('Invalid path')
  return { type: types[extname(target)] ?? 'application/octet-stream', body: await readFile(target) }
}

export async function serve(request, response) {
  if (!['GET', 'HEAD'].includes(request.method)) {
    response.writeHead(405).end()
    return
  }
  try {
    const { body, type } = await resource(request.url)
    response.writeHead(200, {
      'Content-Type': type,
      'Content-Length': body.length,
      'Cache-Control': 'no-store',
      'X-Content-Type-Options': 'nosniff',
    })
    response.end(request.method === 'GET' ? body : undefined)
  } catch {
    response.writeHead(404).end('Not found')
  }
}

async function main() {
  const editor = process.argv[2] === 'editor'
  if (editor && process.platform !== 'darwin') throw new Error('Luma Editor için macOS gerekiyor.')
  const { watchGame } = await import('./bundle.mjs')
  const watch = await watchGame()
  let child
  async function run(command, ...args) {
    child = spawn(command, args, { stdio: 'inherit' })
    const [code, signal] = await once(child, 'exit')
    child = undefined
    if (code !== 0) throw new Error(`${command} exited with ${signal ?? code}`)
  }

  const server = createServer(serve)
  function shutdown() {
    child?.kill()
    server.close()
  }
  process.once('SIGINT', shutdown)
  process.once('SIGTERM', shutdown)
  try {
    if (editor) {
      await run('cargo', 'run', '--release', '--locked', '--features', 'editor',
        '--bin', 'luma-engine', '--', ...process.argv.slice(3))
      return
    }
    if (process.argv[2] !== 'web') {
      await run('cargo', 'run', '--release', '--', ...process.argv.slice(2))
      return
    }
    await run('cargo', 'build', '--release', '--lib', '--target', 'wasm32-unknown-unknown')
    const local = '.tools/wasm-bindgen'
    await run(existsSync(local) ? local : 'wasm-bindgen',
      '--target', 'web', '--out-dir', 'dist', '--out-name', 'luma',
      'target/wasm32-unknown-unknown/release/luma_engine.wasm')
    server.listen(5173, '127.0.0.1')
    await once(server, 'listening')
    console.log('Luma • http://localhost:5173/')
    await once(server, 'close')
  } finally {
    await watch.dispose()
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(error => {
    console.error(error.message)
    process.exitCode = 1
  })
}
