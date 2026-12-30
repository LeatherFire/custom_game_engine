// Bir satır, aynı sonucu başka tekniklerle de sınayabileceğimiz tek bir kullanıcı işidir.
const epic = slug => 'https://dev.epicgames.com/documentation/unreal-engine/' + slug
const doc = topic => epic(topic + '-in-unreal-engine')
const panel = 'src/editor/panel.rs'
const studio = 'output/studio/README.md'
const editor = 'roadmap/UI.md'
const api = 'ts/engine.ts'
const loader = 'src/mesh.rs'
const stream = 'output/streaming/README.md'
const valley = 'output/valley/README.md'
const water = doc('water-body-actors')
const waves = doc('simulating-waves-using-the-water-waves-asset')
const waterMesh = doc('water-meshing-system-and-surface-rendering')
const levels = doc('level-instancing')
const multiUser = epic('multi-user-editing-overview-for-unreal-engine')

export default [
  {
    id: 'WPT', title: 'Dünyayı bölme ve bölge yükleme',
    source: doc('world-partition'),
    lesson: 'World Partition yükleme kaynaklarını hücrelerden ayırır. Birbirine bağlı nesneler birlikte yüklenebilir. Luma’da tek bir kaynağın kaç komşu hücreyi bellekte tuttuğu ölçülmeli.',
    rows: [
      ['01', 'Mevcut bir sahneyi otomatik bölgelere ayırmak', 'kismi', 'Üretici yalnız Dağ Vadisi için taban ve 64 yüzey dosyası çıkarıyor. Başka bir GLB ile tekrarla.', 'scripts/valley-stream.mjs'],
      ['02', 'Kamera yaklaşırken vadi yüzeyinin ayrıntılarını önceden getirmek', 'var', 'Metal ve WebGPU turunda yakın ayrıntılar zamanında hazırdı. Yüksekliklerin tamamı baştan bellekte.', stream],
      ['03', 'Uzaklaşınca vadi yüzeyinin ayrıntılarını bırakmak', 'var', 'Geri dönüş turunda yükleme ve bırakma izlendi. Bitkiler ve taşlar bu yolla boşaltılmıyor.', stream],
      ['04', 'Nesneleri hücreyle birlikte yükleyip boşaltmak', 'eksik', 'Bir köyden ayrılınca evleri serbest bırak, dönünce aynı kapı durumunu geri getir.', 'src/stream.rs'],
      ['05', 'Dünya genelindeki nesneleri bölge yükünden bağımsız tutmak', 'kismi', 'Vadide ortak nesneler kalıyor. Kullanıcı hangi nesnenin kalıcı olacağını seçemiyor.', stream],
      ['06', 'Işınlanmadan önce hedefi ikinci bir kaynaktan hazırlamak', 'eksik', 'Mevcut kamera görünürken hedefi hazırla, hazır sinyali gelince geç. Ani kamera atlamasını tanımak bu işi karşılamıyor.', 'src/stream/policy.rs'],
      ['07', 'Editörde yalnız seçilen harita bölgesini açmak', 'eksik', 'Küçük bir alan seçip komşu köyün varlıklarını yüklemeden düzenle.', panel],
      ['08', 'Bir hacme girince alt seviyeyi yüklemek', 'eksik', 'Bina girişindeki hacimden içeri yürürken iç mekânı yükle, ana dünyayı koru.', 'ts/entry.ts', doc('level-streaming-overview')],
    ],
  },
  {
    id: 'LWC', title: 'Uzak dünya koordinatları',
    source: epic('large-world-coordinates-in-unreal-engine-5'),
    lesson: 'Epic, çift hassasiyetli bir değerin dar bir parametreye aktarıldığında hassasiyet kaybedebileceğini belirtiyor. Her yeni TS komutu için uzak konumu paket girişinden görüntüye kadar sınamak gerekir.',
    rows: [
      ['01', '100 km ötede yarım milimetrelik kamera hareketini korumak', 'var', 'CPU izdüşüm testinde 200 adımın tamamı korundu. Metal ve WebGPU rotalarında sahne de kamerayla taşındı.', 'output/distance/README.md', epic('large-world-coordinates-rendering-in-unreal-engine-5')],
      ['02', 'Uzakta bırakılan bir nesneye tekrar tekrar dönmek', 'var', 'CPU testinde dört gidiş dönüşten sonra 0,5 mm hareket korundu. Yolun tamamı çizilmedi.', 'src/scene.rs'],
      ['03', 'Çizim merkezi kayarken uzaktaki fizik hareketini korumak', 'var', '100 km’de 19 gövdeyle yapılan deneyde referans değişince fizik durumları eşleşti.', 'output/physics/workshop/README.md'],
      ['04', 'Uzakta sahne düzenleyip kayıpsız yeniden açmak', 'eksik', 'Editörde 100 km ötede bir nesneyi 1 mm kaydır, kaydet, yeniden açıp mutlak konumu karşılaştır.', panel],
    ],
  },
  {
    id: 'HLOD', title: 'Uzak nesneler ve hücrelerin toplu temsili',
    source: doc('world-partition-hierarchical-level-of-detail'),
    lesson: 'HLOD boşaltılan hücrelerin görünümünü daha ucuz temsillerle korur. Tekil nesne LOD’u bu maliyeti ölçmez. Hem ufuk siluetini hem bellekte kalan kaynakları denetle.',
    rows: [
      ['01', 'Uzak temsile hangi nesnelerin gireceğini belirlemek', 'eksik', 'Köyün uzak görünümüne kule ve evleri kat, küçük avlu eşyalarını dışarıda bırak. Şu anda yalnız tekil modeller sadeleşiyor.', 'output/static-lod/README.md'],
      ['02', 'Kaynak hücre boşalınca koruluğun uzak örneklerini görünür tutmak', 'eksik', 'Tekil ağaçlar gruplanıyor. Hücreden bağımsız uzak temsil üretilmiyor.', 'src/stream.rs'],
      ['03', 'Bir yerleşimin farklı yapılarını tek uzak geometride birleştirmek', 'eksik', 'Özgün hücre boşken evlerin ve kulenin siluetini koruyan birleşik modeli göster.', 'src/stream.rs'],
      ['04', 'Uzak temsil için birden fazla malzemeyi tek dokuya aktarmak', 'eksik', 'Duvardaki boya ve çatı kiremidini aynı atlasla göster, renk kaymasını yakın modelle karşılaştır.', loader],
      ['05', 'Uzak temsilleri katmanlayıp üst seviyeye devretmek', 'eksik', 'Evden mahalleye ve mahalleden kente geçerken iki kez çizilen ya da kaybolan parçaları say.', 'src/stream.rs'],
    ],
  },
  {
    id: 'DLY', title: 'Veri katmanları ve tekrar kullanılabilir seviyeler',
    source: doc('world-partition-data-layers'),
    lesson: 'Epic, editör katmanlarını oyun anındaki katmanlardan ayırır. Birçok katmana dağılan içerik yükleme maliyetini artırabilir. Görünürlüğü ve bellekte olmayı ayrı ölç.',
    rows: [
      ['01', 'Editörde bir nesne grubunu oyunu etkilemeden gizlemek', 'eksik', 'Dekoru saklayarak zemini düzenle, oyuncu paketinde dekor görünür kalsın.', panel],
      ['02', 'Görev sırasında yıkık ve sağlam köy arasında geçmek', 'eksik', 'İkinci katmanı görünmeden yükle, görev tamamlanınca etkinleştir ve ilkini boşalt.', api],
      ['03', 'Üst katman kapalıyken alt katmanların etkinliğini sınırlamak', 'eksik', 'İç mekân etkin kalsa bile ana bina boşaltılınca içeriğin görünmediğini doğrula.', api],
      ['04', 'Bir nesne topluluğunu tekrar kullanılabilir seviyeye dönüştürmek', 'kismi', 'UI16 seçili dalları proje şablonuna kaydeder. Regent LX bariyerleri ikinci sahneye sürüklendi. Ayrı bir seviyenin akışını yönetme kapsam dışı.', 'output/prefabs/README.md', levels],
      ['05', 'Bir evin kaynağını yerinde düzenleyip bütün kopyaları güncellemek', 'kismi', 'UI16 açık sahnedeki bağlı örnekleri tek önizlemede günceller. Yerel çakışma ve yerleşim korunur. Kapalı sahnelere toplu uygulama açık.', 'output/prefabs/README.md', levels],
      ['06', 'Sabit dekor topluluğunu çizim için paketlemek', 'eksik', 'Aynı binayı ayrı nesneler ve paketlenmiş örnek olarak karşılaştır, kaynak sahne düzenlenebilir kalsın.', editor, levels],
    ],
  },
  {
    id: 'LND', title: 'Arazi geometrisi ve düzenleme',
    source: doc('landscape-technical-guide'),
    lesson: 'Epic’in arazi bileşenleri küçüldükçe görünürlük elemesi hassaslaşır ama CPU ve çizim yükü artabilir. Luma’da parça boyutunu kamera, gölge ve yansıma maliyetiyle birlikte seç.',
    rows: [
      ['01', 'Parçalı arazide sınırları boşluksuz birleştirmek', 'var', 'Vadide 256 parçanın ortak köşeleri eşleşti. Yükseklik farkı sıfırdı.', valley],
      ['02', 'Kamera uzaklığına göre arazi geometrisini kademelendirmek', 'eksik', 'Vadide 524.288 üçgenin konumu sabit. Komşu çözünürlükler arasında çatlak ve sıçramayı ölç.', stream],
      ['03', 'Ölçekli yükseklik haritasını içe ve dışa aktarmak', 'eksik', 'Döşenmiş 16 bit bir haritayı aç, geri yaz ve kenarlarla tepe yüksekliğini karşılaştır.', 'scripts/valley-land.mjs', doc('importing-and-exporting-landscape-heightmaps')],
      ['04', 'Araziyi fırçayla yükseltip düzleştirmek', 'eksik', 'İki parça sınırında bir ev temeli açıp düzgün yüzeyi ölç.', panel, doc('landscape-sculpt-mode')],
      ['05', 'Yol ve toprak işlerini ayrı katmanlarda geri alınabilir tutmak', 'eksik', 'Yolu gizlediğinde alttaki özel tepe biçimi eksiksiz geri gelsin.', editor, doc('landscape-edit-layers')],
      ['06', 'Arazi kaplamalarını ağırlıklarla karıştırıp elle boyamak', 'kismi', 'Vadi üreticisi eğim ve yüksekliğe göre kaplama dağıtıyor. Elle ağırlık boyama aracı yok.', 'scripts/valley-land.mjs', doc('landscape-paint-mode')],
      ['07', 'Eğri boyunca yol döşeyip araziyi uydurmak', 'eksik', 'Kontrol noktası taşındığında yol geometrisi, toprak seviyesi ve kenar maskesi birlikte güncellensin.', panel, doc('landscape-splines')],
      ['08', 'Fizik için arazi ayrıntısını bağımsız seçmek', 'eksik', 'TS yükseklik örnekleri dekor yerleşiminde kullanılıyor. İki çarpışma çözünürlüğünde küre yuvarlamayı karşılaştır.', api, doc('landscape-collision-guide')],
    ],
  },
  {
    id: 'PCG', title: 'Kurallarla içerik üretimi',
    source: doc('procedural-content-generation-framework-node-reference'),
    lesson: 'Luma A03 ile elle çizilen yol ve alan üzerinde aday üretir. Düzenleyici normal proje nesneleri kaydeder. Hücrelere göre çalışma zamanı üretimi ve düğüm grafiği açık.',
    rows: [
      ['01', 'Aynı tohumla aynı araziyi yeniden üretmek', 'var', 'Aynı tohumla konum ve normal özetleri eşleşti, farklı tohum ikisini de değiştirdi.', valley],
      ['02', 'Eğim ve yüksekliğe göre bitki türlerini dağıtmak', 'var', 'Vadi betiğinde aday konumları yükseklik ve eğimle süzüyoruz. Kurallar bu sahneye özgü.', 'game/valley.ts'],
      ['03', 'Modellerin tabanını örnekleyerek eğimli zemine oturtmak', 'var', 'Örnek bitki ve kayalarda çok noktalı temas denetimi var. Model değişince taban örneklerini yeniden üretmek gerekiyor.', 'output/contact/README.md'],
      ['04', 'Üretim kurallarını bağlayıp ara sonuçlarını görsel olarak incelemek', 'kismi', 'Alan veya çizgi boyunca tohum, aralık, eğim, ağırlıklı modeller ve engellerle önizleme ve yeniden üretme var. Birden çok kuralın bağlandığı düğüm grafiği yok.', 'output/workbench/README.md', doc('procedural-content-generation-framework')],
      ['05', 'Yaklaştıkça küçük ayrıntıları üretip uzaklaşınca silmek', 'eksik', 'Sabit TS yerleşimi yerine yürüyüş çevresinde çalı üret, geri dönüşte kimlikleri ve sayıları karşılaştır.', 'game/valley.ts', doc('using-pcg-generation-modes')],
      ['06', 'Üretilen nesneleri kaynak katmanlarıyla birlikte yönetmek', 'eksik', 'Kural ve üretilen nesneler aynı D1 grubunda saklanır. Veri katmanı açılıp kapandığında üretim ve uzak temsilleri henüz onu izlemez.', 'output/workbench/README.md', doc('using-pcg-with-world-partition')],
    ],
  },
  {
    id: 'FOL', title: 'Bitki örtüsü, yerleştirme ve uzak görünüm',
    source: doc('foliage-mode'),
    lesson: 'Epic aynı modelin örneklerini toplu çizerken davranışlı aktörler için ek maliyet öngörür. Luma’da dekor ve etkileşimli bitkileri ayırıp çağrı sayısının yanında toplam süreyi de ölç.',
    rows: [
      ['01', 'Aynı ağaç parçalarını daha az çizim çağrısıyla göstermek', 'var', 'Orman ve gölde ana kamera çağrıları azaldı. Genel kare süresinde tutarlı bir hızlanma görülmedi.', 'output/tree-batches.md', doc('instanced-static-mesh-component')],
      ['02', 'Uzaktaki çim ve ağaç gövdesini kademeli sadeleştirmek', 'var', 'Örneklerde gövde ve çim sadeleşiyor. Yaprak kartlarının üçgen sayısı korunuyor.', 'output/lod.txt', doc('static-mesh-automatic-lod-generation')],
      ['03', 'Çok uzak ağaçları görüntü tabanlı temsile geçirmek', 'var', 'Örnek çamların uzak görünümü ve geçişleri ayrı ölçüldü. Her ağaç türünde sınanmadı.', 'output/impostors.txt', doc('impostor-baker-plugin')],
      ['04', 'Bitkileri ve gölgelerini aynı rüzgârla hareket ettirmek', 'var', 'Çim, eğrelti ve çamda ölçüldü. Q03-B’de aynı eğrelti otunun adı değişince rüzgâr ve bitki LOD’u kapandı. Tanı dosya adına bağımlılığı bildiriyor.', 'output/wind-check.txt', doc('world-position-offset-material-functions')],
      ['05', 'Birden çok bitki türünü fırçayla boyayıp silmek', 'eksik', 'Fırça altında seçili bitkileri yoğunluğa göre dağıt ve yalnız seçili türü sil.', panel],
      ['06', 'Mevcut örneklere değişen bitki kurallarını yeniden uygulamak', 'eksik', 'Çalı ölçeğini değiştirip yalnız seçili bölgede güncelle, komşu çamların konumları korunsun.', panel],
      ['07', 'Zemin değişince bağlantısı kopan bitkileri bulmak', 'kismi', 'Çevrimdışı temas denetimi mevcut. Düzenleme sonrası sorunlu örnekleri panelde seçip zemine yeniden bağlama yok.', 'output/contact/README.md'],
    ],
  },
  {
    id: 'WTR', title: 'Göl, nehir, kıyı ve açık deniz',
    source: water,
    lesson: 'Epic su biçimini, araziye etkisini ve çizim ağını ayırır. Luma’da dört su sahnesinin ortak sınavı aynı dünyada akış, yansıma ve yükseklik sürekliliği olmalı.',
    rows: [
      ['01', 'Bir gölün kıyısını arazi kesişimiyle göstermek', 'var', 'GLB içindeki LumaLake düğümü sınırları ve tek su seviyesini belirliyor. Kıyı ve yansımalar iki platformda incelendi.', 'output/lake/README.md'],
      ['02', 'Eğimli nehirde köpüğü sabit kayaların çevresinden taşımak', 'var', 'Akış haritası hazır yatak ve kayalara bağlı. Yerleşim değiştiğinde yeniden üretmek gerekiyor.', 'output/river/README.md'],
      ['03', 'Farklı noktalarda nehrin genişliğini, hızını ve derinliğini düzenlemek', 'kismi', 'Yatak ve akış üretici betiğinde tanımlı. Editörde eğri kontrol noktalarını değiştirerek üretme yok.', 'scripts/river-land.mjs'],
      ['04', 'Su sınırlarını oynatarak araziyi otomatik oymak', 'eksik', 'Göl kenarını taşı, kıyı topografyası güncellensin ve işlem geri alınınca taban geri gelsin.', panel],
      ['05', 'Aynı dünyada nehri göle kesintisiz bağlamak', 'eksik', 'Göl ve nehir ayrı örneklerde. Birleşme yerinde çift yüzey, hız ve renk sıçramasını kontrol et.', 'roadmap/parity/nature.mjs', waterMesh],
      ['06', 'Kıyıya vuran dalganın ıslattığı kumun kurumasını göstermek', 'var', 'Ege Koyu’nda ıslanıp geri çekilen su ve nem azalması GPU verisinde ölçüldü. Taban sabit.', 'output/sea/README.md', doc('water-system')],
      ['07', 'Rüzgâr dindiğinde uzun açık deniz dalgalarını sürdürmek', 'var', 'Luma GPU’da farklı ölçekleri FFT ile birleştiriyor. Epic’in varsayılan Gerstner modeliyle sayısal eşdeğerlik aranmadı.', 'output/ocean/README.md', waves],
      ['08', 'Kamerayla açık denizde ilerlerken ufku doldurmak', 'var', 'Dünya konumuna bağlı dalgalar ve uzak yüzey yaklaşık 1,9 km ötede görüntülendi.', 'output/ocean/README.md', waterMesh],
      ['09', 'Kamera su çizgisini geçince su altı görünümüne geçmek', 'eksik', 'Suya dalıp çıkarken renk, görüş mesafesi ve yüzey yönünü iki taraftan denetle.', 'roadmap/WATER.md'],
      ['10', 'Dalgalar üzerinde bir tekneyi yüzdürmek', 'eksik', 'Yüzerlik için gövdenin farklı noktalarında su seviyesini örnekle, denge ve salınımı ölç.', api, doc('water-buoyancy-component')],
      ['11', 'Oyunda bir konumun su derinliğini ve akışını sorgulamak', 'kismi', 'Nehir ve koyda simülasyon verileri var. TS oyun koduna ortak su sorgusu sunulmuyor.', api, doc('water-debugging-and-scalability-options')],
      ['12', 'Yüzeydeki uzaklık geçişlerini ağ görünümünde incelemek', 'eksik', 'Yakın ve uzak suyun birleşimini editörde tel kafesle izle, dikiş ve gereksiz yoğunluğu bul.', panel, doc('water-debugging-and-scalability-options')],
    ],
  },
  {
    id: 'IMPT', title: 'Model alma, dönüştürme ve yeniden alma',
    source: doc('importing-assets-using-interchange'),
    lesson: 'Interchange, dosyanın okunmasıyla içeriğe uygulanacak kuralları ayırır. Q03-B özgün dosya özetlerini, yan dosyaları ve yükleme tanılarını saklıyor. Q07 önerisinde her dönüşümün hangi kaynaktan üretildiği izlenebilmeli.',
    rows: [
      ['01', 'Yüklenen modeli sonraki karelerde diskten tekrar okumadan kullanmak', 'var', 'Orman ve sırt deneyinde 17 koşuda 2–92. karelerde ek okuma yok.', 'output/load-check.txt', doc('gltf-file-format-support')],
      ['02', 'Ayrı tampon ve dokular kullanan glTF dosyasını açmak', 'var', 'Q03-B’de KayKit koltuğu ve Poly Haven taburesi Metal ve WebGPU’da açıldı. Taburede ikili tampon ile textures alt dizinindeki üç doku yüklendi. Eksik doku için yol ve düğüm raporlandı.', 'output/models/index.html', doc('gltf-file-format-support')],
      ['03', 'İskelet ve klipleri yüklerken bozuk veriyi reddetmek', 'var', 'Geçersiz iskelet ve klip girdileri için hata dönüşü birim testinde sınanıyor.', 'src/skin/tests.rs', doc('gltf-file-format-support')],
      ['04', 'Eksik yüzey normallerini ve teğetlerini üretmek', 'var', 'Üçgenlerde eksik normal yüz başına hesaplanıyor. Teğetler eksikse yükleyici üretiyor.', loader, doc('interchange-import-reference')],
      ['05', 'Birden çok UV kümesindeki haritaları korumak', 'eksik', 'Multi UV Test’te taban rengi ve ışık yayan doku farklı UV kümeleri istiyor. İki hedefte de UNSUPPORTED_UV_SETS ile reddediliyor. Draco sıkıştırmalı Box için ayrı bir zorunlu uzantı hatası var.', 'output/models/results.json', doc('interchange-import-reference')],
      ['06', 'Dosya gruplarına kayıtlı içe alma kuralları uygulamak', 'eksik', 'Q03-B’de 12 model için aynı yükleme deneyi ve dosya başına tanı var. Kayıtlı ölçek, normal veya dönüştürme kuralları uygulanmıyor. Q07 bir öneri.', 'output/models/README.md'],
      ['07', 'FBX içindeki özel çarpışma şekillerini modelle almak', 'eksik', 'Kapı boşluğu olan bir FBX yükle, çarpışma geometrisi görünmesin ve oyuncu açıklıktan geçsin.', loader, doc('fbx-static-mesh-pipeline')],
      ['08', 'Kaynak sahneyi yenilerken yerel nesne değişikliklerini korumak', 'eksik', 'Bir modeli kaynağında değiştir. Yeniden alma sonrasında editörde taşınmış kopya konumunu korusun.', editor, doc('datasmith-reimport-workflow')],
      ['09', 'Kaynak sahne ile editörün eklenen ve silinen nesnelerini eşitlemek', 'eksik', 'Kaynakta bir pencere ekle, diğerini kaldır. Yenilemede yerel dekor korunarak fark listelensin.', editor, doc('datasmith-reimport-workflow')],
      ['10', 'USD sahnesini katmanlarıyla incelemek', 'eksik', 'Bir USD sahnesini açıp bir katmanı kapat, orijinal dosyayı değiştirmeden sonucu önizle.', loader, doc('universal-scene-description')],
      ['11', 'Sahneyi glTF olarak dışa aktarmak', 'eksik', 'İki nesneli sahneyi dışa yaz, bağımsız görüntüleyicide ölçek ve malzeme eşleşmesini kontrol et. Özel GLB üreticileri genel dışa aktarım sunmuyor.', api, epic('exporting-unreal-engine-content-to-gltf')],
    ],
  },
  {
    id: 'LIB', title: 'İçerik kataloğu ve bağımlılık takibi',
    source: doc('content-browser'),
    lesson: 'Epic arama ve koleksiyonları dosya yerleşiminden ayırır. Luma, örnek sahne listesinden bağımsız bir varlık dizininde kaynakları ve onları kullanan sahneleri birlikte göstermeli.',
    rows: [
      ['01', 'İçeriği ada ve türe göre aramak', 'var', 'UI10 içerik kartlarında klasör, dosya yolu, küçük resim ve açık sahnedeki kullanım sayısı bulunur. Sahne ağacı ayrıca bileşen ve çarpışmayı süzer.', 'output/assembly/README.md'],
      ['02', 'Dosya taşımadan paylaşılabilir bir koleksiyon oluşturmak', 'eksik', 'Farklı dizinlerdeki malzeme ve modelleri tek koleksiyona ekle, ikinci çalışma kopyasından aç.', panel],
      ['03', 'Bir dokunun bağlı olduğu modelleri geriye doğru bulmak', 'eksik', 'Ortak dokudan onu kullanan iki modele ve sahnelere kadar bağımlılık zincirini göster.', editor, doc('reference-viewer')],
      ['04', 'Referansları koruyarak bir varlığı yeniden adlandırmak', 'eksik', 'Q03-B’de fern.glb → specimen.glb değişikliği tek başına rüzgârı kapattı. En uzak düzeyde 2.276 yerine 3.200 üçgen kaldı. Eski yolları kullanan sahneleri güncelleyen genel bir araç yok.', 'output/models/wind.md', doc('working-with-assets')],
      ['05', 'Bağımlılıklarıyla birlikte başka projeye taşımak', 'eksik', 'Tek bir glTF modeli seç, gereken tampon ve dokularla boş projede aç. İlgisiz dosya kopyalanmasın.', 'src/assets.rs', doc('migrating-assets')],
      ['06', 'Ortak bir varlığı silmeden önce etkilenen sahneleri görmek', 'eksik', 'İki sahnenin kullandığı dokuyu silmeyi dene, işlem öncesinde her iki kullanıcıyı da listele.', panel, doc('working-with-assets')],
    ],
  },
  {
    id: 'LEDIT', title: 'Yerel sahne editörü ve modelleme',
    source: doc('level-editor'),
    lesson: 'Sahne seçimi, içerik, sahne ağacı, özellikler ve kaynaklar aynı native çalışma alanındadır. D1 projeleri düzenlenebilir. Hazır motor örnekleri ve oyunun kendi kaynakları ayrı tutulur.',
    rows: [
      ['01', 'Masaüstü panelinden hazır sahneler arasında geçmek', 'var', 'İki dilde hazır sahne kartları, arama ve dört düzenlenebilir örnek. İlk açılış yerel kopya oluşturur. Sonraki açılış düzenlenen sahneyi korur.', 'output/workbench/README.md'],
      ['02', 'Sahneyi izlerken rüzgârı, bulutları ve sisi değiştirmek', 'var', 'Yerel panelde üç anahtar ve kamerayı sıfırlama sınandı. Değişiklikleri projeye yazma ayrı bir iş.', 'src/editor/tests.rs'],
      ['03', 'Yeni bir seviyeyi oluşturup kaydetmek ve yeniden açmak', 'var', 'UI07 ve UI09 ile belge içinde kimlikleri koruyarak düzenle, kaydet ve yeniden aç. A03 ile üretilen gruplar da aynı belgeye yazılır.', 'output/workbench/README.md', doc('working-with-levels')],
      ['04', 'Ağaçta ve 3B görünümde aynı nesneyi seçmek', 'var', 'UI13 kilitleri ve görünürlüğü korunur. UI14 ile elle oluşturulan listeler, UI15 ile güncel sahneyi tarayan kurallar çağrılır. Üç sabit bariyere kopya eklenince dört, geri alınca üç nesne seçildi.', 'output/rules/README.md', doc('selecting-actors')],
      ['05', 'Seçilen nesnenin özelliklerini sayısal düzenlemek', 'var', 'UI11 ortak eksen, malzeme, çarpışma ve ışık alanlarında farklı değerleri gösterir. Düzenlenen alan yalnız ilgili nesnelerde değişir.', 'output/selection/README.md', doc('level-editor-details-panel')],
      ['06', 'Nesneyi sahne içinde taşıma, döndürme ve ölçek araçlarıyla düzenlemek', 'var', 'UI11 çoklu seçimde grup merkezini ve dünya eksenlerini kullanır. Grup ölçeği eşittir. Seçili çocuklar üstüyle birlikte bir kez hareket eder.', 'output/selection/README.md', doc('selecting-actors')],
      ['07', 'Yapı parçalarını ızgaraya ve köşelere hizalamak', 'var', 'UI06’da 100 km’de düz ve dönük duvarları önce ızgaraya sonra en yakın iki sınır köşesine taşıdık. Kalan köşe farkı 0,001 mm altında. Tekil ağ tepe noktası seçimi yok.', studio, doc('actor-snapping')],
      ['08', 'Düzenlemeleri işlem bazında geri almak ve yinelemek', 'var', 'UI11 ile üç bariyerin tek sürüklemesi bir adımda geri alındı. TS ve Rust projelerinde 12 cm hareket geri alınıp yinelendi. Geçmiş oturuma aittir.', 'output/selection/README.md', multiUser],
      ['09', 'Sahneyi oynatıp durdurunca düzenleme durumuna dönmek', 'var', 'UI13 ile gizli ve kilitli Regent LX, Oynat sırasında yeniden görünür. Durdurunca iki tercih de geri gelir. Bu Mac’te proje ve sahneye göre saklanır ve tek tıkla sıfırlanır.', 'output/visibility/README.md', epic('unreal-editor-interface')],
      ['10', 'Editörde bir geometriden diğerini çıkarıp kapı açmak', 'eksik', 'İki kutuyla açıklık kes, çıkan geometrinin yüz yönlerini ve açık kenarlarını denetle.', panel, doc('modeling-tools')],
      ['11', 'Modelin UV adalarını editörde açıp paketlemek', 'eksik', 'Bir modelin dikişlerini seçip UV’leri yeniden yerleştir, denetim dokusuyla taşmayı kontrol et.', panel, doc('modeling-tools')],
      ['12', 'Bir modeli basitleştirip yeni varlık olarak saklamak', 'kismi', 'Çalışma anında bazı statik modeller sadeleşiyor. Seçili modeli düzenleyip ayrı bir varlığa kaydetme yok.', 'output/static-lod/README.md', doc('modeling-tools')],
    ],
  },
  {
    id: 'TEAM', title: 'Sürüm kontrolü ve ortak düzenleme',
    source: doc('source-control'),
    lesson: 'Epic’in çok kullanıcılı düzenlemesi ortak bir başlangıç durumu gerektirir. Seviyedeki anlık düzenlemeler ile kaydedilince paylaşılan varlıklar farklı davranır. Önce iki yerel çalışma kopyasında güvenli birleştirmeyi sına.',
    rows: [
      ['01', 'Aynı seviyedeki iki nesneyi ayrı dosyalarda değiştirmek', 'eksik', 'İki kişinin iki farklı evdeki değişikliği tek seviye dosyasında çakışmadan birleşsin.', editor, doc('one-file-per-actor')],
      ['02', 'Paylaşılan bir varlığı düzenlemeden önce kilitlemek', 'eksik', 'İki editör aynı model için yazma izni istediğinde kilit sahibi görünsün.', panel],
      ['03', 'Editörden varlık geçmişini inceleyip eski sürümü geri getirmek', 'eksik', 'Bir modelin önceki sürümünü aç ve gördüğün sürümü geri al. Depodaki Git geçmişi tek başına bu akışı sağlamıyor.', panel],
      ['04', 'Ortak oturuma katılırken proje sürümünü doğrulamak', 'eksik', 'Uyumsuz başlangıç sürümüyle katılım denemesinde hangi sürümün gerektiğini göster.', editor, multiUser],
      ['05', 'İki kişinin aynı nesneyi çelişkili konumlara sürüklemesini önlemek', 'eksik', 'İlk kullanıcı nesneyi sürüklerken diğerinin hareketini engelle, işlem bitince yeniden izin ver.', panel, multiUser],
      ['06', 'Seviye düzenlemelerini oturumda anlık paylaşmak', 'eksik', 'Bir kullanıcı sandalyeyi taşırken diğerinin görünümündeki gecikmeyi ölç, bırakınca iki konumu karşılaştır.', editor, multiUser],
      ['07', 'Yalnız kendi işlemlerini geri almak', 'eksik', 'İki kullanıcı farklı nesneleri taşısın. Birincinin geri alması ikincinin değişikliğini korusun.', editor, multiUser],
      ['08', 'Ortak oturumda varlık değişikliğini kaydedildiğinde paylaşmak', 'eksik', 'Malzeme düzenlemesi kaydedilmeden diğer kullanıcıya yansımasın, kayıttan sonra iki görünüm eşleşsin.', editor, multiUser],
    ],
  },
]
