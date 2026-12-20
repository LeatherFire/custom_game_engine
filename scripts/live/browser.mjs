import { execFileSync, spawn } from 'node:child_process'
import { once, EventEmitter } from 'node:events'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { serve } from '../dev.mjs'
import { startChromeTrace } from './chrome-trace.mjs'
import { instrument } from './page.mjs'

// The pipe belongs solely to this empty, temporary profile. No port is exposed.
function connect(child) {
  let seq = 0, data = ''
  const requests = new Map(), events = new EventEmitter()
  child.stdio[4].setEncoding('utf8').on('data', part => {
    data += part
    while (data.includes('\0')) {
      const end = data.indexOf('\0')
      const msg = JSON.parse(data.slice(0,end))
      data = data.slice(end+1)
      if (!msg.id) events.emit(msg.method, msg.params)
      else {
        const pending = requests.get(msg.id)
        requests.delete(msg.id)
        if (msg.error) pending?.reject(Error(msg.error.message))
        else pending?.resolve(msg.result)
      }
    }
  })
  child.once('exit', () => {
    for (const p of requests.values()) p.reject(Error('Chrome closed'))
    requests.clear()
  })
  const send = (method,params = {},sessionId) => {
    const p = Promise.withResolvers()
    requests.set(++seq,p)
    child.stdio[3].write(JSON.stringify({id:seq,method,params,sessionId}) + '\0')
    return p.promise
  }
  const on = (event, fn) => {
    events.on(event, fn)
    return () => events.off(event, fn)
  }
  return {send,on}
}

export async function webRun(dir, route, gpu, observe, ssr, build, scene = 'walk') {
  const source = instrument(readFileSync('web/app.js', 'utf8'),route,gpu)
  const served = new Set()
  const server = createServer((req,res) => {
    if (build && (req.url === '/luma.js' || req.url === '/luma_bg.wasm')) {
      served.add(req.url)
      const type = req.url.endsWith('.wasm') ? 'application/wasm' : 'text/javascript'
      res.writeHead(200,{'Content-Type':type,'Cache-Control':'no-store'})
      return res.end(readFileSync(join(build,req.url.slice(1))))
    }
    if (req.url !== '/app.js') return serve(req,res)
    res.writeHead(200,{'Content-Type':'text/javascript','Cache-Control':'no-store'})
    res.end(source)
  })
  server.listen(0,'127.0.0.1')
  await once(server,'listening')
  const temp = mkdtempSync(join(tmpdir(),'luma-live-'))
  const chrome = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
  const child = spawn(chrome, ['--remote-debugging-pipe','--user-data-dir='+temp,'--no-first-run',
    '--no-default-browser-check','--disable-background-networking','--disable-extensions',
    '--window-position=0,30','--window-size=1170,780','about:blank'], {stdio:['ignore','ignore','ignore','pipe','pipe']})
  const exit = once(child,'exit')
  const timer = setTimeout(() => child.kill(), 65000)
  const stopMemory = observe(child.pid)
  const {send,on} = connect(child)
  try {
    const version = (await send('Browser.getVersion')).product
    const {targetInfos} = await send('Target.getTargets')
    const page = targetInfos.find(t => t.type === 'page' && t.url === 'about:blank')
    if (!page) throw Error('Temporary tab did not open')
    const {sessionId} = await send('Target.attachToTarget',{targetId:page.targetId,flatten:true})
    const call = (name,args) => send(name,args,sessionId)
    await call('Page.enable')
    await call('Runtime.enable')
    // Page.bringToFront selects the tab but macOS may still have another
    // window in front of this temporary browser. Activate only our own PID,
    // before tracing. Keep normal visibility and compositor checks enabled.
    execFileSync('/usr/bin/osascript', ['-l','JavaScript','-e',
      `ObjC.import("AppKit"); $.NSRunningApplication.runningApplicationWithProcessIdentifier(${child.pid}).activateWithOptions(0)`])
    await call('Page.bringToFront')
    await call('Emulation.setDeviceMetricsOverride',{width:960,height:540,deviceScaleFactor:2,mobile:false})
    // Rendering errors stop requestAnimationFrame before the live promise can
    // resolve. Surface that error instead of waiting for the process timeout.
    const errors = [], failed = Promise.withResolvers()
    const fail = message => {
      errors.push(message)
      failed.resolve({result:{}})
    }
    on('Runtime.exceptionThrown', e => fail(e.exceptionDetails.exception?.description || e.exceptionDetails.text))
    on('Runtime.consoleAPICalled', e => { if (e.type === 'error') fail(e.args.map(a => a.value || a.description).join(' ')) })
    const stop = await startChromeTrace(send,on)
    const loaded = Promise.withResolvers()
    const off = on('Page.loadEventFired',loaded.resolve)
    await call('Page.navigate',{url:'http://127.0.0.1:'+server.address().port+'/?scene='+encodeURIComponent(scene)+(ssr?'&reflections=ssr':'')})
    await loaded.promise
    off()
    await call('Page.bringToFront')
    const {result,exceptionDetails} = await Promise.race([failed.promise,call('Runtime.evaluate',{
      expression: 'globalThis.liveResult.then(r => ({...r, scene:document.body.dataset.scene}))', awaitPromise:true, returnByValue:true,
    })])
    if (exceptionDetails || !result.value || errors.length) throw Error('Live run failed: '+[...errors,result.description].join(' ').slice(0,800))
    if (result.value.scene !== scene) throw Error('Unexpected live scene: '+result.value.scene)
    if (build && served.size !== 2) throw Error('Expected JS and WASM from the selected build')
    const {rows,first,ready,start,reports} = result.value
    stopMemory()
    await delay(350)
    const trace = await stop()
    writeFileSync(join(dir,'trace.json'),JSON.stringify({version,first,ready,start,...trace})+'\n')
    const fields = ['start','stamp','scripted','rendered','submitted','route','keys','dx','dt']
    const tsv = rows.map((row,i)=>[i,...fields.map(k=>row[k].toFixed(5))].join('\t'))
    writeFileSync(join(dir,'host.tsv'),['id\t'+fields.join('\t'),...tsv,''].join('\n'))
    if (rows[0]?.probes) {
      const head = 'id\tgrid\tchanged\tfixed\tlive\trecord\treuse\tsamples\tbytes\tserial\tstatus\tfaces\tcenter'+(rows[0].probes.length===14?'\tpatch\tpatch_triangles':'')
      const events = rows.map((r,i)=>[i,...r.probes].join('\t'))
      writeFileSync(join(dir,'probes.tsv'),[head,...events,''].join('\n'))
    }
    if (gpu) writeFileSync(join(dir,'gpu.txt'),reports.join('\n---\n'))
    if (!trace.valid) throw Error('Chrome trace: '+trace.reason)
    return {version, submissions:rows.length, presentations:trace.presentMs.length, first}
  } finally {
    stopMemory()
    server.close()
    if (child.exitCode === null && !child.signalCode) {
      await send('Browser.close').catch(()=>{})
      await exit
    }
    clearTimeout(timer)
    rmSync(temp,{recursive:true,force:true,maxRetries:3})
  }
}
