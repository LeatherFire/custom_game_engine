// Integration harness. Always run the trusted engine script, never a project's luma.mjs.
import {Client} from '@modelcontextprotocol/client'
import {StdioClientTransport} from '@modelcontextprotocol/client/stdio'
import {fileURLToPath} from 'node:url'
import assert from 'node:assert/strict'

const server=fileURLToPath(new URL('./server.mjs',import.meta.url))
export async function connect(args,token) {
  const transport = new StdioClientTransport({
    command:process.execPath, args:[server,...args], cwd:fileURLToPath(new URL('../../',import.meta.url)),
    env:token?{LUMA_MCP_SESSION:token}:{},
  })
  const client = new Client({name:'luma-check',version:'1.0.0'})
  await client.connect(transport)
  const api=await client.listTools()
  assert.deepEqual(api.tools.map(t=>t.name).sort(),['luma_image','luma_items','luma_snapshot','luma_type'])
  assert(api.tools.every(t=>t.annotations?.readOnlyHint && !t.annotations.openWorldHint && !t.annotations.destructiveHint))
  assert.deepEqual((await client.listResources()).resources.map(r=>r.uri),['luma://session/status'])
  async function call(name,args={},expectedError) {
    const response=await client.callTool({name:'luma_'+name,arguments:args})
    if(expectedError) {
      assert(response.isError)
      assert.match(response.content[0].text,expectedError)
      return
    }
    assert(!response.isError,response.content[0].text.slice(0,100))
    const data=JSON.parse(response.content[0].text)
    assert.deepEqual(data,response.structuredContent)
    if(response.content[1]) data.bytes=Buffer.from(response.content[1].data,'base64')
    return data
  }
  return {client,call,async status(){
    return JSON.parse((await client.readResource({uri:'luma://session/status'})).contents[0].text)
  },close:()=>client.close()}
}
