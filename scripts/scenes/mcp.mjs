// Only stable node IDs and public telemetry are exposed. Use the ordinary
// stdio client with a pinned report. No new write or execution capability.
import {connect} from '../mcp/client.mjs'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'

export async function inspect(root,doc) {
  const c=await connect(['--project',resolve(root)])
  const report={}
  try{
    for(const platform of ['metal','web']){
      const snap=await c.call('snapshot',{platform})
      const {pin}=snap
      const query=(group,args={})=>c.call('items',{pin,group,...args})
      const nodes=[]
      let offset=0
      do{
        const page=await query('nodes',{limit:50,offset})
        nodes.push(...page.items)
        offset=page.next
      }while(offset!==null)
      assert.equal(snap.counts.nodes,doc.nodes.length)
      assert.deepEqual(nodes.map(n=>[n.id,n.parent]),doc.nodes.map(n=>[n.id,n.parent??null]))
      assert(nodes.every(n=>n.document==='main' && !('name' in n) && !('transform' in n)))
      const bound=nodes.filter(n=>n.vehicle!=null)
      assert.equal(bound.length,snap.counts.vehicles)
      const vehicles=[]
      for(const {vehicle,id} of bound){
        const found=await query('vehicles',{id:vehicle})
        assert.equal(found.total,1)
        const state=found.items[0]
        assert.equal(state.wheels.length,4)
        assert(state.wheels.every(w=>w.contact && w.load>0))
        assert(state.rpm>0 && state.gear===1)
        vehicles.push({id,runtimeId:vehicle,gear:state.gear,wheels:state.wheels.length,contacts:state.wheels.filter(w=>w.contact).length})
      }
      assert.equal((await c.call('type',{pin,name:'LoadedScene'})).type.members.vehicle.kind,'method')
      report[platform]={nodes:nodes.length,vehicles,issues:snap.counts.issues,frameSha256:snap.frame.sha256}
    }
    return report
  }finally{await c.close()}
}
if(import.meta.main){
  const {readFileSync}=await import('node:fs')
  console.log(JSON.stringify(await inspect(process.argv[2],JSON.parse(readFileSync(resolve(process.argv[2],'scenes/main.luma.scene.json'),'utf8'))),null,2))
}
