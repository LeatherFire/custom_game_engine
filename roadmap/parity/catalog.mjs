// B taraması. A'daki adımları kimlikle yeniden kullan, toplamda bir kez say.
import product from './product.mjs'
import character from './character.mjs'
import nature from './nature.mjs'

export const scenarios = { product, character, nature }
export const groups = [
  ['Sahne ve geometri', 'F01 F02 F03 F04 F05 F06 F07'],
  ['Dosya ve malzeme', 'P01 P02 P05 P06 P08 F08 F09 F10 F11 F12'],
  ['Kamera ve etkileşim', 'P03 P04 P07 G01 G02 K01 K08 F13 F14 F15'],
  ['Işık ve görüntü', 'G07 F16 F17 F18 F19 F20 F21 F22 F23'],
  ['Doğa ve büyük dünya', 'G03 G04 G05 G06 G08 G09 F24 F25'],
  ['Hareket ve fizik', 'K02 K03 K04 K05 K06 K07 F26 F27'],
  ['Ses ve dağıtım', 'K09 G10 F28 F29 F30 F31'],
].map(([name, ids]) => ({ name, ids: ids.split(' ') }))

const api = 'ts/engine.ts'
const frame = 'output/capabilities/frames.tsv'
function row(id, title, scope, ts, mac, web, symbol, description, test) {
  return { id, title, scope, ts, mac, web, three: [description, 'https://threejs.org/docs/pages/' + symbol + '.html'], test }
}
// Bir çağrının ortak TS sözleşmesinde eksik olması iki hedef için de geçerli.
function gap(id, title, limit, symbol, description, test) {
  return row(id, title, 'missing', '', [limit, api], ['Web oyunu da aynı TS sözleşmesiyle sınırlı.', api], symbol, description, test)
}
export const extra = [
  row('F01','Kutu, küre ve zemin oluşturmak','ready','scene.ground()\nscene.box({ position: [-1, .5, 0] })\nscene.sphere({ position: [1, .5, 0] })',
    ['Üç temel şekil aynı karede çizildi.','output/capabilities/main-metal.png'],['Aynı sahne 1080p WebGPU’da açıldı.','output/capabilities/main-web.png'],
    'BoxGeometry','Three.js, BoxGeometry gibi geometrileri Mesh ile birleştirir.','Her şekli ayrı taşı. Yalnız taşınan şeklin ve ona bağlı gölgenin konumunu kontrol et.'),
  row('F02','Nesneyi oluşturmak, taşımak ve silmek','ready','const item = scene.box()\nitem.set({ position: [0, 1, 2] })\nitem.remove()',
    ['Sahne kimliğiyle dönüşüm ve silme komutları okunur.','src/scene.rs'],['Aynı paket WASM üzerinden sahneye gider.','src/web.rs'],
    'Object3D','Object3D dönüşüm, ekleme ve çıkarma işlemlerini sunar.','Aynı karede bir nesneyi silip yenisini üret. Eski kimlikle yenisinin değiştirilemediğini doğrula.'),
  row('F03','Nesneleri bir üst nesneye bağlamak','limited',"const room = scene.load('main')\nroom.node('seating').set({ position: [1, 0, 0] })",
    ['UI07’de üst nesneyi değiştirirken dünya dönüşümü korunur.','src/scene/documents/tests.rs'],['Sahne Atölyesi’nde koltukların üstü seating. Oyun içinde üst değiştirme çağrısı yok.','output/scenes/README.md'],
    'Group','Group ve Object3D bir alt ağaç oluşturur.','Dönen platformun üstüne iki kutu bağla. Birini ayırıp dünya konumunu kontrol et.'),
  row('F04','Üç eksende serbest dönüş','limited',"scene.load('main').node('chair-east').set({ rotation: [.2, .5, .1] })",
    ['D1 yerel dönüşü [x, y, z] radyan olarak saklar.','src/document.rs'],['Yüklenmiş nesnenin üç açısı değişir. Doğrudan scene.box yalnız yaw alır.','scripts/scenes/game.ts'],
    'Quaternion','Object3D yönelimi quaternion ile ifade edilebilir.','Uçağı aynı anda yatır, döndür ve burnunu kaldır. İki platformdaki dünya matrislerini karşılaştır.'),
  gap('F05','Çalışırken özel üçgen ağı üretmek','TS tarafında köşe ve indis dizisi alan geometri çağrısı yok.','BufferGeometry','BufferGeometry özel öznitelik ve indis alır.','Dört köşeli bir yüzeyin yüksekliğini her kare değiştir. Normal ve gölgeyi doğrula.'),
  gap('F06','Çizgi ve yol çizmek','Oyuna açık bir çizgi nesnesi bulunmuyor.','Line','Line, geometri üzerindeki noktaları bağlar.','Aynı rotayı 500 noktalı açık ve kapalı çizgiyle göster.'),
  gap('F07','Nokta bulutu veya parçacık çizmek','TS nokta bulutu ve parçacık çizim komutu sunmuyor.','Points','Points bir geometriyi noktalar halinde çizer.','On bin noktayı taşı ve derinlik örtmesini denetle.'),
  row('F08','Metalik yüzey ve pürüzlülük belirlemek','ready',"scene.sphere({ color: '#c09145', metallic: .9, roughness: .28 })",
    ['Küre ve kutu oluşturulurken yüzey parametreleri alınır.','game/physics.ts'],['Pirinç ve mat yüzeylerin aynı sahnesi çizildi.','output/capabilities/physics-web.png'],
    'MeshStandardMaterial','MeshStandardMaterial metalness ve roughness parametrelerini sunar.','Bir küre dizisinde pürüzlülüğü sıfırdan bire artır. Yansıma genişliğini ölç.'),
  row('F09','Doku ve normal haritasını seçmek','limited',"scene.model('assets/car/concept.glb')",
    ['glTF malzemesinin haritaları okunur. Her malzemede tek UV kümesi sınırı var.','src/mesh.rs'],['İçe aktarılan dokular kullanılabilir. Oyun kodu bir yüzeye yeni harita atayamaz.',api],
    'TextureLoader','TextureLoader görüntüden doku yükler. Malzemenin haritaları atanabilir.','Kutunun renk ve normal haritalarını sahneyi yenilemeden değiştir.'),
  gap('F10','Video karesini doku olarak kullanmak','Hareketli görüntü kaynağına bağlanan bir malzeme seçeneği yok.','VideoTexture','VideoTexture bir video öğesinden kare alır.','Bir ekran yüzeyinde oynatmayı durdur ve kaldığı kareden sürdür.'),
  gap('F11','Özel malzeme yazmak','TS içinden özel gölgelendirici veya malzeme düğümü tanımlanamıyor.','NodeMaterial','NodeMaterial düğümlerle gölgeleme kurar.','Zamana bağlı çizgili bir yüzey yap. Ana kamera ve yansımada aynı anı karşılaştır.'),
  gap('F12','Sahneyi glTF olarak dışa aktarmak','Oyun sahnesi için glTF dışa aktarma çağrısı bulunmuyor.','GLTFExporter','GLTFExporter eklentisi glTF veya GLB üretir.','İki modeli dışa aktar, tekrar yükle ve dönüşümlerini kontrol et.'),
  row('F13','Perspektif kamera ve görüş açısı','ready','scene.camera({ position: [0, 2, 6], target: [0, 1, 0], fov: 38 })',
    ['Otomobil sahnesi özel dikey görüş açısı kullanıyor.','game/car.ts'],['Aynı kamera iki hedefte eşleştirildi.',frame],
    'PerspectiveCamera','PerspectiveCamera dikey görüş açısını dereceyle alır.','Aynı mesafede 30 ve 60 dereceyi karşılaştır. Görüntü merkezini sabit tut.'),
  gap('F14','Ortografik oyun kamerası','Oyun kamerasında paralel projeksiyon seçeneği yok.','OrthographicCamera','OrthographicCamera nesne boyunu mesafeden bağımsız tutar.','Farklı uzaklıklardaki iki eşit küpün aynı piksel genişliğini verdiğini göster.'),
  row('F15','Sahnede eksen tutamaçlarıyla düzenleme','limited','',
    ['Native editör hazır sahnelerde taşıma, döndürme ve ölçekleme sunuyor.','output/editing/README.md'],
    ['Düzenleme araçları web oyuncusuna eklenmiyor.','roadmap/UI.md'],'TransformControls','TransformControls eklentisi taşımaya, döndürmeye ve ölçeklemeye yardım eder.','Bir kutuyu bir eksende sürükle. Kamera hareketinden ayır. Editör aracı native pakette kalmalı.'),
  row('F16','Güneş, gökyüzü ve bulutlar','ready','scene.sun({ direction: [-1, .45, .41], intensity: 1.53 })',
    ['Güneş yönü ve gücü oyun kodunda ayarlanır.','game/valley.ts'],['Gökyüzü 20 saniyelik ileri zamanla da karşılaştırıldı.','output/sky-parity.txt'],
    'DirectionalLight','DirectionalLight yönlü ışık sağlar. Gökyüzü ve bulutlar ayrıca kurulur.','Güneşi ufka indir. Gölge yönüyle gökyüzü değişiminin birbirini izlediğini göster.'),
  row('F17','Noktasal ve konik ışık eklemek','ready','scene.pointLight({ color: "#ff6633" })\nscene.spotLight({ angle: 28, target: [1,0,0], shadow: true })',
    ['Nokta ve spot ışıklar hareket eder. Seçili ışıklar 16 gölge yüzünü paylaşır.','output/local-shadows/README.md'],
    ['WebGPU aynı 64 ışık sınırını, koni ve gölge ayarlarını kullanır.','output/local-shadows/cases/cases.json'],'SpotLight','PointLight çevresini, SpotLight bir koniyi aydınlatır.','Bir odada iki farklı renkli lambayı ayrı hareket ettir.'),
  row('F18','Güneş gölgesi ve yüzey teması','ready','scene.sun()\nscene.ground()\nscene.box({ position: [0, .5, 0] })',
    ['Küre gölgesi ve zeminin temas kontrastı ölçüldü.','output/light-check.txt'],['Aynı temas ve gölge deneyi tarayıcıda da yapıldı.','output/light-check-web.txt'],
    'DirectionalLight','Yönlü ışıkta gölge için castShadow özelliği bulunur.','Küreyi zeminden kaldır. Temas bölgesinin ayrıldığını ve gölge yumuşaklığını denetle.'),
  row('F19','Dinamik dolaylı aydınlatma','ready','scene.sun()',
    ['Duvar rengi, örtme ve yeniden açılma deneyi DDGI katkısını ayırdı.','output/gi-check.txt'],['Gölde 180 karede SSGI, 84 karede GI ışınları çalıştı. Renk katkısı ayrıca ölçülmedi.','output/water/stages.tsv'],
    'LightProbe','LightProbe ortam aydınlatması sağlar. Dinamik DDGI + SSGI ile aynı yöntem sayılmadı.','Kadraj dışındaki duvarı kırmızıdan griye değiştir. Dolaylı renk değişimini iki platformda ölç.'),
  row('F20','Ekran dışı yansımalar','ready',"scene.sphere({ metallic: 1, roughness: .1 })",
    ['Kamera arkasındaki renkli panonun metal küredeki yansıması ölçüldü.','output/reflection-check.txt'],['Gölde 180 karede SSR çalıştı, 6 karede yerel yansımalar güncellendi. Renk deneyi ayrıca yapılmadı.','output/water/stages.tsv'],
    'ReflectorNode','ReflectorNode düzlem yansıması için bir araçtır. Genel yerel yansıma ve SSR farklı bir çözümdür.','Renkli bir kutuyu kamera dışına taşı. Yansımanın hangi açılarda korunduğunu ölç.'),
  row('F21','Pozlama, TAA, bloom ve tonlama','ready','scene.sun()',
    ['Varsayılan çizim hattı kamera işlemlerini üstlenir.','ARCHITECTURE.md'],['Göl turunda efektlerin GPU süreleri kaydedildi.','output/water/stages.tsv'],
    'RenderPipeline','WebGPU tarafında RenderPipeline ile efekt zinciri kurulabilir. Aynı varsayılan görünüm iddiası yok.','Kamerayı karanlık bir köşeden güneşe çevir. Pozlama süresini ve hareket izini ölç.'),
  row('F22','Alan derinliğini ayarlamak','ready','scene.camera({ position: [0, 0, 2.8], target: [0, 0, 0], fov: 39, focusDistance: 0.75, fStop: 1.5 })',
    ['Metal’de 0,75 ve 2,6 metredeki iki odak noktası ile f/1,5 ve f/16 ölçüldü.','output/night/optics/results.json'],['Aynı netlik geçişi WebGPU’da sınandı.','output/night/optics/web-pull.png'],
    'RenderPipeline','WebGPU işlem hattında odak etkisi ayrıca kurulur.','Odak noktasını öndeki camdan arkadaki modele taşı ve iki bölgenin keskinliğini ölç.'),
  gap('F23','İkinci kamerayı dokuya çizmek','İç yansıma kamerası var. Oyuna açık ikinci kamera hedefi yok.','RenderTarget','RenderTarget sonucu malzemede okunabilecek bir dokuya yönlendirir.','Bir ekranda arkaya bakan ikinci kamera görüntüsünü göster.'),
  row('F24','Aynı modeli toplu çizmek','ready',"for (let i=0; i<8; i++) scene.model('assets/nature/pine.glb', { position: [i, 0, 0] })",
    ['Aynı geometriyi kullanan nesneler gruplanıyor.','src/renderer.rs'],['Orman ve gölde gruplama öncesi ve sonrası 37’şer kare ölçüldü.','output/tree-batches.md'],
    'InstancedMesh','InstancedMesh aynı geometri ve malzemeyi farklı dönüşümlerle çizer.','Bin çamdan yalnız onunu taşı. Ekrandaki sonuçla çizim sayısını denetle.'),
  row('F25','Modele göre ayrıntı düzeyi belirlemek','limited',"scene.model('assets/nature/stone.glb')",
    ['Sabit modeller ve bitkiler için otomatik seçim var.','output/static-lod/README.md'],['Aynı örnekler ölçüldü. TS özel LOD zinciri almıyor.','output/static-lod/README.md'],
    'LOD','LOD farklı mesafelere farklı nesneler ekler.','Üç elle hazırlanmış model arasında yaklaşma ve uzaklaşma geçişini sına.'),
  gap('F26','Yüz ifadeleri için şekil anahtarları','İskelet pozları destekleniyor. Morf hedef ağırlıkları oyun koduna açık değil.','Mesh','Mesh üzerindeki morphTargetInfluences ile ağırlıklar değiştirilebilir.','Gülümseme ve göz kırpmayı aynı yüzde bağımsız oynat.'),
  gap('F27','Klipleri vücut bölgelerine göre katmanlamak','play hedef klibe geçer. Üst ve alt gövdeyi ayrı karıştırma kontrolü yok.','AnimationMixer','AnimationMixer birden çok eylemi yönetir. Bölge ayrımı için izleri oyun ayırır.','Bacaklar yürürken yalnız kolun selam vermesini sağla.'),
  row('F28','Tek sesi durdurmak ve kısmak','limited',"scene.sound('water.wav', { loop: true })",
    ['Sahne duraklatması var. sound çağrısı tekil kontrol döndürmüyor.',api],['Sekme ve sahne geçişi sınandı. Tekil ses seviyesi ayarı yok.','output/sound/lifecycle/web.json'],
    'Audio','Audio ses düzeyi ve oynatmayı yönetir.','Yalnız suyu kıs. Rüzgâr ve klip saatinin değişmediğini kontrol et.'),
  row('F29','Aynı oyunu iki hedefte çalıştırmak','ready','scene.sun()',
    ['Mac, JavaScriptCore ve Metal ile aynı oyun paketini çalıştırır.','output/capabilities/build.txt'],['Chrome WebGPU’da altı sahnenin aynı paketten görüntüsü var.',frame],
    'WebGPURenderer','Three.js WebGPURenderer tarayıcıdaki karşılıktır. Ayrı bir native Metal oyuncusu bu kıyasın dışında.','İki hedefte aynı girdi sırasını oynat. Oyun paketinin ve sahne sonucunun eşleştiğini doğrula.'),
  row('F30','WebGPU olmayan tarayıcıda çalışmak','missing','',
    ['Native Metal uygulaması tarayıcı gerektirmez. Bu ölçüt yalnız web için geçerli.','src/main.rs'],['WebGPU yoksa oyun başlatılamıyor. WebGL yedek yolu yok.','web/app.js'],
    'WebGPURenderer','WebGPURenderer WebGL 2 arka ucuna geçebilir.','WebGPU kapalı bir tarayıcıda başlangıcı sına. Bu ayrı bir platform kararı gerektirir.'),
  gap('F31','XR oturumuna bağlanmak','Ortak oyun sözleşmesinde göz başına kamera ve XR oturum yönetimi yok.','WebXRManager','WebXRManager, WebGLRenderer ile WebXR oturumunu yönetir.','Destekli bir cihazda iki göz kameralarını ve oturumdan çıkışı doğrula.'),
]
