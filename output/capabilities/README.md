# U01 · Luma ve Three.js r187

[Etkileşimli rapor](index.html) · [Karar ve deneyleri tekrarlama](../../roadmap/PARITY.md) · [Yol haritası](../../ROADMAP.md)

Hazır, belirtilen işin mevcut sınırlar içinde yapılabildiğini gösterir. Kısmi, bir bileşenin veya elle kurulan bir örneğin çalıştığını gösterir. Eksik, oyun kodunun henüz o işlemi sunmadığı anlamına gelir. Kaynak incelemesiyle deney sonuçlarını her satırda ayrı okuyun.

| Kullanım | Hazır | Kısmi | Eksik | Toplam | Sınır |
|---|---:|---:|---:|---:|---|
| Ürün görüntüleyici | 5 | 2 | 1 | 8 | Otomobilde bir parçayı seçip boyayabiliyoruz. Adıyla parça bulma ve otomatik kadraj henüz yok. |
| Oynanabilir karakter | 6 | 3 | 0 | 9 | scene.character() sahneye tek bir yerleşik karakter ve takip kamerası ekler. Sabit engeller için fizik gövdesi gerekir. Koşma, adım sesi ve özel iskeletlerde otomatik klip seçimi eksik. |
| Doğa gezintisi | 6 | 2 | 2 | 10 | Su, rüzgâr ve sis birlikte çalışıyor. Serbest yürüyüş ve aynı sahnede gölle nehri birleştirme eksik. |
| Özellik kataloğu | 30 | 13 | 15 | 58 | Yedi başlıkta üç senaryonun adımları ve ek özellikler var. Her satır bir kez sayılıyor. |

Katalog ilk üç satırı içerir. Toplamlar yol haritası işi veya tüm Three.js özelliklerinin tamamlanma oranı değildir. 41 kod örneği ayrı ayrı tip kontrolünden ve ilk TS komut paketinin üretiminden geçti. Örnekler yalnızca ilgili çağrıyı gösterir. Her biri tam sahne çizimi anlamına gelmez.

## Luma’da aynı kameradan iki görüntü

Apple M3 Pro, 1920 × 1080, 32. kare. Ortalama mutlak RGB kanal farkı ve en büyük kanal farkı 0–255 ölçeğindedir. Son sütun herhangi bir kanalda 32’yi aşan piksel sayısıdır. Bu tablo FPS, hareket veya motorlar arası görsel kalite ölçmez.

| Sahne | Mac | Chrome | Ortalama | En büyük | 32 üstü |
|---|---|---|---:|---:|---:|
| Otomobil | [Metal](car-metal.png) | [WebGPU](car-web.png) | 0,03706469 | 12 | 0 |
| Turna Göleti | [Metal](flight-metal.png) | [WebGPU](flight-web.png) | 0,02621576 | 83 | 4 |
| Orman Gölü | [Metal](lake-metal.png) | [WebGPU](lake-web.png) | 0,03865998 | 20 | 0 |
| Fizik Atölyesi | [Metal](physics-metal.png) | [WebGPU](physics-web.png) | 0,02831517 | 3 | 0 |
| Dağ Vadisi | [Metal](valley-metal.png) | [WebGPU](valley-web.png) | 0,0290461 | 10 | 0 |
| Küp ve küre | [Metal](main-metal.png) | [WebGPU](main-web.png) | 0,01953881 | 5 | 0 |

[İlk tur](frames.tsv) · [İkinci tur](frames-repeat.tsv) · [Aynı platformda iki tur arasındaki fark](repeat.tsv) · [Derleme özetleri](build.txt) · [Three.js parça seçimi ve renk deneyi](product.json) · [Luma ile iki otomobilde seçim ve boya](../picking/README.md)

[Çam Geçidi oyun kodu](../../game/walk.ts) · [Karakter ve kamera ölçümleri](../character/README.md) · [Tarayıcıda klavye ve fare](../character/input.json) · [Yürüyüş](../character/motion.tsv) · [Sütun çevresinde takip kamerası](../character/orbit.tsv)

Car Concept · Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH. Luma boya, malzeme ve UV düzenini uyarladı, dokuları yeniden paketledi ve logoları kaldırdı. [Kaynak ve değişiklikler](../../assets/car/LICENSE.md) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [Diğer varlıklar](../../assets/LICENSE.md)

## Katalog

P ürün görüntüleyiciyi, K karakteri, G gezintiyi, F ek taramayı gösterir. Deney önerileri henüz tamamlanmış testler değildir.

### Sahne ve geometri

#### U01/F01 · Kutu, küre ve zemin oluşturmak — Hazır

