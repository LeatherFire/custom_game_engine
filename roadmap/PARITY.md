# U01 · Luma ve Three.js ile neler yapılabiliyor?

15 Aralık 2026 · [Etkileşimli rapor](../output/capabilities/index.html) · [58 satır ve kanıtları](../output/capabilities/README.md) · [Yol haritası](../ROADMAP.md)

Önce **A** ile üç kullanım örneğini inceledik. Ardından **B** ile bu adımları daha geniş bir kataloğa yerleştirdik. Luma’da bir ürünü göstermek ve sinematik doğa sahnesi kurmak mümkün. En çok tekrarlanan engel, oyuncunun yapmak istediği şeyi oyun koduna iletmek.

## U02 · Ortak giriş için TypeScript kararı

**Yön A → B → C.** Önce ortak giriş, sonra U03 parça seçimi ve U04 karakter hareketi. Oyun arayüzü henüz seçilmedi. [V2 değerlendirmesi](V2.md) grafik ve ajan deneylerini ayrı takip ediyor.

| TS seçeneği | Varsayımsal kullanım | Etki |
|---|---|---|
| **A1 · Mevcut kare girdisini genişlet** | `input.move`, `input.pointer`, `input.clicked` | Önerim bu. Her kare tek okuma, mevcut kamera alanları korunur. İki kare arasındaki kısa tıklamayı kaybetmemek gerekir. |
| A2 · Adlandırılmış eylemler | `input.action('move')`, `input.pressed('select')` | Tuş atama ve oyun kumandası için esnek. Önce eylem tanımı, ad denetimi ve eşleme gerekir. |

İki seçenek de öneridir. Onay gelmeden TS koduna ekleme. Seçim, sürükleme, çapraz hareket, odak kaybı, editör paneli ve eski kısayolları aynı giriş dizisiyle iki platformda denetle.

### İncelenen yönler

Ortak giriş üç kullanıma da yarar. Şu anda [Mac](../src/main.rs) ve [tarayıcı](../web/app.js) W ile rüzgârı değiştiriyor, A ve D ile sahne açıyor. [Oyun koduna](../ts/engine.ts) kamera hareketi, yakınlaştırma ve tek yön ekseni ulaşıyor. Oyunun hangi noktaya tıklandığını veya hangi iki yöne aynı anda gidildiğini öğrenmesi gerekiyor.

| Seçenek | İlk somut sonuç | Neyi ayrı tutuyoruz? |
|---|---|---|
| **A · Ortak fare ve klavye girişi** | Aynı TS sahnesinde tıklama ile sürükleme ayrılır. W + D ile çapraz hareket ederken kamera döner. Odağı kaybedince tuş takılı kalmaz. | Nesne seçimi ve karakter çarpışması sonra gelir. Mevcut kamera, panel ve eski sahne kısayolları korunmalı. |
| B · Ürünün parçalarını seçmek ve boyamak | Otomobilin yalnız kaputu mavi olur. Kapı ve aynı modelin ikinci örneği değişmez. | Tıklama konumu gerekir. Model parçaları birleştirilirken kimliklerini korumanın çizim maliyeti ölçülmeli. |
| C · Yürüyen karakter | Oyuncu bir duvarda durur, çapraz yürürken duvar boyunca kayar. Merkezde ve 100 km ötede aynı test yapılır. | Mevcut Rapier gövdelerinin yanında karakter hareketi ve kamerayı ele almak gerekir. Otomatik klip seçimi N03 ayrı bir karar. |

A için mevcut giriş yolunu ve kare başına tek komut paketini genişletmeyi öneriyorum. İkinci bir olay sistemi yeni yönlendirme kuralları gerektirir. B için malzeme gruplarına parça bilgisi eklemeyi, her parçayı baştan ayrı çizmekle karşılaştırmak gerekir. C için önce mevcut Rapier altyapısı değerlendirilmeli. Yön seçildikten sonra TypeScript seçeneklerini sun ve uygulamadan önce onay al. U01 oyun kodunu, çizimi veya editörü değiştirmez.

## A · Üç kullanım örneği

| Amaç | Hazır | Kısmi | Eksik | İlk açık |
|---|---:|---:|---:|---|
| [Ürün görüntüleyici](parity/product.mjs) | 3 | 2 | 3 | Ürünü açıp etrafında dönebiliyoruz. Model içindeki parçayı hedefleyemiyoruz. |
| [Oynanabilir karakter](parity/character.mjs) | 3 | 4 | 2 | Klipler ve basit cisimlerde çarpışma ayrı ayrı çalışıyor. Oyuncunun duvara dayanıp duracağı bir denetleyici yok. |
| [Doğa gezintisi](parity/nature.mjs) | 6 | 2 | 2 | Kamera rotası, su, bitki, sis ve ses var. Serbest yürüyüş yok. Göl ve nehir ayrı sahneler gerektiriyor. |
| **27 adım** | **12** | **8** | **7** | Her adım bir kez sayıldı. |

