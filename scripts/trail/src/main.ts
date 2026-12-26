import type { Scene, UiNode } from 'luma'
import { shore, starts, stations } from './shore'

type Mode = 'title' | 'walk' | 'pause' | 'salute' | 'finish' | 'confirm'

export default function start(scene: Scene) {
  const {ui, save, state} = scene
  const disk = save.read()
  const valid = disk?.version === 1 && typeof disk.stop === 'number' &&
    Number.isInteger(disk.stop) && disk.stop >= 1 && disk.stop <= stations.length
  let protectedRecord = save.status === 'invalid' || (!!disk && !valid)
  const restored = valid ? Number(disk.stop) : 0
  const hot = state.began === true && Number.isInteger(state.stop)
  let stop = hot ? Math.min(3, Math.max(0, Number(state.stop))) : restored
  let english = state.english === undefined ? disk?.english === true : state.english === true
  let mode: Mode = !hot ? 'title' : stop === 3 ? 'finish' : state.paused ? 'pause' : 'walk'
  let beforeConfirm: Mode = 'title'
  let elapsed = 0, stride = 0, ignorePose = false, notice = '', remaining = 0
  const hero = scene.character({position:starts[stop]})
  const { marks, greeting } = shore(scene)

  const t = (tr: string, en: string) => english ? en : tr
  const names = () => [t('Çam','Pine'),t('Dalga','Wave'),t('Güneş','Sun')]
  const target = () => names()[stop]!
  function metres() {
    const mark=stations[stop]
    const [x,,z]=ignorePose ? starts[0]! : hero.position
    return mark ? Math.hypot(x-mark[0],z-mark[1]) : 0
  }
  function hint() {
    const [x,,z]=ignorePose ? starts[0]! : hero.position
    if (stop===0 && (x < -1.8 || z<14)) return t('İlk köşeye dön','Return to the first corner')
    if (stop===1 && z<=6 && x>-6) return t('Dalga sol köşede','Wave is at the left corner')
    if (stop>=1 && x>-6 && z>=14 && z<=17.5) return t('Sol iskeleye geç','Take the left walkway')
    if (stop===2 && z<6 && x<.4) return t('Sağ iskeleye geç','Take the right walkway')
    return t('İskele boyunca ilerle','Follow the walkway')
  }
  function saveHint() {
    if (save.status === 'unavailable') return t('Bu oturumda kayıt kapalı.','Saving is unavailable this session.')
    if (protectedRecord) return t('Kayıt okunamadı. Dosyan korundu.','Unreadable save. Your file is intact.')
    if (save.status === 'error') return t('Kaydedilemedi. Önceki kayıt korundu.','Save failed. Previous save kept.')
    if (save.status === 'pending') return t('Kaydediliyor…','Saving…')
    return ''
  }
  const button = (id: string): UiNode => ({id,kind:'button'})
  ui.mount({id:'menu',kind:'panel',anchor:'bottomLeft',width:310,modal:true,gap:10,padding:18,children:[
    {id:'eyebrow',kind:'text'}, {id:'title',kind:'heading'},
    {id:'goal',kind:'text'}, {id:'notes',kind:'text'},
    button('play'), button('restart'), button('language'),
  ]})
  ui.mount({id:'route',kind:'panel',anchor:'topLeft',width:280,padding:14,gap:8,hidden:true,children:[
    {id:'row',kind:'row',gap:6,children:[
      {id:'name',kind:'heading',grow:1}, {...button('pause'),width:78},
    ]},
    {id:'progress',kind:'progress'}, {id:'guide',kind:'text'},
  ]})
  ui.mount({id:'bar',kind:'panel',anchor:'bottom',width:282,padding:10,gap:5,hidden:true,children:[
    {id:'note',kind:'text'}, button('activate'),
  ]})
  ui.mount({id:'greeting',kind:'panel',anchor:'bottom',width:282,modal:true,padding:14,hidden:true,
    children:[{id:'caption',kind:'text'}]})

  function menu() {
    const confirm=mode==='confirm', finish=mode==='finish', pause=mode==='pause'
    const title=confirm ? t('Baştan başla?','Start over?') : finish ? t('Nöbet tamam','Watch complete') :
      pause ? t('Mola','On pause') : t('Kıyı Nöbeti','Shore Watch')
    const story=confirm ? t('İlerleme silinecek.','This will erase your progress.') :
      finish ? t('Üç işareti de buldun. Nöbeti devrettin.','All three signs found. Your watch is over.') :
      stop===3 ? t('Üç işaret de kayıtlı. Son iskeleye dön.','All signs checked. Return to the last pier.') :
      stop>0 ? t('Sıradaki işaret','Next sign')+'  ·  '+target() :
      t('Üç işareti bul ve gölün öteki ucundaki nöbetçiye ulaş.','Find three signs and meet the keeper at the far pier.')
    const keys=t('WASD ile yürü. Bakmak için sürükle.','WASD to walk. Drag to look around.')
    ui.set('eyebrow',{text:t('ORMAN GÖLÜ','PINE LAKE')+'     /     '+stop+'  '+t('işaret','of 3 signs')})
    ui.set('title',{text:title})
    ui.set('goal',{text:story})
    const notes=confirm ? t('Esc ile vazgeçebilirsin.','Press Esc to cancel.') :
      finish ? t('Çam   /   Dalga   /   Güneş','Pine   /   Wave   /   Sun') : keys
    ui.set('notes',{text:saveHint() || notes})
    ui.set('play',{text:confirm ? t('Vazgeç','Cancel') : finish ? t('Tekrar oyna','Play again') :
      pause || stop>0 ? t('Devam et','Continue') : t('Yola çık','Start walk')})
    ui.set('restart',{text:confirm ? t('Sil ve başla','Erase and start') : t('Baştan başla','Start over'),
      hidden:!confirm && (finish || (!pause && !stop && !protectedRecord))})
    ui.set('language',{text:english ? 'Türkçe' : 'English',hidden:confirm})
    ui.set('pause',{text:t('Mola','Pause')})
    ui.set('activate',{text:t('İşareti kaydet','Check in')})
  }

  function show(next: Mode) {
    mode=next
    const walk=next==='walk', running=walk || next==='salute'
    state.paused=!running
    ui.pause(!running)
    ui.set('menu',{hidden:running})
    ui.set('route',{hidden:!walk})
    ui.set('greeting',{hidden:next!=='salute'})
    ui.set('bar',{hidden:!walk})
    menu()
  }

  function play(fresh: boolean) {
    if (fresh) {
      stop=state.stop=0
      protectedRecord=false
      save.clear()
      hero.reset(starts[0]!)
      ignorePose=true
      stride=0
      remaining=0
      greeting.set({interacting:false})
    }
    state.stop=stop
    state.began=true
    elapsed=0
    show(stop===3?'salute':'walk')
    if(stop===3) greeting.set({interacting:true})
  }
  function report(message: string) {
    notice=message
    remaining=1.7
  }
  function visit(index: number) {
    if(mode!=='walk' || stop>=3 || ignorePose) return
    if(index!==stop) return report(t('Sıradaki','Next')+'  ·  '+target())
    if(metres()>3.3) return report(t('İşarete yaklaş','Move closer to the sign'))
    state.stop=++stop
    if(!protectedRecord) save.write({version:1,stop,english})
    if(stop===3) {
      elapsed=0
      // Son etkileşimde kamerayı nöbetçiye çevir. Selam sırasında yeni hareket alma.
      hero.reset(starts[3]!)
      stride=0
      greeting.set({interacting:true})
      show('salute')
    } else report(names()[stop-1]+'  ·  '+t('İşaret bulundu','Sign checked'))
  }
  show(mode)
  ui.onAction(({id})=>{
    if (mode==='salute') return
    if(id==='language') {
      state.english=english=!english
      menu()
    } else if (mode==='confirm') {
      if(id==='play' || id==='$escape') show(beforeConfirm)
      else if(id==='restart') play(true)
    } else if (id==='restart' || (id==='play' && mode==='finish')) {
      beforeConfirm=mode
      show('confirm')
    } else if (id==='play') play(false)
    else if (id==='activate') visit(stop)
    else if (id==='pause' || id==='$escape') {
      if(mode==='walk') show('pause')
      else if(mode==='pause') show('walk')
    }
  })
  scene.onUpdate(({dt})=>{
    // Kilitli duvarda ve duraklamada adım sayma. Fizik mesafesi, tuş süresinden bağımsız.
    if (!ignorePose && mode==='walk') {
      const n=Math.floor(hero.distance/.8)
      if(n>stride && hero.grounded) scene.sound(n%2?'right.wav':'left.wav')
      stride=n
    }
    const hit=scene.pick()
    if(hit) {
      const i=marks.indexOf(hit.model)
      if(i>=0) visit(i)
    }
    remaining=Math.max(0,remaining-dt)
    if(mode==='salute') {
      elapsed+=dt
      ui.set('caption',{text:saveHint() || t('Nöbetçi seni selamlıyor.','The keeper waves to you.')})
      if(elapsed>=2.65) show('finish')
      return
    }
    const range=metres(), near=range<=3.3 && !ignorePose
    // İki basamaklı mesafelerde Mola düğmesi satır değiştirmesin.
    ui.set('name',{text:target()})
    ui.set('progress',{text:t('İşaretler','Signs')+'  '+stop+' / 3',value:stop/3})
    const guide=near ? t('Levhaya tıkla','Click the sign') : hint()
    ui.set('guide',{text:Math.ceil(range)+' m  ·  '+guide})
    ui.set('activate',{hidden:!near})
    const line=saveHint() || (remaining>0 ? notice : '')
    ui.set('bar',{hidden:!line && !near})
    ui.set('note',{text:line,hidden:!line})
    ignorePose=false
  })
}
