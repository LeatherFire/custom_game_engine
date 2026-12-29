// Optional macOS diagnostic for --activity. Compare the game's GPU clients
// to the rest of the machine, in aggregate. Never log a pid, client or name.
// This counter sums command durations; overlap is possible. It is NOT a
// measure of GPU occupancy or proof of contention.
import {execFile} from 'node:child_process'

export function activity(proc) {
  const previous=new Map(), frames=[]
  let pending=false, epoch, ready=false
  const trace=chunk=>{
    const start=/Trace begins (\d+) us/.exec(chunk)
    if(start)epoch=performance.now()-Number(start[1])/1000
  }
  proc.stderr.on('data',trace)
  const timer=setInterval(()=>{
    if(pending)return
    pending=true
    const t=performance.now()
    execFile('ioreg',['-r','-c','AGXDeviceUserClient'],{maxBuffer:8000000,timeout:1500},(error,out)=>{
      pending=false
      if(error)return
      const next=new Map()
      let editor=0, other=0
      for(const entry of out.split('+-o AGXDeviceUserClient')){
        const owner=/pid (\d+),/.exec(entry)
        const id=/\bid (0x\w+)/.exec(entry)?.[1]
        if(!owner || !id)continue
        let ns=0
        for(const m of entry.matchAll(/"accumulatedGPUTime"=(\d+)/g)) ns+=Number(m[1])
        const delta=Math.max(0,ns-(previous.get(id)??ns))
        next.set(id,ns)
        if(Number(owner[1])===proc.pid)editor+=delta
        else other+=delta
      }
      if(ready && next.size) frames.push({t,readMs:Math.round(performance.now()-t),editorUs:Math.round(editor/1000),otherUs:Math.round(other/1000)})
      previous.clear()
      for(const [id,ns] of next)previous.set(id,ns)
      ready=next.size!==0
    })
  },200)
  timer.unref()
  return ()=>{
    clearInterval(timer)
    proc.stderr.off('data',trace)
    if(!epoch || !frames.some(f=>f.editorUs))return []
    return frames.map(({t,...values})=>({timeMs:Math.round(t-epoch),...values})).filter(f=>f.timeMs>=0)
  }
}