### Ürün · Boyayı hangi parça paylaşıyor?

[Otomobilde](../game/car.ts) kaput ve sol kapı aynı boyayı kullanıyor. [Three.js deneyi](../scripts/probe-product.mjs) Chrome’da aynı GLB’yi [GLTFLoader](https://threejs.org/docs/pages/GLTFLoader.html) ile açtı. Aynı kamera ve 1920 × 1080 alanında kaputa isabet eden bir piksel bulup Playwright ile tıkladı. [Raycaster](https://threejs.org/docs/pages/Raycaster.html) en yakın kesişimde `BodyHood` parçasını buldu. Yalnız onun malzemesini kopyaladık.

[Deney kaydında](../output/capabilities/product.json) (543, 709) noktasında kaputun rengi `#970a05` değerinden `#005fb8` değerine geçti. Kapının rengi `#970a05` kaldı. Deney tarayıcıdaki Three.js nesnelerini denetledi. Yeni boya ile görüntü çizilmedi. Luma’da [yükleyici](../src/mesh.rs) uyumlu parçaları malzemeye göre birleştiriyor. Oyun modelin bütününü taşıyabiliyor. Tek parçaya erişim, işaretle seçim ve ayrı boya hâlâ eksik. [Three.js seçim örneği](https://threejs.org/examples/webgl_interactive_cubes.html) bu etkileşimi incelemek için yararlı.

### Karakter · Hangi parçalar gerçekten çalışıyor?

[Fizik Atölyesi](../output/physics/workshop/README.md) kutu, küre ve engelleri doğruluyor. [Turna Göleti](../output/transitions/README.md) iki klip arasındaki geçişi, [ses deneyi](../output/sound/README.md) kanat sesinin klibi izlemesini doğruluyor. Ayak teması, karakterin duvar boyunca kayması ve kamera ile duvar arasındaki çakışma bu deneylerle doğrulanmadı. Three.js tarafında [hareket ve çarpışma](https://threejs.org/examples/games_fps.html) ile [iskeletli kliplerin karışımı](https://threejs.org/examples/webgl_animation_skinning_blending.html) ayrı örnekler. Oynanabilir bir karakter için uygulamanın bu parçaları birleştirmesi gerekiyor.

### Gezinti · Aynı sahnede neler var?

[Orman Gölü](../output/water/README.md) su, gökyüzü, bitkiler ve kamera efektlerini birlikte çalıştırıyor. [Vadide](../output/streaming/README.md) yakın yüzey ayrıntıları bölgesel yükleniyor. [Gölette](../output/sound/lifecycle/README.md) su ve rüzgâr sesi birlikte çalıyor. Tek bir kesintisiz yürüyüşte tüm bunlar henüz ölçülmedi. Three.js’in [WebGPU okyanus örneği](https://threejs.org/examples/webgpu_ocean.html) hareketli su ve gökyüzü yansımasını gösteriyor. Nehir ve gölün doğal birleşimi ayrıca tasarlanmalı.

## B · Yedi başlıkta 58 özellik

[Katalog](parity/catalog.mjs) 27 adımı birer kez kullanıyor ve 31 özellik ekliyor. **23 hazır, 13 kısmi, 22 eksik.** Sahne ve geometri, dosya ve malzeme, kamera ve etkileşim, ışık ve görüntü, doğa ve büyük dünya, hareket ve fizik, ses ve dağıtım incelendi. Senaryolar dışında üst nesneye bağlama, özel geometri, hareketli doku, yerel ışık, morf hedefleri ve tekil ses denetimi gibi açıklar da var.

- Hazır, açıklanan koşullarda bugün yapılabilen bir işi gösterir. Kısmi, örneğin yalnız özel sahnede yapılabilen veya oyun koduna tamamı açılmamış bir işi gösterir. Eksik, hedeflenen işlemin şu anki arayüzle doğrudan yapılamadığı anlamına gelir.
- Her kayıt Mac ve web kanıtlarını, Three.js karşılığını, varsa mevcut TS kullanımını ve önerilen bir sonraki deneyi gösterir. Kod incelemesi ve önceki ölçümler de kanıttır. 58 ayrı canlı deney yapılmadı. Three.js sütununda çekirdek, eklenti ve uygulamanın yazacağı bölüm ayırt edildi.
- Bu seçki tüm Three.js kapsamının yüzdesini veya kalan geliştirme süresini ölçmez. U01/P01 gibi kimlikler yalnız katalogda geçerli. Yol haritasında U01 tek bir teslimattır.
- [Kilitli sürüm](../package-lock.json) Three.js 0.187.0, MIT lisanslı geliştirme bağımlılığı. Rapor her başvurunun sınıf dosyasını yerel r187 paketinde arar. Resmî belge ve örnek bağlantıları zamanla değişebilir. Oyuncuya Three.js eklenmedi.
- [Car Concept](../assets/car/LICENSE.md) · Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma boya, malzeme ve UV’leri uyarladı, dokuları yeniden paketledi ve logoları kaldırdı. [Doğa ve diğer varlıklar](../assets/LICENSE.md) · [Turna](../assets/animation/README.md).

## Ölçüm sınırı ve tekrarlama

[Altı sahne](../output/capabilities/frames.tsv) aynı [oyun paketiyle](../output/capabilities/build.txt) Apple M3 Pro üzerinde Metal ve Chrome WebGPU’da 1920 × 1080 çizildi. Her sahne için 32. kareyi karşılaştırdık. Ortalama mutlak RGB farkları 0,0195–0,0387 / 255 arasında. Turna Göleti’nde dört pikselde fark 32’yi aştı, en büyük fark 83 oldu. Bu sabit kareler hareketi, ses zamanlamasını, FPS’yi veya başka bir motora görsel üstünlüğü ölçmüyor. D03 ve D06 kullanıcının isteğiyle ertelendi.

Aynı derleme ve oyun paketiyle ikinci turu aldık. [İkinci Metal ve WebGPU karşılaştırmasında](../output/capabilities/frames-repeat.tsv) en büyük kanal farkları ve 32’yi geçen piksel sayıları ilk turla aynı. [Her platformun kendi iki turu](../output/capabilities/repeat.tsv) arasında en büyük ortalama fark 0,001153 / 255 ve en büyük tek kanal farkı 4 / 255. Tüm kareler birebir eşleşmedi. Farkların nedeni ayrıştırılmadı. Three.js deneyi iki turda aynı JSON kaydını verdi.

Raporu görüntülemek için Git LFS görüntülerini içeren çalışma dizininde [index.html](../output/capabilities/index.html) dosyasını aç. Sunucu gerekmez. Yerel kanıtlar çevrimdışı kullanılabilir. Three.js belgeleri ve dış kaynaklar internet gerektirir.

```sh
npm run parity
npm run check
npm test
```

`npm run parity` iki rapor dosyasını üretir. [Denetim](../scripts/parity.mjs) kimlikleri, kanıt dosyalarını, örneklerin tiplerini, ilk TS komut paketlerini ve görüntü özetlerini sınar. 34 örnek bağımsız kurulur. GPU veya ses sistemi bu kısa örneklerin parçası değildir.

Yeni ölçüm için [Mac ve web araçlarını](../README.md#doğrulama) hazırla. Aşağıdaki komutlar önce ayrı bir klasöre yazar. Sonuçları gözden geçirmeden kayıtlı ölçümlerin üstüne yazma.

```sh
npm run build
cargo build --locked --release --bin luma-engine --example distance_check
cargo build --locked --release --target wasm32-unknown-unknown --lib
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
node scripts/capture-parity.mjs .tools/u01/review
node scripts/probe-product.mjs .tools/u01/review/product.json
node scripts/parity.mjs --check --images
```

İkinci bir turu farklı bir klasöre al. İki turdaki aynı sahne ve platforma ait PNG’leri ayrı iki boş dizinde `031.png` adıyla tutup `target/release/examples/distance_check --compare ilk ikinci` ile karşılaştırabilirsin.

Son komut depodaki görüntülerin gerçek PNG dosyaları olmasını zorunlu tutar. Genel kontrollerde Git LFS işaretçileri de kabul edilir. Yeni ölçümü [kayıtlı görüntü farkları](../output/capabilities/frames.tsv) ve [ürün deneyi](../output/capabilities/product.json) ile karşılaştır. Chrome ve Playwright CLI kullanılır. `wasm-bindgen` PATH üzerindeyse son derleme komutunda o yolu kullan.

[Deniz C](SEA.md), [okyanus C](OCEAN.md), [animasyon C](ANIMATION.md) ve [ses kontrolü B](SOUND.md) ileride ayrı değerlendirilecek.
