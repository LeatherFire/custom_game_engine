// UI06 · Rebuild and exercise the macOS editor in a private scratch folder.
// Optional --before is a trusted local editor executable from an earlier build.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {parseArgs} from 'node:util'

const {values:{check,before}}=parseArgs({options:{check:{type:'boolean'},before:{type:'string'}}})
const pictures=['scene','grid','camera','snap','find','palette','light','compact','compact-settings']
const outliner=['rename','casting','search','waiting','admitted']
const series=['before-hidden','after-hidden','before-panel','after-panel']
const pngs=(dir,list=pictures)=>Object.fromEntries(list.map(name=>{
  const data=readFileSync(join(dir,name+'.png'))
  assert.equal(data.subarray(0,8).toString('hex'),'89504e470d0a1a0a',name)
  const size=[data.readUInt32BE(16),data.readUInt32BE(20)]
  assert.deepEqual(size,name.startsWith('compact')?[1280,760]:[2560,1708])
  return [name,createHash('sha256').update(data).digest('hex')]
}))
function record(dir,list) {
  writeFileSync(join(dir,'images.json'),JSON.stringify(pngs(dir,list),null,2)+'\n')
}
function compareTargets(dir) {
  const [header,...rows]=readFileSync(join(dir,'platform.tsv'),'utf8').trim().split('\n')
  const scenes=['main','lantern','nature','atelier']
  assert.equal(header,'scene\tframe\tphase\tmae\ttemporal\tlag\tpeak\tx\ty\tgt3\tgt10\tgt32')
  assert.equal(rows.length,scenes.length*37)
  for(const id of scenes) {
    const frames=rows.map(s=>s.split('\t')).filter(r=>r[0]===id)
    assert.equal(frames.length,37)
    let errors=0,outliers=0
    for(const [i,row] of frames.entries()) {
      assert.equal(Number(row[1]),i)
      assert.equal(row.length,12)
      const mae=Number(row[3]),peak=Number(row[6]),count=Number(row[11])
      assert(mae>=0&&mae<1&&peak>=mae&&peak<=255)
      assert(Number.isSafeInteger(count)&&count>=0&&count<=1920*1080)
      errors+=mae
      outliers+=count
    }
    console.log('UI06 · '+id+' · RGB '+(errors/frames.length).toFixed(6)+' · >32 '+outliers)
  }
}
function inspect(dir,paired,list=pictures) {
  const hashes=pngs(dir,list)
  assert.deepEqual(hashes,JSON.parse(readFileSync(join(dir,'images.json'))))
  assert.equal(new Set(Object.values(hashes)).size,list.length)
  if(paired) for(const name of check?['frames','repeat']:['frames']) {
    const [header,...samples]=readFileSync(join(dir,name+'.tsv'),'utf8').trim().split('\n')
    assert.equal(header,'source\tpanel\tround\tframe\tns')
    assert.equal(samples.length,series.length*2*180)
    const times=new Map()
    for(const [rowIndex,line] of samples.entries()) {
      const [source,panel,round,frame,ns]=line.split('\t')
      const set=source+'-'+panel
      const n=Number(ns)
      assert(series.includes(set)&&['1','2'].includes(round))
      assert.equal(Number(frame),rowIndex%180)
      assert(Number.isSafeInteger(n)&&n>0)
      const column=set+'-'+round
      if(!times.has(column)) times.set(column,[])
      assert.equal(times.get(column).length,Number(frame))
      times.get(column).push(n)
    }
    for(const key of series){
      const values=[1,2].flatMap(n=>{
        const run=times.get(key+'-'+n)
        assert.equal(run.length,180)
        return run
      }).sort((a,b)=>a-b)
      const mean=values.reduce((s,v)=>s+v,0)/values.length
      const p95=values[Math.ceil(values.length*0.95)-1]
      const median=(values[values.length/2-1]+values[values.length/2])/2
      console.log('UI06 · '+name+' · '+key+' · '+(mean/1e6).toFixed(3)+' ms / median '+(median/1e6).toFixed(3)+' ms / p95 '+(p95/1e6).toFixed(3)+' ms')
    }
  }
  console.log('UI06 · '+list.length+' görüntü · '+dir)
}
if(check) {
  compareTargets('output/studio')
  inspect('output/studio/outliner',true,outliner)
  inspect('output/studio',true)
} else {
  assert.equal(process.platform,'darwin','Metal ve macOS gerekir')
  mkdirSync('.tools/ui06',{recursive:true})
  const dir=mkdtempSync(resolve('.tools/ui06/work-'))
  const {createPier}=await import('./pier/create.mjs')
  const env={...process.env,LUMA_UI06_CAPTURE:dir,LUMA_UI06_SCENE:'main',
    LUMA_STYLE_PROJECT:createPier(join(dir,'pier'),'ts'),LUMA_STYLE_CAPTURE:join(dir,'styles'),
    LUMA_OUTLINER_CAPTURE:join(dir,'outliner'),
    LUMA_EDITOR_LANG:'tr', LUMA_EDITOR_EDITS:join(dir,'edits'),
    LUMA_EDITOR_LAYOUT:join(dir,'layout'), LUMA_EDITOR_PROJECTS:join(dir,'projects')}
  for(const key of ['LUMA_EDIT_CAPTURE','LUMA_WORKSPACE_CAPTURE','LUMA_HUB_E2E','LUMA_HUB_CAPTURE']) delete env[key]
  const run=(file,...args)=>execFileSync(file,args,{env,stdio:'inherit'})
  const build=['--release','--locked','--features','editor']
  const serial='--test-threads=1'
  run('npm','run','build')
  // These integration tests create and edit their own disposable projects.
  // Use test:hub, test:scenes, test:vehicles, test:sedan, test:impact and
  // test:selection, test:area, test:visibility, test:sets, test:rules, test:prefabs or vehicle:look for fixtures that require their own projects.
  const projects=['project_jobs_use_real_cli_and_keep_sources','edit_save_reopen_with_metal',
    'drive_and_restore_with_metal','studio_returns_to_unsaved_circuit_with_metal',
    'panel_studio_restores_document_with_metal','pointer_look_with_metal',
    'timing_history_with_metal','impact_preview_with_metal','turning_look_with_metal','project_obstacle_with_metal','project_selection_with_metal','project_area_with_metal','project_visibility_with_metal','project_sets_with_metal','project_rules_with_metal','project_prefabs_with_metal']
  run('cargo','test',...build,'--bin','luma-engine','--','--include-ignored',serial,'--nocapture',
    ...projects.flatMap(name=>['--skip',name]))
  run('cargo','test',...build,'--lib','editor_pick','--','--include-ignored',serial,'--nocapture')
  run('cargo','test',...build,'--test','editor','--','--ignored',serial,'--nocapture')
  record(join(dir,'outliner'),outliner)
  inspect(join(dir,'outliner'),false,outliner)
  record(dir,pictures)
  if(before) {
    run('cargo','build',...build,'--bin','luma-engine')
    const metadata=JSON.parse(execFileSync('cargo',['metadata','--locked','--format-version=1','--no-deps']))
    const after=join(metadata.target_directory,'release/luma-engine')
    const samples=['source\tpanel\tround\tframe\tns']
    for(const round of [1,2]){
      for(const name of round===1 ? series : series.toReversed()){
        const [source,panel]=name.split('-')
        const args=['--scene','main','--bench-frames']
        if(panel==='panel')args.push('--panel')
        const output=execFileSync(source==='before'?resolve(before):after,args,{env,encoding:'utf8'})
        assert.match(output,/Metal 1920×1080 · main · DDGI \+ SSGI · Local \+ SSR .*180 frames · CPU \+ GPU/)
        assert.equal(output.includes('Editor workspace'),panel==='panel')
        const values=output.match(/^frames_ns\t([0-9,]+)$/m)[1].split(',')
        assert.equal(values.length,180)
        values.forEach((n,i)=>samples.push([source,panel,round,i,n].join('\t')))
      }
    }
    writeFileSync(join(dir,'frames.tsv'),samples.join('\n')+'\n')
  }
  inspect(dir,Boolean(before))
}
