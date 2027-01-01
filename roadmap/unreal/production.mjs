const epic = slug => 'https://dev.epicgames.com/documentation/unreal-engine/' + slug
const doc = slug => epic(slug + '-in-unreal-engine')
const api = 'ts/engine.ts'
const editor = 'roadmap/UI.md'
const host = 'src/lib.rs'
const run = 'output/live/README.md'
const h11 = 'output/reflection-cost/README.md'
const h12b = 'output/reflection-contribution/README.md'
const project = 'scripts/package-macos.mjs'
const projects = 'output/project-center/README.md'
const preview = 'output/preview-3/update/README.md'
const player = 'src/script.rs'
const render = 'src/renderer.rs'
const plan = 'roadmap/V2.md'
const bundle = 'scripts/bundle.mjs'
const pipeline = 'src/pipeline.rs'
const commands = 'package.json'
const gauntlet = doc('gauntlet-automation-framework-overview')
const web = epic('packaging-your-project-for-webassembly')
const insight = doc('unreal-insights')

export default [
  {
    id:'BP', title:'Oyun mantığı · Blueprint ve kod',
    source:doc('overview-of-blueprints-visual-scripting'),
    lesson:'Native Kod paneli TypeScript dil servisi ve rust-analyzer ile çalışır. Oyunlar aynı sahne ve çiziciyi kullanır. Blueprint benzeri bir araç planlanmıyor. Adım adım hata ayıklama açık.',
    rows:[
      ['01','Motoru derlemeden temel bir sahne yaz','var','Yerel Kod panelinde proje dosyaları açık. TS sıcak yenilenir. Rust değişikliğinde oyun yeniden derlenir. Güvenilen projede tamamlama ve tanıma gitme var.','output/workbench/README.md'],
      ['02','Zıplamayı yalnız zemindeyken tetikle','var','Giriş örneğinde yükseklik koşulu havada yinelenen tıklamayı reddediyor.','game/input.ts'],
      ['03','Aynı davranışı parametreli bir şablondan üret','kismi','TS işlevleri yeniden kullanılabilir. Editörden ayarlanabilen örnek ve kalıtım sözleşmesi yok.','ts/entry.ts'],
      ['04','Kod yazmadan olay ve koşul düğümlerini bağla','eksik','Panelde olay grafiği kurup çalıştırma yok.',editor],
      ['05','Çalışan nesnenin alanlarını türleriyle keşfet','kismi','TS tipleri ve Rust’ta son tamamlanmış kareyi okuyan World sorguları var. Canlı alan ve yöntem şeması sunulmuyor.','src/game.rs',doc('reflection-system')],
      ['06','Oyun mantığını kesme noktasında durdur ve değişkeni izle','eksik','Yerel betik çalıştırıcısında ortak adımlama arayüzü yok.',player,doc('blueprint-debugging-example')],
    ],
  },
  {
    id:'MOD', title:'Projeler, modüller ve eklentiler',
    source:doc('plugins'),
    lesson:'J06-A native proje merkezinde J01-B araçlarını kullanır. TS ve Rust kendi girişlerinden aynı şemayla çalışır. Motor sürümleri arasında taşıma ve eklenti uyumu açık.',
    rows:[
      ['01','Motor dosyasına dokunmadan ikinci oyun oluştur','var','Native merkezden oluşturulan TS ve Rust oyunları bağımsız açıldı, düzenlendi ve iki hedefe paketlendi. Motor örneklerinin kodu salt okunur.','output/workbench/README.md',epic('unreal-engine-directory-structure')],
      ['02','Editörü oyuncu paketinin dışında tut','var','3.1 güncellemesi 191 proje dosyasını korudu. Beş Mac ve beş WebGPU oyuncusunun dosya ve lisansları denetlendi. Editör ve MCP araçları oyuncuların dışında.',preview,epic('unreal-engine-modules')],
      ['03','Derleme sırasında oyun modüllerinin bağımlılıklarını ayır','var','Kehribar kendi Cargo.toml ve Cargo.lock dosyalarını kullanıyor. WASM bağımlılıkları ve macOS test araçları ayrı tanımlı.','games/amber/Cargo.toml',epic('unreal-engine-modules')],
      ['04','Bileşeni eklentiyle ekle ve sürüm uyumunu denetle','eksik','Oyun için sürümlü eklenti tanımı ve açılışta uyum denetimi yok.',api],
      ['05','Bir oyun özelliğini yükle, etkinleştir ve kaldır','eksik','Sahne değiştirme bağımlılıklarıyla yüklenebilen bir oyun özelliği sunmuyor.','src/scene.rs',epic('API/Plugins/GameFeatures/UGameFeaturesSubsystem')],
      ['06','Dış araçla native editöre komut ekle','eksik','Editörün dışarı açılan komut veya panel kayıt API’si yok.',editor],
    ],
  },
  {
    id:'LIVE', title:'Sıcak yenileme · Live Coding',
    source:epic('using-live-coding-to-recompile-unreal-engine-applications-at-runtime'),
    lesson:'Sıcak yenileme ve durum aktarımı TypeScript oyununa ait. Rust oyunu yeniden derlenip başlatılır. Her iki yolda da eski nesne kimliklerinin yeni oturuma taşınmadığını denetle.',
    rows:[
      ['01','Kaydettiğinde değişen oyun kodunu yeniden hazırla','var','Geliştirme sırasında oyun paketi izleniyor.',bundle],
      ['02','Çalışan oyunun kullanıcı durumunu yenilemede taşı','var','Açıkça saklanan JSON alanları taşınır. Genel bellek görüntüsü alınmıyor.',api],
      ['03','Bozuk yeni betikte son çalışan oyunu koru','var','Mac’te yeni komutlar doğrulanmadan eski bağlam değişmiyor.',player],
      ['04','Başarılı yenilemede eski seçimi yeni nesneye uygulama','var','Otomobil örneğinde eski isabetin düşürülmesi test ediliyor.',player],
      ['05','Çalışırken yerel motor fonksiyonunu değiştir','eksik','J05-B bağımsız Rust oyun kodunu da motordaki değişiklikler gibi yeniden derlemeyi gerektiriyor.','roadmap/RUST-GAME.md'],
      ['06','Değişen durum şemasını eski projeye güvenli taşı','eksik','Luma için ek test. Eski veriyi taşı, uyuşmazlıkta son sağlam duruma dön.',api,doc('versioning-of-assets-and-packages')],
    ],
  },
  {
    id:'RDG', title:'Çizim geçişleri · Render Dependency Graph',
    source:doc('render-dependency-graph'),
    lesson:'Geçiş bağımlılıklarını bilmek kullanılmayan işi eleme ve geçici belleği paylaşma olanağı verir. Önce mevcut sırada gereksiz işi ölçelim.',
    rows:[
      ['01','Bir çizim yolunu iki GPU arka ucunda çalıştır','var','Ortak wgpu hattı Metal ve WebGPU’da eşlenmiş karelerle sınandı.','output/platform/index.html',epic('graphics-programming-overview-for-unreal-engine')],
      ['02','Kullanılmayan geçişi o karede atla','kismi','Bazı geçişler koşullu. Tüketiciden otomatik geriye izleme yok.',render],
      ['03','Kaynak okuma ve yazma sırasından çizim planı üret','eksik','Geçiş sırası motor kodunda açıkça belirleniyor.',render],
      ['04','Ömrü çakışmayan geçici çizim hedeflerini aynı belleğe yerleştir','belirsiz','Sürücüden bağımsız gerçek tepe bellek ve kaynak ömrü ölçümü yok.',render],
      ['05','Hesap ile çizimin paralel yürüdüğünü doğrula','belirsiz','GPU süre aralıklarının örtüşmesi tek başına paralellik kanıtı sağlamıyor.',h11],
      ['06','Geçiş bazında GPU zamanlarını kaydet','var','Desteklenen bağdaştırıcıda zaman sorguları ayrı turda çalışıyor.','src/profile.rs'],
      ['07','Geçişlerin bağımlılıklarını yakalanan karede gez','eksik','Profilde süreler var. Kaynak bağlantılarını gösteren grafik yok.','output/gpu-profile.html'],
    ],
  },
  {
    id:'TRACE', title:'Kare, bellek ve takılmalar · Unreal Insights',
    source:insight,
    lesson:'Bir zaman penceresi bekleme içerebilir. Oyun adımı, gönderim ve gerçek sunum kayıtlarını ilişkilendirip ölçülemeyen aralıkları saklayalım.',
    rows:[
      ['01','Canlı oyunda kare süresi dağılımını kaydet','var','H15 gerçek editör sunumlarını, düzenleme, stüdyo ve sürüş evrelerini ve 75 saniyelik uzun turu ayrı inceler. Beklemede tutulan görüntü FPS sayılmaz.','output/handling/README.md'],
      ['02','Isınma ve ilk görünür kareyi ayır','var','Açılış ve ölçüm aralıkları ayrı kaydedildi.',run],
      ['03','Anlık CPU ve GPU maliyetini çalışan oyunda göster','kismi','Panel ve profil dosyaları var. Tam zaman çizelgesi ayrı inceleniyor.','output/editor.md',doc('stat-commands')],
      ['04','Bir takılmayı sunumdan oyun adımına geri izle','kismi','H16 Metal’de giriş örneği, gövde pozu, yüzey beklemesi, GPU komutları ve ekrandaki kareyi bağlar. Chrome’da aynı eşleme ve uzun duraksamaların giderildiğine ilişkin kanıt eksik.','output/handling/h16/README.md'],
      ['05','İş parçacıklarında bekleme nedenini ve çağrı zincirini izle','eksik','Ölçüm noktaları belirli oyun ve çizim adımlarıyla sınırlı.','src/live.rs',doc('timing-insights')],
      ['06','Büyüyen belleği ayıran koda kadar izle','kismi','Q03-B her yüklenen modelin geometri ve doku baytlarını ayrı bildiriyor. Süreç belleği, ayırma çağrısı, kaynak ömrü ve sürücünün tepe tüketimi birlikte izlenmiyor.','output/models/results.json',doc('memory-insights')],
      ['07','Bölge yüklemesini karedeki beklemeyle ilişkilendir','kismi','GI geçiş kaydı ve vadi dosya deneyi ayrı tutuluyor. Birleşik iz eksik.','output/regions/README.md'],
      ['08','Kayıttaki ölçüm eksiklerini gerçek sıfırdan ayır','var','Eksik GPU örnekleri ve Metal sunum zamanı ayrı ele alınıyor.',h11],
    ],
  },
  {
    id:'PSO', title:'İlk kullanım · PSO ve derleme',
    source:epic('pso-precaching-for-unreal-engine'),
    lesson:'Geç hazır olan bir çizim hattı takılma yaratabilir. Hazır olana dek nesneyi gizlemek kalite riski taşır. Önce soğuk açılışta nedenini ayıralım.',
    rows:[
      ['01','Çizim hattını sahne kullanmadan önce hazırla','kismi','WGSL düzenleri kodda belirleniyor. Her varyantın ilk çizim öncesi hazır olduğu ölçülmedi.',pipeline],
      ['02','İlk kullanımda atlanan veya geç kalan varyantları say','eksik','Hazırlık ve ilk kullanım işaretleri aynı anahtarla izlenmiyor.','src/profile.rs'],
      ['03','Oturumlar arasında derlenmiş hattı yeniden kullan','belirsiz','Sürücü önbelleğinin etkisini ayıran soğuk ve sıcak deney yok.',pipeline],
      ['04','Ön ısıtma işini kare bütçesine ve belleğe göre sırala','eksik','Oyun için önceliklendirme ve sınır deneyi yok.',render],
      ['05','Gezilen varyantları hedef grafik API’sine özel önbellekte paketle','eksik','Hedefe göre kayıt, birleştirme ve sürüm yönetimi yok.',project,epic('manually-creating-bundled-pso-caches-in-unreal-engine')],
    ],
  },
  {
    id:'COOK', title:'Varlık hazırlama, önbellek ve dağıtım',
    source:doc('build-operations-cooking-packaging-deploying-and-running-projects'),
    lesson:'İki dilin paketleyicisi açık varlık listesi, glTF yan dosyaları ve lisans bildirimlerini birleştirir. Tüm oyun durumlarının kullandığı ana varlıkları otomatik bulma ve temiz cihaz deneyi açık.',
    rows:[
      ['01','Oyun ve varlıklarını yerel Mac uygulamasına paketle','var','Önizleme 3.1 arşivindeki beş oyun yerel imzayla açıldı. MetalFX kapalı ve açık 24 gerçek kare denendi. Önceki J01 deneyi iki uygulamayı proje klasörleri silindikten sonra da açtı.',preview],
      ['02','Seçilen sahnelerin bağımlılığındaki varlıkları paketle','kismi','J01-B Game.json listesinden kullanılan glTF tamponlarını ve dokuları buluyor. TS tanısı gözlenen eksik seçimi bildirir. Oyun dalları için ana varlıklar elle seçilir.','scripts/projects/resources.mjs',epic('packaging-your-project')],
      ['03','Hedefe göre içerik dönüştür ve tekrar üret','kismi','Vadi gibi örneklerin özel üreticileri var. Q03-B özgün model ve yan dosyaları özetleriyle denetliyor. Q07’deki genel dönüştürme yolu henüz öneri.','output/models/sources.md'],
      ['04','Türetilmiş içeriği değişiklik anahtarıyla ekipçe paylaş','eksik','Sürüm ve girdilerle yönetilen ortak içerik önbelleği yok.',bundle,doc('using-derived-data-cache')],
      ['05','İlk kurulum ile sonradan gelecek içerikleri böl','kismi','Vadide ayrı bölge dosyaları var. Genel kurulum paketi bağımlılıkları eksik.','output/streaming/README.md',epic('preparing-assets-for-chunking-in-unreal-engine')],
      ['06','Yalnız değişen parçalarla güncelleme yayımla','eksik','Taban sürümden fark paketi ve geri dönüş sınanmadı.',project,doc('how-to-create-a-patch')],
      ['07','Derlemeyi komutla tekrarla ve hedeflere ayır','var','J07 tek Git kaydından editörü ve beş oyunu oluşturuyor. J01’in Metal ve WebGPU hedef seçimi korunur. Sürüm, imza ve dosya özetleri doğrulanır. Aynı baytların tekrar üretilmesi ölçülmedi.','scripts/preview/build.mjs',epic('unreal-automation-tool-overview-for-unreal-engine')],
      ['08','İşleri bağımlılıklarına göre dağıtılmış derleme makinelerine gönder','eksik','Yeniden başlatılabilir uzak iş grafiği yok.',commands,epic('buildgraph-for-unreal-engine')],
      ['09','Hazırlanan paketi temiz cihazda yayın koşullarıyla doğrula','belirsiz','Üç önizlemeyi ve 3.1 güncellemesini aynı M3 Pro’da ayrı dizinlere açtık. Temiz ikinci Mac, Developer ID, noter onayı ve dış dağıtım doğrulanmadı.',preview],
    ],
  },
  {
    id:'QA', title:'Otomatik doğrulama ve hata raporu',
    source:doc('automation-test-framework'),
    lesson:'Tekil testlerle paketlenmiş oyunun gerçekten başlamasını ayrı ölçelim. Eşleşen ekran görüntüsünde bile hareket ve ses için ek kayıt gerekir.',
    rows:[
      ['01','Oyun sözleşmesini görüntü açmadan sına','var','TS paketleri ile tipli Rust komutlarının sonuçları başlangıçta ve 100 km’de karşılaştırılıyor. Geçersiz komutların durumu bozmaması da sınanıyor.','src/game/tests.rs'],
      ['02','Aynı girdiyi iki hedefte tekrar oynat','var','Belirlenmiş hareket örnekleri iki hedefte karşılaştırıldı.','output/input/README.md'],
      ['03','Ekran görüntüsü farkını toleransla denetle','var','Sabit ve hareketli kareler için piksel farkları raporlanıyor.','scripts/check-platform.mjs',doc('screenshot-comparison-tool')],
      ['04','Paketlenmiş uygulamayı açıp otomatik sonuç al','kismi','J07 aynı arşivin Mac uygulamalarını, WebGPU girişlerini ve tanı sonuçlarını denetliyor. İkinci Mac kabulü ertelendi.','scripts/preview/accept.mjs',gauntlet],
      ['05','Birden fazla oyuncu ve sunucu sürecini tek testte çalıştır','eksik','Çok süreçli oyun oturumu kurulmuyor.',commands,gauntlet],
      ['06','Çökme kaydını doğru sürüm ve simgelerle çöz','eksik','Oyun sürümü, simge deposu ve çökme raporu iş akışı yok.',project,doc('crash-reporting')],
      ['07','GPU kaybında son geçerli çizim adımını kurtar','belirsiz','Canlı GPU profili kayıp cihazdan sonra okunabilirliği kanıtlamıyor.','src/profile.rs',epic('dealing-with-a-gpu-crash-when-using-unreal-engine')],
    ],
  },
  {
    id:'PORT', title:'Mac, web ve diğer platformlar',
    source:epic('macos-development-requirements-for-unreal-engine'),
    lesson:'Epic’in Mac özellik tablosu cihaz ve olgunluğa göre değişir. 5.9 web hedefi deneyseldir. Luma’nın her iddiasında cihaz, yol ve kalite ayarını belirtelim.',
    rows:[
      ['01','Apple Silicon üzerinde yerel uygulamayı Metal ile çalıştır','var','M3 Pro’da Çam Geçidi, 1080p Quality. H12-B ile Metal 51,01 → 52,52 FPS. İki çift tur J05 öncesinde kaydedildi.',h12b],
      ['02','M1’de açılış ve tam kalite kare bütçesini doğrula','belirsiz','D06 için gerçek M1 MacBook kaydı ertelendi.','ROADMAP.md'],
      ['03','Tarayıcıda yerel olarak WebAssembly ve WebGPU ile çalıştır','var','Chrome’da Çam Geçidi, 1080p Quality. H12-B deneyi 51,86 → 51,24 FPS verdi. WebGPU’da H11 korundu. Ölçüm J05 öncesine ait.',h12b,web],
      ['04','Aynı içeriğin iki platformdaki görüntüsünü karşılaştır','var','İki hedefteki altı sahne için örnekler ve sapmalar yayımlandı.','output/capabilities/README.md',web],
      ['05','Desteklenmeyen GPU özelliğinde davranışı açıkça seç','kismi','Zaman sorgusu yoksa onsuz başlatılır. WebGPU API’si yoksa J07 beş oyun bağlantısını kapatıp nedenini açıklar. Ayrıntılı adaptör ve özellik tablosu eksik.',preview,doc('setting-up-device-profiles')],
      ['06','Donanım sınıfına özgü kalite profili tanımla','eksik','Projeye özgü genel profil ve geçiş doğrulaması yok. Quality korunmalı.',api,epic('scalability-reference-for-unreal-engine')],
      ['07','Mobilde maliyeti özellik bazında denetle','eksik','Telefon donanımı için ayrı çizim ve dağıtım profili yok.',host,doc('mobile-feature-levels-and-rendering-modes')],
      ['08','Başlıkta iki gözlü etkileşimli oturum aç','eksik','OpenXR oturumu ve takip girdisi yok.','Cargo.toml',doc('openxr-prerequisites')],
      ['09','Uzak makinede çizip tarayıcıdan kontrol et','eksik','Pixel Streaming benzeri video ve uzak girdi oturumu yok.','web/app.js',doc('overview-of-pixel-streaming')],
    ],
  },
  {
    id:'MCP', title:'Ajanlar ve editör otomasyonu · Unreal MCP',
    source:epic('unreal-mcp-in-unreal-editor'),
    lesson:'Epic 5.9 deneysel MCP araçları sunuyor. Luma’da aynı kareyi salt okunur inceleme çalışıyor. Geri alınabilen değişiklik AI04 kararı gerektiriyor.',
    rows:[
      ['01','Desteklenen oyun tarifini kodla üret ve doğrula','kismi','Üç ajan beşer örnekte beklenen paketi üretti. Serbest görev ve ilk görüntüye kadar süre açık.','output/v2/README.md',doc('run-external-ai-agents-in-the-unreal-assistant-panel')],
      ['02','Editörde dış ajanla çalışma oturumu aç','eksik','Panelde istemci veya konuşma oturumu yok.',editor,doc('run-external-ai-agents-in-the-unreal-assistant-panel')],
      ['03','Yerel MCP istemcisinden sunulan araçları keşfet','var','Resmî stdio istemcisi dört salt okunur araç ve oturum kaynağı buldu. Eski initialize bağlantısı da sınandı.','scripts/mcp/scope.test.mjs'],
      ['04','Canlı sahnenin nesnelerini ajanla sorgula','var','AI03 tek paylaşımda küpten küreye değişen seçimi, nesne kimliklerini, model girdilerini ve hataları okudu. Önceki kare ve oturum ayrıldı.','output/mcp/README.md'],
      ['05','Ajanla görüntü ve kare süresi iste','var','İsteğe bağlı Metal görünümü ile aynı karenin CPU gönderim süresi ve gerçek güncelleme aralığı okundu. İki hedefin AI02 kayıtlarında son çizim ve istek ayrı ölçüldü.','output/mcp/review.json'],
      ['06','Oyun girdisini ajan aracından gönderip sonucu izle','kismi','Önceden belirlenmiş test tekrarları var. Etkileşimli ajan aracı eksik.','scripts/replay-picking.mjs'],
      ['07','Özel bir araç grubunu editöre kaydet','eksik','Yerel araca tür, yetki ve sonuç tanımı verme yolu yok.',editor],
      ['08','Editörden bir varlık grubunu betikle değiştir','eksik','Dışarıdan editör oturumuna bağlanan toplu düzenleme aracı yok.',editor,epic('scripting-the-unreal-editor-using-python')],
      ['09','Bir düzenlemeyi işlem olarak uygula ve geri al','eksik','AI04 için eski revizyonu reddetme ve kullanıcı düzenini koruma testleri de gerekli.',plan,epic('scripting-the-unreal-editor-using-python')],
    ],
  },
  {
    id:'LOC', title:'Çeviri üretimi ve teslimi',
    source:doc('localization-tools'),
    lesson:'Metnin oyunda dil değiştirmesi ile çeviri ekibinin yeni içeriği güvenle güncellemesi farklı sorunlar.',
    rows:[
      ['01','Projeden çevrilecek metinleri anahtarlarıyla topla','eksik','Oyun metni ve kararlı anahtar tanımlama yolu yok.',api],
      ['02','Çevirileri dışa aktar ve geri al','eksik','Dosya değişimini yöneten derleme adımı yok.',commands],
      ['03','Eksik çevirileri dil başına raporla','eksik','Kaynak ve hedef kapsamını denetleyen komut yok.',commands],
      ['04','Dile özgü ses ve görselleri paketle','eksik','Paketleyici kültüre göre varlık seçmiyor.',project,doc('localizing-content')],
    ],
  },
]
