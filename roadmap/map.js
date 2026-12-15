// Local file friendly. The checked-in plan is the only source of completion state.
const {groups, byScope, criteria, queue, labels, completed, verified} = roadmap
const tasks = groups.flatMap(group => group.items.map(t => ({ ...t, group })))
const find = id => tasks.find(t => t.id === id)
const byId = id => document.getElementById(id)
const panel = byId('panel'), tree = byId('tree'), search = byId('search'), filter = byId('filter')
const narrow = matchMedia('(max-width: 760px)')
const lower = x => x.toLocaleLowerCase('tr').replaceAll('ı','i')
const matches = (t, value) => !value || value === t.status ||
  (value === 'open' && !['done','proposal'].includes(t.status))
const symbol = {done:'✓', blocked:'!', deferred:'Ⅱ', decision:'◇', next:'→', active:'◉', waiting:'◷', proposal:'○'}
function add(parent,tag,text,style) {
  const e = document.createElement(tag)
  if (style) e.className = style
  if (text) e.textContent = text
  parent.append(e)
  return e
}
function button(parent, text, target, style) {
  const b = add(parent, 'button', text, style)
  b.dataset.target = target
  return b
}
byId('date').textContent = new Date(roadmap.updated+'T12:00:00').toLocaleDateString('tr',{dateStyle:'long'})
byId('mission').textContent = roadmap.mission
tasks.forEach((t,i) => {
  const gap = i && tasks[i-1].group.scope !== t.group.scope
  const tick = add(byId('ruler'),'i','', t.status+(gap?' gap':''))
  tick.title = t.id+' '+t.title
})
add(byId('summary'),'strong',completed+' / '+tasks.length+' iş tamamlandı')
add(byId('summary'),'span',verified+' / '+criteria.length+' başarı ölçütü doğrulandı')
for(const [key, label] of Object.entries(labels)){
  const count = tasks.filter(t => t.status === key).length
  if (count) filter.add(new Option(label+' ('+count+')',key))
}
function branch(parent, group, key, style) {
  const b = button(parent,group.title,key,style)
  const [n,total] = group.count.split('/')
  add(b,'small',(n===total?'✓  ':'')+group.count,n===total?'complete':'')
}
for(const s of byScope) {
  const section = add(tree,'section')
  branch(section,s,s.key,'scope')
  for (const g of groups.filter(g => g.scope === s.key)) branch(add(section,'div'),g,g.id)
}
function refs(parent, ids, note) {
  const links = add(parent,'div','','refs')
  if (note) add(links,'span',note)
  for(const id of ids){
    const t=find(id)
    const b=button(links,(t.status==='done'?'✓ ':'')+id,id,t.status)
    b.title = id+' · '+t.title
    b.setAttribute('aria-label',b.title)
  }
  return links
}
function task(t) {
  const article=add(panel,'article')
  const head=add(article,'div','','status')
  add(head,'span',t.id+' · '+t.group.title)
  add(head,'span',symbol[t.status]+' '+labels[t.status],'mark '+t.status)
  add(add(article,'h3'),'a',t.title).href='#'+t.id
  add(article,'p',t.check)
  if (t.input) add(article,'p',t.input,'hint')
  if (t.needs?.length) refs(article,t.needs,'Ön koşullar')
  if (t.files?.length) {
    const files=add(article,'div','','refs')
    for (const file of t.files){
      const a=add(files,'a',file.split('/').at(-1))
      a.href='../'+file
      a.title=file
      a.target='_blank'
      a.rel='noopener'
    }
  }
}
function heading(title,count) {
  const h=add(panel,'div','','heading')
  add(h,'h2',title)
  add(h,'span',count)
}
function overview() {
  const t=find(queue[0])
  if(t){
    const section=add(panel,'section','','next-work')
    add(section,'span',t.id+' · '+(t.status==='active'?'Devam eden iş':'Sıradaki iş'),'status')
    add(section,'h3',t.title)
    add(section,'p',t.check)
    const links=refs(section,queue.slice(0,1),'')
    button(links,'Uygulanabilir işler','available')
  }
  for(const id of roadmap.decisions){
    const item=find(id)
    const section=add(panel,'section','','next-work decision')
    add(section,'span',id+' · '+labels.decision,'status')
    add(section,'h3',item.title)
    add(section,'p',item.check)
    const links=refs(section,[id],'')
    const doc=add(links,'a','Teknik değerlendirmeyi aç')
    doc.href='../'+item.files[0]
    const next=tasks.filter(t=>t.status==='waiting' && t.needs?.includes(item.id))
    for(const follow of next) button(links,'Sonra · '+follow.id+' '+follow.title,follow.id,'waiting')
  }
  for (const state of ['blocked','deferred']){
    const blocked=tasks.filter(t=>t.status===state)
    if(blocked.length){
      const section=add(panel,'section','','next-work '+state)
      add(section,'span',state==='deferred'?'Sonraya bırakılan doğrulamalar':'Devam etmek için gerekenler','status')
      for(const item of blocked){
        const follow=tasks.filter(t=>t.status==='waiting' && t.needs?.includes(item.id))
        const row=add(section,'div','','refs')
        button(row,item.id+' · '+item.title,item.id,state)
        for(const next of follow){
          add(row,'span','→')
          button(row,next.id+' · '+next.title,next.id,'waiting')
        }
        if(item.input)add(section,'p',item.input,'required-input')
      }
    }
  }
  heading('Başarı ölçütleri', verified+' / '+criteria.length+' doğrulandı')
  for(const goal of criteria) {
    const article=add(panel,'article')
    const h=add(article,'div','','status')
    const ok=goal.result==='Doğrulandı'
    add(h,'span',(ok?'✓ ':'')+goal.result,'mark '+(ok?'done':'waiting'))
    add(article,'h3',goal.title)
    add(article,'p',goal.note)
    refs(article,goal.needs)
  }
}
function render(id) {
  const one=find(id)
  const group=groups.find(g=>g.id===id)
  const scope=byScope.find(s=>s.key===id)
  const query=lower(search.value.trim())
  const searching=!!(query||filter.value)
  const [page, params] = id.split('?')
  const unreal = ['sample','sample30','epic'].includes(page)
  const report = !searching && (unreal || ['evidence','pilot'].includes(id))
  byId('evidence-panel').hidden = !report
  document.querySelector('.tools').hidden = report
  document.querySelector('.workspace').hidden = report
  for (const a of byId('views').children) {
    const view = report && unreal ? 'sample' : report || id==='v2' ? id : 'home'
    if (a.hash === '#'+view) a.setAttribute('aria-current','page')
    else a.removeAttribute('aria-current')
  }
  if (report && ['sample','epic'].includes(page)) return showUnreal(byId('evidence-panel'),page,new URLSearchParams(params))
  if (report) return showEvidence(page, byId('evidence-panel'))
  const selected=searching?'':one?.group.id || id
  for(const b of document.querySelectorAll('#tree button, #home, #all')){
    b.setAttribute('aria-pressed',String((b.dataset.target || b.id)===selected))
  }
  panel.replaceChildren()
  if(!searching && one){
    task(one)
    button(panel,one.group.title,one.group.id)
      .setAttribute('aria-label','Gruba dön · '+one.group.title)
    return
  }
  if(!searching && !scope && !group && !['all','available'].includes(id)) return overview()
  const list = searching ? tasks.filter(t => matches(t,filter.value) &&
    lower([t.id,t.title,t.check,t.input,t.group.title,...(t.files||[])].join(' ')).includes(query)) :
      id==='available'?queue.map(find):tasks.filter(t=>id==='all'||t.group===group||t.group.scope===id)
  heading(searching?'Arama sonuçları':group?.title || scope?.title ||
    (id==='available'?'Uygulanabilir işler':'Tüm işler'),list.length+' iş')
  if (list.some(t=>t.status==='proposal')) add(panel,'p','Önerilerin kapsamı ve tekniği ilgili aşamada birlikte kararlaştırılacak.','hint')
  if (!list.length) {
    add(panel,'p','Eşleşme bulunamadı. Arama sözcüğünü veya durum filtresini değiştir.','hint')
    button(panel,'Filtreleri temizle','all')
  }
  list.forEach(task)
}
function openBranch(){
  const id = location.hash.slice(1) || 'home'
  search.value=history.state?.q || ''
  filter.value=history.state?.filter || ''
  byId('branches').open=!narrow.matches
  render(id)
  const top = byId('views')
  if (id.startsWith('sample') || id.startsWith('epic') || scrollY > top.offsetTop || top.getBoundingClientRect().top > innerHeight * 0.85)
    top.scrollIntoView({block:'start'})
}
function searchAll(){
  history.replaceState({q:search.value, filter:filter.value},'')
  if(narrow.matches) byId('branches').open=false
  render(location.hash.slice(1)||'home')
}
byId('home').dataset.target='home'
byId('all').dataset.target='all'
document.addEventListener('click',e=>{
  const tab=e.target.closest('#views a, .ue-tabs a, .ue-return')
  if (tab && !e.ctrlKey && !e.metaKey && !e.shiftKey && !e.altKey) {
    e.preventDefault()
    history.pushState(null,'',tab.hash)
    openBranch()
    return
  }
  const b=e.target.closest('button[data-target]')
  if(!b) return
  const hash='#'+b.dataset.target
  if (location.hash!==hash) history.pushState(null,'',hash)
  else history.replaceState(null,'')
  openBranch()
})
search.oninput=filter.onchange=searchAll
window.onhashchange=openBranch
narrow.onchange=()=>{byId('branches').open=!narrow.matches}
openBranch()
byId('handoff').onclick=()=>{
  byId('prompt').value=roadmap.prompt
  byId('feedback').textContent=''
  byId('dialog').showModal()
}
byId('copy').onclick=async()=>{
  try {
    await navigator.clipboard.writeText(roadmap.prompt)
    byId('feedback').textContent='Metin kopyalandı.'
  } catch {
    byId('prompt').focus()
    byId('prompt').select()
    byId('feedback').textContent='Metin seçildi. ⌘C veya Ctrl+C ile kopyala.'
  }
}
