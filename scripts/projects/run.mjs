import {once} from 'node:events'
import {spawn} from 'node:child_process'
import {rmSync,watch,existsSync} from 'node:fs'
import {join} from 'node:path'
import {bundle,prepare,writeBundle} from './build.mjs'
import {serve,projectPort} from './serve.mjs'
export {serve,projectPort}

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

export async function watchGame(root,dir,platform,initial,onRefresh) {
  let timer, version = 0, closed = false
  const refresh = (_,name) => {
    if (name && !name.endsWith('.ts') && !name.endsWith('.luma.scene.json')) return
    const revision = ++version
    clearTimeout(timer)
    timer = setTimeout(async () => {
      try {
        const source = await bundle(root)
        if (closed || revision !== version) return
        writeBundle(dir,source,platform)
        console.log('Güncellendi · game.js')
        onRefresh?.(null)
      } catch (error) {
        if (!closed && revision === version) {console.error(error.message);onRefresh?.(error)}
      }
    },150)
  }
  const watchers = ['src','scenes'].map(folder=>join(root,folder)).filter(existsSync)
    .map(path=>watch(path,{recursive:true},refresh))
  const stop = () => { closed = true; clearTimeout(timer); for(const watcher of watchers) watcher.close() }
  // İlk Cargo derlemesi sürerken kaydedilen değişikliği de al.
  try {
    const current = await bundle(root)
    if (!version && current !== initial) writeBundle(dir,current,platform)
    return stop
  } catch (error) { stop(); throw error }
}

export async function run(project,platform,options) {
  const {dir,artifact,source} = await prepare(project,[platform],true)
  let close
  try {
    if (project.game.language === 'ts' && !options.smoke) close = await watchGame(project.root,dir,platform,source)
    if (platform === 'metal') {
      // Eski Rust girişleri --smoke seçeneğini yalnız birinci sırada okur.
      const args = options.smoke ? ['--smoke'] : []
      if (options['frame-gen']) args.push('--frame-gen')
      await execute(artifact,args,dir)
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