- [Mac](../../output/capabilities/main-metal.png) — Üç temel şekil aynı karede çizildi.
- [Web](../../output/capabilities/main-web.png) — Aynı sahne 1080p WebGPU’da açıldı.
- [Three.js](https://threejs.org/docs/pages/BoxGeometry.html) — Three.js, BoxGeometry gibi geometrileri Mesh ile birleştirir.
- Önerilen deney — Her şekli ayrı taşı. Yalnız taşınan şeklin ve ona bağlı gölgenin konumunu kontrol et.

```ts
scene.ground()
scene.box({ position: [-1, .5, 0] })
scene.sphere({ position: [1, .5, 0] })
```

#### U01/F02 · Nesneyi oluşturmak, taşımak ve silmek — Hazır

- [Mac](../../src/scene.rs) — Sahne kimliğiyle dönüşüm ve silme komutları okunur.
- [Web](../../src/web.rs) — Aynı paket WASM üzerinden sahneye gider.
- [Three.js](https://threejs.org/docs/pages/Object3D.html) — Object3D dönüşüm, ekleme ve çıkarma işlemlerini sunar.
- Önerilen deney — Aynı karede bir nesneyi silip yenisini üret. Eski kimlikle yenisinin değiştirilemediğini doğrula.

```ts
const item = scene.box()
item.set({ position: [0, 1, 2] })
item.remove()
```

#### U01/F03 · Nesneleri bir üst nesneye bağlamak — Kısmi

- [Mac](../../src/scene/documents/tests.rs) — UI07’de üst nesneyi değiştirirken dünya dönüşümü korunur.
- [Web](../../output/scenes/README.md) — Sahne Atölyesi’nde koltukların üstü seating. Oyun içinde üst değiştirme çağrısı yok.
- [Three.js](https://threejs.org/docs/pages/Group.html) — Group ve Object3D bir alt ağaç oluşturur.
- Önerilen deney — Dönen platformun üstüne iki kutu bağla. Birini ayırıp dünya konumunu kontrol et.

```ts
const room = scene.load('main')
room.node('seating').set({ position: [1, 0, 0] })
```

#### U01/F04 · Üç eksende serbest dönüş — Kısmi

- [Mac](../../src/document.rs) — D1 yerel dönüşü [x, y, z] radyan olarak saklar.
- [Web](../../scripts/scenes/game.ts) — Yüklenmiş nesnenin üç açısı değişir. Doğrudan scene.box yalnız yaw alır.
- [Three.js](https://threejs.org/docs/pages/Quaternion.html) — Object3D yönelimi quaternion ile ifade edilebilir.
- Önerilen deney — Uçağı aynı anda yatır, döndür ve burnunu kaldır. İki platformdaki dünya matrislerini karşılaştır.

```ts
scene.load('main').node('chair-east').set({ rotation: [.2, .5, .1] })
```

#### U01/F05 · Çalışırken özel üçgen ağı üretmek — Eksik

- [Mac](../../ts/engine.ts) — TS tarafında köşe ve indis dizisi alan geometri çağrısı yok.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/BufferGeometry.html) — BufferGeometry özel öznitelik ve indis alır.
- Önerilen deney — Dört köşeli bir yüzeyin yüksekliğini her kare değiştir. Normal ve gölgeyi doğrula.

#### U01/F06 · Çizgi ve yol çizmek — Eksik

- [Mac](../../ts/engine.ts) — Oyuna açık bir çizgi nesnesi bulunmuyor.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/Line.html) — Line, geometri üzerindeki noktaları bağlar.
- Önerilen deney — Aynı rotayı 500 noktalı açık ve kapalı çizgiyle göster.

#### U01/F07 · Nokta bulutu veya parçacık çizmek — Eksik

- [Mac](../../ts/engine.ts) — TS nokta bulutu ve parçacık çizim komutu sunmuyor.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/Points.html) — Points bir geometriyi noktalar halinde çizer.
- Önerilen deney — On bin noktayı taşı ve derinlik örtmesini denetle.

### Dosya ve malzeme

#### U01/P01 · Statik bir GLB ürünü açmak — Hazır

- [Mac](../../output/capabilities/car-metal.png) — Otomobil sahnesi Metal’de 1920 × 1080 çizildi.
- [Web](../../output/capabilities/car-web.png) — Aynı sahnede Metal ile ortalama RGB farkı 0,037/255.
- [Three.js](https://threejs.org/docs/pages/GLTFLoader.html) — GLTFLoader eklentisi glTF ve GLB dosyalarını açar.
- Önerilen deney — Otomobili aynı kamerayla GLB ve harici dokulu glTF olarak aç. İki biçimde de parça ve doku kaybını denetle.

```ts
scene.model('assets/car/concept.glb')
```

#### U01/P02 · Yükleme durumunu izlemek — Kısmi

- [Mac](../../src/load.rs) — Yükleme süreleri ölçüm komutuyla alınır. Oyuna ilerleme bilgisi dönmez.
- [Web](../../web/app.js) — Sayfa yüklemeyi izler. Oyun koduna model başına sonuç iletilmez.
- [Three.js](https://threejs.org/docs/pages/LoadingManager.html) — LoadingManager yüklenen öğe sayısını ve hataları bildirir.
- Önerilen deney — İki üründen birini geciktir, diğerinin dokusunu eksik bırak. Oyun her ürünün sonucunu ayrı alabilmeli.

#### U01/P05 · Renkli camın ışık geçirgenliğini göstermek — Hazır

- [Mac](../../output/glass-check.txt) — Atölyede üç camın renk soğurması ve arka plan kontrastı ölçüldü.
- [Web](../../output/glass-check.txt) — Aynı üç camın renk payları Metal ile üç ondalık basamakta eşleşti.
- [Three.js](https://threejs.org/docs/pages/MeshPhysicalMaterial.html) — MeshPhysicalMaterial geçirgenlik, kalınlık ve soğurma ayarları sunar.
- Önerilen deney — Tek şişeyi farklı kalınlıklarla aynı ışıkta çiz. Kalınlık arttıkça arka plandaki renk değişimini ölç.

```ts
scene.model('assets/atelier/still-life.glb')
```

#### U01/P06 · Model içindeki parçaya adıyla erişmek — Eksik

- [Mac](../../src/mesh.rs) — Tıklanan düğümün adı korunuyor. Bir parçayı adıyla arama ve tek başına döndürme henüz yok.
- [Web](../../ts/engine.ts) — Seçilen parçanın adı ve numarası okunabilir. Doğrudan adla sorgu yok.
- [Three.js](https://threejs.org/docs/pages/Object3D.html) — Object3D.getObjectByName alt düğümleri adla arar.
- Önerilen deney — Otomobilde WheelFrontL ve WheelFrontR düğümlerini bul. Yalnız sol ön tekerleği döndür.

#### U01/P08 · Seçilen parçanın boyasını değiştirmek — Hazır

- [Mac](../../output/picking/pair.png) — Seçili örneğin kaputu boyandı. Kapı ve ikinci otomobil kırmızı kaldı. Boya geri alınabilir.
- [Web](../../output/picking/colors.tsv) — WebGPU’da iki örneğin kaputları ve kapı üzerinde önce, sonra ve geri almada RGB ölçüldü.
- [Three.js](https://threejs.org/docs/pages/MeshStandardMaterial.html) — MeshStandardMaterial renk ve pürüzlülük sunar. Paylaşılan malzemeyi önce kopyalamak gerekir.
- Önerilen deney — Aynı boyayı kullanan BodyHood ve BodyDoorLColor1 parçalarından yalnız kaputu mavi yap. Kapı ve ikinci otomobil değişmemeli.

```ts
const car = scene.model('assets/car/concept.glb')
scene.onUpdate(() => {
  const hit = scene.pick()
  if (hit?.model === car && hit.part === 'BodyHood') hit.setColor('#005fb8')
})
```

#### U01/F08 · Metalik yüzey ve pürüzlülük belirlemek — Hazır

- [Mac](../../game/physics.ts) — Küre ve kutu oluşturulurken yüzey parametreleri alınır.
- [Web](../../output/capabilities/physics-web.png) — Pirinç ve mat yüzeylerin aynı sahnesi çizildi.
- [Three.js](https://threejs.org/docs/pages/MeshStandardMaterial.html) — MeshStandardMaterial metalness ve roughness parametrelerini sunar.
- Önerilen deney — Bir küre dizisinde pürüzlülüğü sıfırdan bire artır. Yansıma genişliğini ölç.

```ts
scene.sphere({ color: '#c09145', metallic: .9, roughness: .28 })
```

#### U01/F09 · Doku ve normal haritasını seçmek — Kısmi

- [Mac](../../src/mesh.rs) — glTF malzemesinin haritaları okunur. Her malzemede tek UV kümesi sınırı var.
- [Web](../../ts/engine.ts) — İçe aktarılan dokular kullanılabilir. Oyun kodu bir yüzeye yeni harita atayamaz.
- [Three.js](https://threejs.org/docs/pages/TextureLoader.html) — TextureLoader görüntüden doku yükler. Malzemenin haritaları atanabilir.
- Önerilen deney — Kutunun renk ve normal haritalarını sahneyi yenilemeden değiştir.

```ts
scene.model('assets/car/concept.glb')
```

#### U01/F10 · Video karesini doku olarak kullanmak — Eksik

- [Mac](../../ts/engine.ts) — Hareketli görüntü kaynağına bağlanan bir malzeme seçeneği yok.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/VideoTexture.html) — VideoTexture bir video öğesinden kare alır.
- Önerilen deney — Bir ekran yüzeyinde oynatmayı durdur ve kaldığı kareden sürdür.

#### U01/F11 · Özel malzeme yazmak — Eksik

- [Mac](../../ts/engine.ts) — TS içinden özel gölgelendirici veya malzeme düğümü tanımlanamıyor.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/NodeMaterial.html) — NodeMaterial düğümlerle gölgeleme kurar.
- Önerilen deney — Zamana bağlı çizgili bir yüzey yap. Ana kamera ve yansımada aynı anı karşılaştır.

#### U01/F12 · Sahneyi glTF olarak dışa aktarmak — Eksik

- [Mac](../../ts/engine.ts) — Oyun sahnesi için glTF dışa aktarma çağrısı bulunmuyor.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/GLTFExporter.html) — GLTFExporter eklentisi glTF veya GLB üretir.
- Önerilen deney — İki modeli dışa aktar, tekrar yükle ve dönüşümlerini kontrol et.

### Kamera ve etkileşim

#### U01/P03 · Ürünü kadraja sığdırmak — Kısmi

- [Mac](../../game/car.ts) — Otomobil için kamera konumu ve hedefi elle girilmiş.
- [Web](../../ts/engine.ts) — Ortak TS arayüzü kamerayı ayarlar. Modelin sınırlarını okuyamaz.
- [Three.js](https://threejs.org/docs/pages/Box3.html) — Box3.setFromObject ürünün sınırlarını verir. Kamera mesafesini uygulama hesaplar.
- Önerilen deney — Ölçeği on kat farklı iki ürünü yatay ve dikey ekranda elle ayar yapmadan ortala. Hiçbir kenar kesilmemeli.

```ts
scene.camera({ position: [4.7, 1.65, 4.9], target: [0, .76, .16], fov: 29 })
```

#### U01/P04 · Ürünün etrafında dönmek ve yaklaşmak — Hazır

- [Mac](../../output/platform/report.txt) — Kamera hedefi çevresinde dönüş ve yaklaşma fener sahnesinde sınandı.
- [Web](../../output/platform/camera.tsv) — Fenerin aynı hareket rotası Metal ile 37 karede karşılaştırıldı.
- [Three.js](https://threejs.org/docs/pages/OrbitControls.html) — OrbitControls eklentisi hedef etrafında dönüş ve yakınlaştırma sağlar.
- Önerilen deney — Aynı sürükleme ve tekerlek hareketini otomobilde uygula. İki platformda son kadrajı karşılaştır.

```ts
scene.camera({ position: [4.7, 1.65, 4.9], target: [0, .76, .16], fov: 29 })
```

#### U01/P07 · Tıklanan parçayı seçmek — Hazır

- [Mac](../../output/picking/clicks.tsv) — Statik GLB üzerinde ilk görünen üçgenin model ve düğüm kimliği alındı. Kaput, cam ve iki otomobil ayırt edildi.
- [Web](../../output/picking/browser.json) — Chrome’da kaput, cam, kapı, boşluk ve sürükleme gerçek fare olaylarıyla sınandı.
- [Three.js](https://threejs.org/docs/pages/Raycaster.html) — Raycaster kamera ışınının kestiği nesneleri uzaklığa göre sıralar.
- Önerilen deney — Kaputa, ön cama ve boşluğa tıkla. İlk iki tıklama doğru parçayı bulmalı, sonuncusu ve sürükleme seçim yapmamalı.

```ts
scene.model('assets/car/concept.glb')
scene.onUpdate(() => {
  const hit = scene.pick()
  if (hit) scene.state.part = hit.part
})
```

#### U01/G01 · Kamerayı belirli bir rotada gezdirmek — Hazır

- [Mac](../../game/flight.ts) — Turna Göleti’nde kamera iki kuşla birlikte döner. Sürükleme takibi bırakır.
- [Web](../../output/animation/README.md) — Takip rotasında 100 km ötedeki 10 görüntünün Metal ile ortalama farkı 0,03338/255.
- [Three.js](https://threejs.org/docs/pages/PerspectiveCamera.html) — PerspectiveCamera konumunu ve bakış yönünü her karede oyun günceller.
- Önerilen deney — Kıyıdan ormana 10 saniyede ilerle. Beşinci saniyede sürükleyip otomatik takibin durduğunu kontrol et.

```ts
scene.onUpdate(({ time }) => scene.camera({ position: [0, 2, 29 - Math.min(time, 10)], target: [0, 1, -20] }))
```

#### U01/G02 · Hazır birinci şahıs denetimiyle yürümek — Eksik

- [Mac](../../game/input.ts) — WASD yönü oyun koduna ulaşır. Göz hizasında yürüyüş ve zemin takibi hazır değil.
- [Web](../../ts/engine.ts) — Fare ve iki eksen var. Hazır birinci şahıs denetimi yok.
- [Three.js](https://threejs.org/docs/pages/FirstPersonControls.html) — FirstPersonControls eklentisi yön ve hareketi yönetir. Zemini izleme oyun koduna kalır.
- Önerilen deney — W ve D ile çapraz ilerlerken fareyle sola bak. Oyun hareket ederken editör ayarlarının ve açık sahnenin değişmediğini doğrula.

#### U01/K01 · Klavyeyle dört yöne hareket etmek — Hazır

- [Mac](../../output/input/README.md) — Giriş Deneyi’nde küre WASD ile hareket ediyor. Çapraz yönlerin uzunluğu bir. JavaScriptCore deneyi ve Metal kaydı var.
- [Web](../../output/workbench/README.md) — Chrome’da W+D ve kısa basışlar korundu. U06 ile Game.json tuşları değiştiğinde ayrı TS ve Rust oyunları aynı eylemi okur.
- [Three.js](https://threejs.org/docs/pages/FirstPersonControls.html) — FirstPersonControls eklentisi WASD ile kamera hareketi sağlar.
- Önerilen deney — W ve D ile çapraz ilerle. Sahne değişmeden ve düz yürüyüşten hızlanmadan köşeye ulaş.

```ts
const ball = scene.sphere()
let x = 0, z = 0
scene.onUpdate(({ input, dt }) => {
  x += input.move.x * dt
  z += input.move.y * dt
  ball.set({ position: [x, 0, z] })
})
```

#### U01/K08 · Yerleşik karakteri takip kamerasıyla izlemek — Hazır

- [Mac](../../output/character/orbit.mp4) — Çam Geçidi’nde sütun görüşe girerken kamera karaktere yaklaşıyor. Sütunu geçince eski mesafesine yumuşakça dönüyor.
- [Web](../../output/character/orbit.tsv) — Sütun çevresindeki dönüşte WebGPU ve Metal görüntüleri 13 kare çiftinde karşılaştırıldı.
- [Three.js](https://threejs.org/docs/pages/Object3D.html) — Kamera Object3D.lookAt ile hedefe yönelir. Takip mesafesini oyun hesaplar.
- Önerilen deney — Sol okla kamerayı sütunun arkasından geçir. Kamera sütuna girmeden yaklaşmalı ve engeli geçince eski mesafesine dönmeli.

```ts
scene.ground({ body: 'fixed' })
scene.box({ position: [2.5, 1.75, -1.25], size: [0.5, 3.5, 0.5], body: 'fixed' })
scene.character()
```

#### U01/F13 · Perspektif kamera ve görüş açısı — Hazır

- [Mac](../../game/car.ts) — Otomobil sahnesi özel dikey görüş açısı kullanıyor.
- [Web](../../output/capabilities/frames.tsv) — Aynı kamera iki hedefte eşleştirildi.
- [Three.js](https://threejs.org/docs/pages/PerspectiveCamera.html) — PerspectiveCamera dikey görüş açısını dereceyle alır.
- Önerilen deney — Aynı mesafede 30 ve 60 dereceyi karşılaştır. Görüntü merkezini sabit tut.

```ts
scene.camera({ position: [0, 2, 6], target: [0, 1, 0], fov: 38 })
```

#### U01/F14 · Ortografik oyun kamerası — Eksik

- [Mac](../../ts/engine.ts) — Oyun kamerasında paralel projeksiyon seçeneği yok.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/OrthographicCamera.html) — OrthographicCamera nesne boyunu mesafeden bağımsız tutar.
- Önerilen deney — Farklı uzaklıklardaki iki eşit küpün aynı piksel genişliğini verdiğini göster.

#### U01/F15 · Sahnede eksen tutamaçlarıyla düzenleme — Kısmi

- [Mac](../../output/editing/README.md) — Native editör hazır sahnelerde taşıma, döndürme ve ölçekleme sunuyor.
- [Web](../../roadmap/UI.md) — Düzenleme araçları web oyuncusuna eklenmiyor.
- [Three.js](https://threejs.org/docs/pages/TransformControls.html) — TransformControls eklentisi taşımaya, döndürmeye ve ölçeklemeye yardım eder.
- Önerilen deney — Bir kutuyu bir eksende sürükle. Kamera hareketinden ayır. Editör aracı native pakette kalmalı.

### Işık ve görüntü

#### U01/G07 · Su, hacimsel sis ve kamera efektlerini birleştirmek — Hazır

- [Mac](../../output/water/stages.tsv) — Orman Gölü’nde su, sis, TAA, bloom ve otomatik pozlama 180 ölçüm karesinin tamamında etkindi.
- [Web](../../output/water/stages.tsv) — Aynı beş işlem 180 karede çalıştı. Sis aşamasının ortalama GPU süresi 0,855 ms.
- [Three.js](https://threejs.org/docs/pages/RenderPipeline.html) — WebGPURenderer ile RenderPipeline efektleri birleştirir. Efekt seçimini uygulama yapar.
- Önerilen deney — Güneşli kıyıdan koyu ağaç gölgesine gir. Pozlamanın oturma süresini ve su kenarındaki izleri ölç.

```ts
scene.model('assets/nature/lakebed.glb')
```

#### U01/F16 · Güneş, gökyüzü ve bulutlar — Hazır

- [Mac](../../game/valley.ts) — Güneş yönü ve gücü oyun kodunda ayarlanır.
- [Web](../../output/sky-parity.txt) — Gökyüzü 20 saniyelik ileri zamanla da karşılaştırıldı.
- [Three.js](https://threejs.org/docs/pages/DirectionalLight.html) — DirectionalLight yönlü ışık sağlar. Gökyüzü ve bulutlar ayrıca kurulur.
- Önerilen deney — Güneşi ufka indir. Gölge yönüyle gökyüzü değişiminin birbirini izlediğini göster.

```ts
scene.sun({ direction: [-1, .45, .41], intensity: 1.53 })
```

#### U01/F17 · Noktasal ve konik ışık eklemek — Hazır

- [Mac](../../output/local-shadows/README.md) — Nokta ve spot ışıklar hareket eder. Seçili ışıklar 16 gölge yüzünü paylaşır.
- [Web](../../output/local-shadows/cases/cases.json) — WebGPU aynı 64 ışık sınırını, koni ve gölge ayarlarını kullanır.
- [Three.js](https://threejs.org/docs/pages/SpotLight.html) — PointLight çevresini, SpotLight bir koniyi aydınlatır.
- Önerilen deney — Bir odada iki farklı renkli lambayı ayrı hareket ettir.

```ts
scene.pointLight({ color: "#ff6633" })
scene.spotLight({ angle: 28, target: [1,0,0], shadow: true })
```

#### U01/F18 · Güneş gölgesi ve yüzey teması — Hazır

- [Mac](../../output/light-check.txt) — Küre gölgesi ve zeminin temas kontrastı ölçüldü.
- [Web](../../output/light-check-web.txt) — Aynı temas ve gölge deneyi tarayıcıda da yapıldı.
- [Three.js](https://threejs.org/docs/pages/DirectionalLight.html) — Yönlü ışıkta gölge için castShadow özelliği bulunur.
- Önerilen deney — Küreyi zeminden kaldır. Temas bölgesinin ayrıldığını ve gölge yumuşaklığını denetle.

```ts
scene.sun()
scene.ground()
scene.box({ position: [0, .5, 0] })
```

#### U01/F19 · Dinamik dolaylı aydınlatma — Hazır

- [Mac](../../output/gi-check.txt) — Duvar rengi, örtme ve yeniden açılma deneyi DDGI katkısını ayırdı.
- [Web](../../output/water/stages.tsv) — Gölde 180 karede SSGI, 84 karede GI ışınları çalıştı. Renk katkısı ayrıca ölçülmedi.
- [Three.js](https://threejs.org/docs/pages/LightProbe.html) — LightProbe ortam aydınlatması sağlar. Dinamik DDGI + SSGI ile aynı yöntem sayılmadı.
- Önerilen deney — Kadraj dışındaki duvarı kırmızıdan griye değiştir. Dolaylı renk değişimini iki platformda ölç.

```ts
scene.sun()
```

#### U01/F20 · Ekran dışı yansımalar — Hazır

- [Mac](../../output/reflection-check.txt) — Kamera arkasındaki renkli panonun metal küredeki yansıması ölçüldü.
- [Web](../../output/water/stages.tsv) — Gölde 180 karede SSR çalıştı, 6 karede yerel yansımalar güncellendi. Renk deneyi ayrıca yapılmadı.
- [Three.js](https://threejs.org/docs/pages/ReflectorNode.html) — ReflectorNode düzlem yansıması için bir araçtır. Genel yerel yansıma ve SSR farklı bir çözümdür.
- Önerilen deney — Renkli bir kutuyu kamera dışına taşı. Yansımanın hangi açılarda korunduğunu ölç.

```ts
scene.sphere({ metallic: 1, roughness: .1 })
```

#### U01/F21 · Pozlama, TAA, bloom ve tonlama — Hazır

- [Mac](../../ARCHITECTURE.md) — Varsayılan çizim hattı kamera işlemlerini üstlenir.
- [Web](../../output/water/stages.tsv) — Göl turunda efektlerin GPU süreleri kaydedildi.
- [Three.js](https://threejs.org/docs/pages/RenderPipeline.html) — WebGPU tarafında RenderPipeline ile efekt zinciri kurulabilir. Aynı varsayılan görünüm iddiası yok.
- Önerilen deney — Kamerayı karanlık bir köşeden güneşe çevir. Pozlama süresini ve hareket izini ölç.

```ts
scene.sun()
```

#### U01/F22 · Alan derinliğini ayarlamak — Hazır

- [Mac](../../output/night/optics/results.json) — Metal’de 0,75 ve 2,6 metredeki iki odak noktası ile f/1,5 ve f/16 ölçüldü.
- [Web](../../output/night/optics/web-pull.png) — Aynı netlik geçişi WebGPU’da sınandı.
- [Three.js](https://threejs.org/docs/pages/RenderPipeline.html) — WebGPU işlem hattında odak etkisi ayrıca kurulur.
- Önerilen deney — Odak noktasını öndeki camdan arkadaki modele taşı ve iki bölgenin keskinliğini ölç.

```ts
scene.camera({ position: [0, 0, 2.8], target: [0, 0, 0], fov: 39, focusDistance: 0.75, fStop: 1.5 })
```

#### U01/F23 · İkinci kamerayı dokuya çizmek — Eksik

- [Mac](../../ts/engine.ts) — İç yansıma kamerası var. Oyuna açık ikinci kamera hedefi yok.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/RenderTarget.html) — RenderTarget sonucu malzemede okunabilecek bir dokuya yönlendirir.
- Önerilen deney — Bir ekranda arkaya bakan ikinci kamera görüntüsünü göster.

### Doğa ve büyük dünya

#### U01/G03 · Tohumdan arazi üretmek — Kısmi

- [Mac](../../output/valley/README.md) — Vadi oyun açılmadan üretiliyor. 256 parça arasındaki ortak köşelerde yükseklik farkı sıfır.
- [Web](../../output/valley/tiles.tsv) — Aynı hazır arazi 37 karede Metal ile karşılaştırıldı. Yeni tohum için GLB yeniden üretilir.
- [Three.js](https://threejs.org/docs/pages/ImprovedNoise.html) — ImprovedNoise eklentisi gürültü sağlar. Yükseklikleri ve yüzey ağını uygulama üretir.
- Önerilen deney — Oyun açıkken iki farklı tohum dene. İlkine dönünce aynı kıyı çizgisini ve bitki konumlarını karşılaştır.

```ts
scene.model('assets/nature/valley.glb')
```

#### U01/G04 · Kıyıda yansımalı bir göl göstermek — Hazır

- [Mac](../../output/lake/README.md) — LumaLake işaretli Orman Gölü’nde kıyı, su altındaki taşlar ve ağaç yansımaları çizildi.
- [Web](../../output/lake/parity.tsv) — Su hizasına inen rotada 37 kare çifti karşılaştırıldı. Ortalama RGB farkı 0,0313/255.
- [Three.js](https://threejs.org/docs/pages/WaterMesh.html) — WaterMesh eklentisi WebGPURenderer ile düz, yansıtıcı su sağlar.
- Önerilen deney — Su hizasına yaklaşırken tek bir kıyı taşını izle. Taşın kuru kısmında kırılma veya uzama olmamalı.

```ts
scene.model('assets/nature/lakebed.glb')
```

#### U01/G05 · Gölde ve nehirde aynı anda su çizmek — Eksik

- [Mac](../../src/renderer.rs) — Çizici ikinci su yüzeyini reddeder. Göl ve nehir ayrı sahnelerde çalışır.
- [Web](../../output/water/summary.tsv) — WebGPU ölçümlerinde göl ve nehir ayrı turlarda açıldı. Tek yüzey sınırı burada da geçerli.
- [Three.js](https://threejs.org/docs/pages/WaterMesh.html) — Ayrı WaterMesh nesneleri kurulabilir. Nehrin göle bağlanmasını uygulama tasarlar.
- Önerilen deney — Tek sahnede nehir ağzı ile gölü aynı kadraja al. Birleşim çizgisinde yüzey yüksekliğini ve yansımayı izle.

#### U01/G06 · Bitki ve gölgeyi rüzgârla oynatmak — Hazır

- [Mac](../../output/wind-check.txt) — Tanınan çam, ot ve eğrelti modellerinin uçlarında ve gölgelerinde hareket ölçüldü.
- [Web](../../output/wind-check.txt) — Sabit gökte iki orman karesinin RGB farkı rüzgâr kapalıyken 0,00035, açıkken 10,36/255.
- [Three.js](https://threejs.org/docs/pages/NodeMaterial.html) — NodeMaterial.positionNode ile köşeler hareket ettirilebilir. Rüzgâr hesabını uygulama yazar.
- Önerilen deney — Aynı çamın dosya adını değiştir. Tanınmayan modelde dal ve gölge hareketinin sürüp sürmediğine bak.

```ts
scene.model('assets/nature/pine.glb')
```

#### U01/G08 · Yakındaki dünya ayrıntılarını yüklemek — Kısmi

- [Mac](../../output/streaming/README.md) — Vadide yalnız yüzey ayrıntıları bölgesel yüklenir. Yükseklikler ve yerleşim baştan hazırdır.
- [Web](../../output/streaming/summary.tsv) — İki turdaki 708 karede yakın bölgeler hazırdı. 92 yükleme ve 76 boşaltma kaydedildi.
- [Three.js](https://threejs.org/docs/pages/FileLoader.html) — FileLoader dosya getirir. Yakınlık, öncelik ve bellekten çıkarma kurallarını uygulama kurar.
- Önerilen deney — İki bölge arasında gidip gel. Bitki, taş ve arazi yüksekliklerinin de sınır geçişinde yüklenip bırakıldığını say.

```ts
scene.model('assets/nature/valley.glb')
```

#### U01/G09 · 100 km ötede küçük kamera hareketlerini korumak — Hazır

- [Mac](../../output/distance/README.md) — Vadi ve kamera birlikte taşındı. Merkezden ortalama RGB farkı 15 karede 0,0041/255.
- [Web](../../output/distance/valley.tsv) — Aynı 100 km deneyinde ortalama fark 0,0013/255. Tek kanalda 118’e varan yerel farklar kaldı.
- [Three.js](https://threejs.org/docs/pages/Object3D.html) — Object3D yerel konumu saklar. Kamera çevresinde koordinatları yeniden merkezlemeyi uygulama yönetir.
- Önerilen deney — Kamerayla birlikte araziyi de taşı. Kıyıda 0,5 mm adımlarla ilerlerken aynı kenarı merkez görüntüsüyle karşılaştır.

```ts
scene.model('assets/nature/valley.glb', { position: [60000, 0, -80000] })
scene.camera({ position: [60000, 9.5, -79970], target: [60000, 8.65, -79992], fov: 52 })
```

#### U01/F24 · Aynı modeli toplu çizmek — Hazır

- [Mac](../../src/renderer.rs) — Aynı geometriyi kullanan nesneler gruplanıyor.
- [Web](../../output/tree-batches.md) — Orman ve gölde gruplama öncesi ve sonrası 37’şer kare ölçüldü.
- [Three.js](https://threejs.org/docs/pages/InstancedMesh.html) — InstancedMesh aynı geometri ve malzemeyi farklı dönüşümlerle çizer.
- Önerilen deney — Bin çamdan yalnız onunu taşı. Ekrandaki sonuçla çizim sayısını denetle.

```ts
for (let i=0; i<8; i++) scene.model('assets/nature/pine.glb', { position: [i, 0, 0] })
```

#### U01/F25 · Modele göre ayrıntı düzeyi belirlemek — Kısmi

- [Mac](../../output/static-lod/README.md) — Sabit modeller ve bitkiler için otomatik seçim var.
- [Web](../../output/static-lod/README.md) — Aynı örnekler ölçüldü. TS özel LOD zinciri almıyor.
- [Three.js](https://threejs.org/docs/pages/LOD.html) — LOD farklı mesafelere farklı nesneler ekler.
- Önerilen deney — Üç elle hazırlanmış model arasında yaklaşma ve uzaklaşma geçişini sına.

```ts
scene.model('assets/nature/stone.glb')
```

### Hareket ve fizik

#### U01/K02 · Yürüme ve koşma hızını yönetmek — Kısmi

- [Mac](../../src/physics/character.rs) — Çam Geçidi’nde hızlanma ve frenleme var. Üst hız 1,65 m/sn. Koşma seçeneği yok.
- [Web](../../ts/engine.ts) — Konum ve yön yazılabiliyor. Dinamik gövdede set hızı sıfırlıyor.
- [Three.js](https://threejs.org/docs/pages/Object3D.html) — Object3D.translateZ yerel yönde taşır. Hız ve süreyi oyun belirler.
- Önerilen deney — Aynı rotayı 30 ve 60 kare/sn hızlarında yürü, koş ve dur. Geçen süreyi ve son konumu karşılaştır.

```ts
const bird = scene.model('assets/animation/crane.glb')
let x = 0
scene.onUpdate(({ dt, time }) => {
  x += dt * (time < 2 ? 1 : 3)
  bird.set({ position: [x, 1, 0] })
})
```

#### U01/K03 · Dinamik cismi sabit bir engelle çarpıştırmak — Hazır

- [Mac](../../output/physics/workshop/README.md) — Fizik Atölyesi’nde 19 hareketli gövde, sabit zemin ve basamak sınandı.
- [Web](../../output/physics/workshop/summary.tsv) — WebGPU’da aynı fizik sahnesi merkezde ve 100 km ötede karşılaştırıldı.
- [Three.js](https://threejs.org/docs/pages/RapierPhysics.html) — RapierPhysics eklentisi harici Rapier motorunu kullanır.
- Önerilen deney — Bir küreyi sabit kutuya düşür. İki platformda ilk teması ve durduğu yüksekliği karşılaştır.

```ts
scene.box({ position: [0, 1, 2], size: [4, 2, 1], body: 'fixed' })
scene.sphere({ position: [0, 3, 0], body: 'dynamic' })
```

#### U01/K04 · Yerleşik karakteri duvarda durdurmak — Hazır

- [Mac](../../output/character/README.md) — Çam Geçidi’nde karakter sabit kaidede duruyor ve kenarı boyunca kayıyor. Merkezde ve 100 km ötede temas payı 2 mm ölçüldü.
- [Web](../../output/character/motion.tsv) — Aynı yürüyüş kaydında basamakları çıkma, kaidede durma ve yanından geçme için 15 kare çifti karşılaştırıldı.
- [Three.js](https://threejs.org/docs/pages/Octree.html) — Octree ve Capsule eklentileri teması bulur. Hareketi oyun düzeltir.
- Önerilen deney — Duvara önce dik, sonra çapraz yürü. Karakter duvarı geçmeden durmalı ve yan yönde kayabilmeli.

```ts
scene.ground({ body: 'fixed' })
scene.box({ position: [0, 1, -3], size: [4, 2, 0.5], body: 'fixed' })
scene.character({ position: [0, 0, 0] })
```

#### U01/K05 · İskeletli glTF klibini oynatmak — Hazır

- [Mac](../../output/animation/README.md) — İki turna aynı GLB’yi farklı hızlarda oynattı. Metal’de 23.912 köşe denetlendi.
- [Web](../../output/animation/summary.tsv) — Oynayan ve duraklatılmış klipler WebGPU’da merkezde ve 100 km ötede ölçüldü.
- [Three.js](https://threejs.org/docs/pages/AnimationMixer.html) — GLTFLoader eklentisi iskeletli modeli yükler. AnimationMixer klibi oynatır.
- Önerilen deney — İki bacaklı bir modelde döngü başı, ortası ve sonunda diz ve ayak pozlarını karşılaştır.

```ts
const lead = scene.model('assets/animation/crane.glb', { animation: { clip: 'Flight' } })
```

#### U01/K06 · Klipler arasında yumuşak geçiş yapmak — Hazır

- [Mac](../../output/transitions/README.md) — Kanat çırpma ile süzülme arasında geçiş yarıda tersine çevrildi.
- [Web](../../output/transitions/summary.tsv) — Yumuşak ve anlık geçişler iki uzaklıkta yöntem başına 27 karede karşılaştırıldı.
- [Three.js](https://threejs.org/docs/pages/AnimationAction.html) — AnimationAction.crossFadeTo iki klibin ağırlıklarını değiştirir.
- Önerilen deney — Duruştan yürüyüşe geçerken geri dön. Ayak konumunun tek karede sıçramadığını denetle.

```ts
const lead = scene.model('assets/animation/crane.glb', { animation: { clip: 'Flight' } })
lead.play('Glide', { fade: 0.35 })
```

#### U01/K07 · Hıza göre otomatik klip seçmek — Kısmi

- [Mac](../../src/skin/playback.rs) — Yerleşik karakter gerçek hızına göre yürüyüş ve duruş kliplerini karıştırıyor. Özel iskeletlerde bu geçişi oyun kodu yönetiyor.
- [Web](../../output/character/motion.tsv) — Kaidede duruş ve ardından yeniden yürüyüş iki platformda aynı kayıtla sınandı.
- [Three.js](https://threejs.org/docs/pages/AnimationMixer.html) — AnimationMixer klipleri yönetir. Durum koşullarını oyun kurar.
- Önerilen deney — İleri tuşu basılıyken duvara dayan. Gerçek hız sıfırlandığında duruşa geç, engel kalkınca yürümeye dön.

```ts
scene.ground({ body: 'fixed' })
scene.character()
```

#### U01/F26 · Yüz ifadeleri için şekil anahtarları — Eksik

- [Mac](../../ts/engine.ts) — İskelet pozları destekleniyor. Morf hedef ağırlıkları oyun koduna açık değil.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/Mesh.html) — Mesh üzerindeki morphTargetInfluences ile ağırlıklar değiştirilebilir.
- Önerilen deney — Gülümseme ve göz kırpmayı aynı yüzde bağımsız oynat.

#### U01/F27 · Klipleri vücut bölgelerine göre katmanlamak — Eksik

- [Mac](../../ts/engine.ts) — play hedef klibe geçer. Üst ve alt gövdeyi ayrı karıştırma kontrolü yok.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/AnimationMixer.html) — AnimationMixer birden çok eylemi yönetir. Bölge ayrımı için izleri oyun ayırır.
- Önerilen deney — Bacaklar yürürken yalnız kolun selam vermesini sağla.

### Ses ve dağıtım

#### U01/K09 · Ayak yere bastığında ses çalmak — Kısmi

- [Mac](../../output/trail/README.md) — Kıyı Nöbeti fizik mesafesini ve zemin temasını kullanıyor. İki ortam sesiyle bir adım birlikte çaldı. Klipten ayak olayı gelmiyor.
- [Web](../../scripts/trail/browser.mjs) — Korkuluğa dayanırken adım ve mesafe sabit. Koşu ve ayrı ayak temasları ölçülmedi.
- [Three.js](https://threejs.org/docs/pages/PositionalAudio.html) — PositionalAudio nesneyi izler. Ayak temasının zamanını oyun belirler.
- Önerilen deney — Yürüyüşten koşuya geç. Her ayak temasında tek ses geldiğini ve durunca adımların kesildiğini doğrula.

```ts
const hero = scene.character()
let last = 0
scene.onUpdate(() => {
  const step = Math.floor(hero.distance / 0.8)
  if (hero.grounded && step > last) scene.sound('step.wav')
  last = step
})
```

#### U01/G10 · Yol boyunca su ve rüzgâr sesi çalmak — Hazır

- [Mac](../../output/sound/lifecycle/README.md) — Turna Göleti’nde su ve rüzgâr ayrı döngüler. Çıkış yeniden açılınca ikisi de kaldığı yerden sürdü.
- [Web](../../output/sound/lifecycle/live.json) — Gölette 5 saniyede 117 ses tamponu zamanında geldi. Bölgesel vadi turuyla birlikte ölçülmedi.
- [Three.js](https://threejs.org/docs/pages/Audio.html) — Audio ve setLoop ile konumdan bağımsız ortam sesleri yinelenir.
- Önerilen deney — Dağ Vadisi turuna iki döngüyü ekle. Kıyıdan ormana geçerken bölge indirmeleri, kare süresi ve ses boşluklarını aynı anda kaydet.

```ts
scene.sound('water.wav', { loop: true })
scene.sound('wind.wav', { loop: true })
```

#### U01/F28 · Tek sesi durdurmak ve kısmak — Kısmi

- [Mac](../../ts/engine.ts) — Sahne duraklatması var. sound çağrısı tekil kontrol döndürmüyor.
- [Web](../../output/sound/lifecycle/web.json) — Sekme ve sahne geçişi sınandı. Tekil ses seviyesi ayarı yok.
- [Three.js](https://threejs.org/docs/pages/Audio.html) — Audio ses düzeyi ve oynatmayı yönetir.
- Önerilen deney — Yalnız suyu kıs. Rüzgâr ve klip saatinin değişmediğini kontrol et.

```ts
scene.sound('water.wav', { loop: true })
```

#### U01/F29 · Aynı oyunu iki hedefte çalıştırmak — Hazır

- [Mac](../../output/capabilities/build.txt) — Mac, JavaScriptCore ve Metal ile aynı oyun paketini çalıştırır.
- [Web](../../output/capabilities/frames.tsv) — Chrome WebGPU’da altı sahnenin aynı paketten görüntüsü var.
- [Three.js](https://threejs.org/docs/pages/WebGPURenderer.html) — Three.js WebGPURenderer tarayıcıdaki karşılıktır. Ayrı bir native Metal oyuncusu bu kıyasın dışında.
- Önerilen deney — İki hedefte aynı girdi sırasını oynat. Oyun paketinin ve sahne sonucunun eşleştiğini doğrula.

```ts
scene.sun()
```

#### U01/F30 · WebGPU olmayan tarayıcıda çalışmak — Eksik

- [Mac](../../src/main.rs) — Native Metal uygulaması tarayıcı gerektirmez. Bu ölçüt yalnız web için geçerli.
- [Web](../../web/app.js) — WebGPU yoksa oyun başlatılamıyor. WebGL yedek yolu yok.
- [Three.js](https://threejs.org/docs/pages/WebGPURenderer.html) — WebGPURenderer WebGL 2 arka ucuna geçebilir.
- Önerilen deney — WebGPU kapalı bir tarayıcıda başlangıcı sına. Bu ayrı bir platform kararı gerektirir.

#### U01/F31 · XR oturumuna bağlanmak — Eksik

- [Mac](../../ts/engine.ts) — Ortak oyun sözleşmesinde göz başına kamera ve XR oturum yönetimi yok.
- [Web](../../ts/engine.ts) — Web oyunu da aynı TS sözleşmesiyle sınırlı.
- [Three.js](https://threejs.org/docs/pages/WebXRManager.html) — WebXRManager, WebGLRenderer ile WebXR oturumunu yönetir.
- Önerilen deney — Destekli bir cihazda iki göz kameralarını ve oturumdan çıkışı doğrula.
