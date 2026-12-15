# Luma yol haritası · v2

[V2 değerlendirmesi](roadmap/V2.md) · [Ölçümler](output/v2/README.md) · [Etkileşimli iş ağacı](roadmap/index.html) · [Çalışma kararları](AGENTS.md) · [Teknik notlar](ARCHITECTURE.md)

Küp, küre, zemin ve güneş ilk karede sinematik görünsün. Kaliteli bir glTF modeli ek ayar istemesin. Aynı sade TypeScript kodunu önce Mac’te, sonra tarayıcıda çalıştır. İnsanlar ve ajanlar değişiklikleri kolayca yapıp doğrulayabilsin.

**2/4 başarı ölçütü doğrulandı. 72/104 iş tamamlandı.** 2026-12-15

MVP **30/34** · Destekleyici işler **20/20** · MVP sonrası **21/27** · V2 araştırma ve geliştirme **1/23**

Sayılar kayıtlı sonuçları gösterir. İş yükleri farklıdır. Kapsam büyüdükçe toplam değişir. Bir test koşusu ayrı bir iş sayılmaz.

V2 başlangıcındaki durum için [UE5 örneklemini ve 5.400 kareyi](output/v2/README.md) incele. Öneriler yapılacak iş sayısına dahildir. Ürün başarısı ayrı ölçülür.

## Sıradaki iş

Onay bekliyor · U04 · C · Çarpışmalı karakter ve takip. Hareket için A onaylandı. Çam Geçidi, kinematik kapsül ve takip kamerası Boşluk ile iki hedefte çalışıyor. Oyun API’si için A1 tek çağrı veya A2 ayrı kamera kararını bekle. Seçimi örneğe bağla, hatalı kullanımı ve sıcak yenilemeyi sına. U08 dinamik gövde ayrıca değerlendirilecek.

[U04 · C · Çarpışmalı karakter ve takip](roadmap/PARITY.md)

**Sonraya bırakılan doğrulamalar**

- D03 · UE5’ten 1920 × 1080 PNG, sürüm ve çekim ayarları
- D06 · Apple M1 MacBook’tan Luma.html veya olcum.tsv, örnek kontrol komutu npm run bench:review -- Luma.html

**İleride tekrar görüşülecek seçenekler**

- [W08 · Deniz C · Kıvrılıp devrilen dalgalar](roadmap/SEA.md)
- [W09 · Okyanus C · Yerel dalga etkileşimi](roadmap/OCEAN.md)
- [N03 · Animasyon C · Durum makinesi](roadmap/ANIMATION.md)
- [U06 · Giriş A2 · Adlandırılmış eylemler](roadmap/PARITY.md)
- [U07 · Seçim B · GPU ile parça kimliği](roadmap/PARITY.md)
- [U08 · Karakter B · Dinamik gövde](roadmap/PHYSICS.md)

## Dört başarı ölçütü

- **Doğrulandı** · Aynı TS oyunu Mac ve web’de (C02, C03, C04, C05). Ortak oyun paketi ve dört sahnede 148 eşlenmiş sabit ve hareketli kare çifti.
- **Kısmen** · Ayarsız görüntü Three.js’i aşsın, UE5’e yaklaşsın (T01, D01, D02, D03, D04). Three.js karşılaştırması varsayılan WebGL ve elle aydınlatılmış sürümü kapsıyor.
- **Doğrulandı** · Bir glTF modeli aynı kalite hattında (M01, M02, M03). Değiştirilmemiş fener örneği. Statik glTF alt kümesi sınandı.
- **Doğrulanmadı** · M1 MacBook’ta 1080p ve 60 FPS (D06, D07). M3 Pro ölçümü ayrı tutulur. Yoğun ormanda M1 için 60 FPS sözü vermek erken.

## Yeni sohbette devam

> Luma projesinde devam edelim. AGENTS.md ve ROADMAP.md dosyalarını oku, git durumunu ve npm run roadmap:next çıktısını kontrol et. Eski bir devam metniyle güncel kayıt çelişirse güncel sırayı izle. Onay bekliyor · U04 · C · Çarpışmalı karakter ve takip. Hareket için A onaylandı. Çam Geçidi, kinematik kapsül ve takip kamerası Boşluk ile iki hedefte çalışıyor. Oyun API’si için A1 tek çağrı veya A2 ayrı kamera kararını bekle. Seçimi örneğe bağla, hatalı kullanımı ve sıcak yenilemeyi sına. U08 dinamik gövde ayrıca değerlendirilecek. Kullanıcı D03 (Eşleşen UE5 referans karesi) ve D06 (M1 MacBook temel ölçümü) işlerini erteledi. Yeni kanıt veya yönlendirme gelene kadar bu işleri açık tut ve sıradaki işe devam et. İleride tekrar görüşülecek seçenekler W08 (Deniz C · Kıvrılıp devrilen dalgalar), W09 (Okyanus C · Yerel dalga etkileşimi), N03 (Animasyon C · Durum makinesi), U06 (Giriş A2 · Adlandırılmış eylemler), U07 (Seçim B · GPU ile parça kimliği), U08 (Karakter B · Dinamik gövde). Bunları yeni onayla ele al. V2 için roadmap/V2.md dosyasını oku. Öneriler uygulama onayı değildir. Kaliteyi koru. Kapsam, mimari, ana kütüphane, TS API, GI veya gölge tekniği değişirse önce seçenek sun ve onayımı bekle. Test sonuçlarını ve sıradaki adımı yol haritasına işle.

Aynı proje klasörünü aç. Bu dosya [plan.mjs](roadmap/plan.mjs) üzerinden üretilir. Düzenlemelerden sonra `npm run roadmap` ve `npm run check` çalıştır.

## İş ağacı

```mermaid
flowchart LR
  Luma --> mvp["MVP · 30/34"]
  mvp --> CORE["Motor ve platformlar · 5/5"]
  mvp --> TS["İnsan ve ajan için TypeScript · 5/5"]
  mvp --> LIGHT["Gökyüzü, ışık ve gölgeler · 7/7"]
  mvp --> LENS["Kamera ve görüntü kararlılığı · 5/5"]
  mvp --> PBR["Malzemeler ve modeller · 5/5"]
  mvp --> PROOF["Görsel kabul ve 60 FPS · 3/7"]
  Luma --> support["Destekleyici işler · 20/20"]
  support --> FOREST["Bitkiler ve uzak sahne · 9/9"]
  support --> PERF["Hız ve kalite kontrolleri · 11/11"]
  Luma --> future["MVP sonrası · 21/27"]
  future --> UI["Arayüz ve sahne araçları · 1/3"]
  future --> WATER["Özel su sistemi · 7/9"]
  WATER --> LAND["Prosedürel arazi · 2/2"]
  LAND --> WORLD["Büyük sahne ve açık dünya · 3/3"]
  WORLD --> PHYS["Fizik · 2/2"]
  PHYS --> ANIM["Animasyon · 2/3"]
  ANIM --> SOUND["Ses · 2/2"]
  SOUND --> PARITY["Uzun vadeli Three.js kapsamı · 2/3"]
  Luma --> v2["V2 araştırma ve geliştirme · 1/23"]
  v2 --> VQUALITY["İlk kare ve hareket kalitesi · 0/5"]
  v2 --> VBUDGET["Sabit kalitede kare bütçesi · 0/5"]
  v2 --> VAGENT["İnsanlar ve yapay zekâ ajanları · 0/5"]
  v2 --> VPRODUCT["Oyun ve proje üretimi · 1/8"]
```

MVP sonrası oklar görüşme sırasını gösterir. Teknik bağımlılıklar ilgili işte belirtilir.

## MVP

### Motor ve platformlar · 5/5

- [x] **C01 Ortak Rust ve wgpu çekirdeği** · Metal ve WebGPU aynı çizim hattını ve WGSL kaynaklarını kullanır. [Cargo.toml](Cargo.toml) · [lib.rs](src/lib.rs) · [renderer.rs](src/renderer.rs)
- [x] **C02 Apple Silicon üzerinde yerel uygulama** · Metal penceresi, kamera girişi ve kendi varlıklarını taşıyan imzalı Mac paketi oluşturulur. [main.rs](src/main.rs) · [package-macos.mjs](scripts/package-macos.mjs)
- [x] **C03 Tarayıcıda WebGPU ve WASM** · Aynı sahne tarayıcıda açılır, yeniden boyutlandırma ve varlık yükleme çalışır. [web.rs](src/web.rs) · [app.js](web/app.js) · [web.png](output/playwright/web.png)
- [x] **C04 Aynı TS paketini iki ortamda çalıştırma** · Mac’te JavaScriptCore ve web’de JS aynı paketle aynı sahne dizisini çalıştırır. [bundle.mjs](scripts/bundle.mjs) · [script.rs](src/script.rs) · [host.js](ts/host.js) · [entry.ts](ts/entry.ts)
- [x] **C05 Platformlar arası sabit kare kontrolü** · 13 eşlenmiş 1080p çiftin RGB farkları kaydedilir. Bu kayıt hareketi ve tarayıcı hızını kapsamaz. [parity.txt](output/parity.txt) · [README.md](reference/README.md)

### İnsan ve ajan için TypeScript · 5/5

- [x] **T01 Dört çağrıyla temel sahne** · Zemin, güneş, kutu ve küre için çizim hattı ayarı gerekmiyor. [main.ts](game/main.ts) · [engine.ts](ts/engine.ts)
- [x] **T02 Tipler ve girdi doğrulama** · Hatalı dönüşüm ve renk gibi geçersiz değerler Rust’a gönderilmeden reddedilir. [engine.ts](ts/engine.ts) · [engine.test.mjs](ts/engine.test.mjs)
- [x] **T03 Tek paketle nesne güncelleme** · Yalnız değişen nesneler bir Float32Array içinde aktarılır. Boş kare ile ekleme, güncelleme ve silme sınanır. [engine.test.mjs](ts/engine.test.mjs) · [scene.rs](src/scene.rs)
- [x] **T04 Durumu koruyan sıcak yenileme** · Geliştirmede başarılı değişiklik JSON durumunu korur. Bozuk modül önceki oyunu devre dışı bırakmaz. [script.rs](src/script.rs) · [host.js](ts/host.js) · [engine.test.mjs](ts/engine.test.mjs)
- [x] **T05 Model ve oyun döngüsü örnekleri** · Sahne kodu bir model yükler, kamera ve güncelleme işlevleri tipli arayüzde bulunur. [car.ts](game/car.ts) · [engine.ts](ts/engine.ts) · [README.md](README.md)

### Gökyüzü, ışık ve gölgeler · 7/7

- [x] **L01 Güneş yönüne bağlı atmosfer** · Aynı teras gündüz ve gün batımında farklı ışık ve gökyüzü üretir. [sky.wgsl](src/shaders/sky.wgsl) · [sky.ts](game/sky.ts) · [sky-check.txt](output/sky-check.txt)
- [x] **L02 Hareketli hacimsel bulutlar** · Gökyüzü ve yansımalar bulut aydınlatmasını paylaşır. Zaman seçimi iki platformda sınanır. [clouds.rs](src/clouds.rs) · [sky-parity.txt](output/sky-parity.txt)
- [x] **L03 Hibrit dolaylı ışık** · D seçimi olan DDGI ve SSGI ile kadraj dışındaki duvarın rengi görünür yüzeye yansır. Engel koyunca etki azalır. [probes.rs](src/probes.rs) · [indirect.wgsl](src/screen/indirect.wgsl) · [gi-check.txt](output/gi-check.txt)
- [x] **L04 Ortam kapanması ve temas** · Yakın engeller yüzey birleşimlerinde gölgeleme üretir. İnce duvarın diğer yüzü kontrol edilir. [indirect.wgsl](src/screen/indirect.wgsl) · [contact-check.txt](output/contact-check.txt) · [wall-check.txt](output/wall-check.txt)
- [x] **L05 Yumuşak güneş gölgeleri** · Yakın, orta ve uzak gölge haritaları farklı derinliklerde örneklenir. Hareketli güneş testi çalışır. [lighting.wgsl](src/shaders/lighting.wgsl) · [shadow-work.txt](output/shadow-work.txt)
- [x] **L06 Ekran içi ve kadraj dışı yansımalar** · SSR, yerel küp haritası ve çevre ışığı birlikte çalışır. Krom sahnesinde kadraj dışı renk görülür. [reflections.rs](src/reflections.rs) · [reflection-check.txt](output/reflection-check.txt)
- [x] **L07 Hacimsel sis ve ışık huzmeleri** · Işık galerisindeki huzmeler Metal ve WebGPU kayıtlarında ölçülür. Geniş zeminin ufku, yakın kenarlar ve 150 m uzaktaki siluet ayrıca sınanır. [fog.rs](src/fog.rs) · [light-check.txt](output/light-check.txt) · [light-check-web.txt](output/light-check-web.txt) · [horizon_check.rs](examples/horizon_check.rs) · [results.txt](output/horizon/results.txt)

### Kamera ve görüntü kararlılığı · 5/5

- [x] **K01 Otomatik pozlama** · Aydınlık ve karanlık geçişlerinde uyum ve sıfırlama sınanır. [meter.wgsl](src/screen/meter.wgsl) · [exposure-check.txt](output/exposure-check.txt)
- [x] **K02 AgX yaklaşımı ve hafif bloom** · HDR görüntü varsayılan olarak parlaklık filtresinden ve AgX ton eşlemesinden geçer. [display.wgsl](src/screen/display.wgsl) · [bloom.wgsl](src/screen/bloom.wgsl) · [metal.png](output/metal.png)
- [x] **K03 TAA ve kamera hareketi** · Hareket vektörleri, kapalı yüzeylerin açılması ve kamera kesmesi için geçmiş denetlenir. [temporal.wgsl](src/screen/temporal.wgsl) · [motion-check.txt](output/motion-check.txt)
- [x] **K04 Derinlik hassasiyeti** · Ters derinlik ve kararlı sıra ile uzak yüzeylerin titremesi sınanır. Tam çakışmanın her türünü çözmez. [renderer.rs](src/renderer.rs) · [depth-check.txt](output/depth-check.txt)
- [x] **K05 İsteğe bağlı alan derinliği** · Odak ve ön plan bulanıklığı örnekleri iki platformda sınanır. Varsayılanda kapalıdır. [focus.wgsl](src/screen/focus.wgsl) · [optics-check.txt](output/optics-check.txt) · [optics-parity.txt](output/optics-parity.txt)

### Malzemeler ve modeller · 5/5

- [x] **M01 Statik glTF ve GLB yükleme** · Statik üçgenler ve JPEG/PNG dokuları ortak yükleyiciden geçer. Destek sınırları belgelenir. [assets.rs](src/assets.rs) · [mesh.rs](src/mesh.rs) · [README.md](README.md)
- [x] **M02 PBR ve çevre ışığı** · Metaliklik, pürüzlülük, normal ve emisyon ile filtrelenmiş ortam ışığı kullanılır. [lighting.wgsl](src/shaders/lighting.wgsl) · [environment.rs](src/environment.rs) · [car.png](output/car.png)
- [x] **M03 Değiştirilmemiş örnek GLB** · Khronos feneri özel malzeme ayarı olmadan iki platformda görünür. Otomobil uyarlanmış ek örnektir. [LICENSE.md](assets/LICENSE.md) · [lantern.png](output/lantern.png) · [web-model.png](output/playwright/web-model.png) · [parity.txt](output/parity.txt)
- [x] **M04 Cam, vernik ve geçirgenlik** · Cam atölyesinde kırılma ve yüzey ayrıntıları eşlenmiş görüntülerle sınanır. [transparent.wgsl](src/shaders/transparent.wgsl) · [glass-check.txt](output/glass-check.txt) · [glass-parity.txt](output/glass-parity.txt)
- [x] **M05 Doku filtreleme ve alfa kapsamı** · Küçük doku seviyelerinde yaprak silueti ve yüzey ayrıntısı kontrol edilir. [mips.rs](src/mips.rs) · [texture-check.txt](output/texture-check.txt)

### Görsel kabul ve 60 FPS · 3/7

- [x] **D01 Three.js ile yan yana görüntü** · Temel sahne, varsayılan ve elle aydınlatılmış Three.js WebGL örnekleriyle karşılaştırılır. Pah ve zemin farkı belgelenir. [README.md](reference/README.md) · [compare.html](output/compare.html) · [comparison.png](output/playwright/comparison.png)
- [x] **D02 UE5 çekim koşulları ve karşılaştırıcı** · Kamera, nesne ve ışık tarifi, hizalama çizgileri, üçlü görünüm ve PNG’ye bağlı ayar kaydı doğrulandı. Çevrimdışı paket npm run reference:pack ile üretilir. [UE5.md](reference/UE5.md) · [compare.html](output/compare.html) · [alignment.png](output/playwright/alignment.png) · [alignment.js](output/alignment.js) · [pack-reference.mjs](scripts/pack-reference.mjs) · [reference.test.mjs](scripts/reference.test.mjs)
- [ ] **D03 Eşleşen UE5 referans karesi** · Sonraya bırakıldı · Gerçek UE5 karesinde kamera, ölçek ve güneşi kontrol et. Kayıt varsa PNG özetiyle eşleştir. Galerinin boyut kontrolü ve kılavuz tek başına yeterli değil. Eşleşen kare henüz yok. Ön koşullar D02. [UE5.md](reference/UE5.md) · [compare.html](output/compare.html)
- [ ] **D04 Sinematik kaliteyi görsel olarak değerlendir** · Ön koşul bekliyor · Küp ve kürede Three.js, Luma ve UE5 karelerini yan yana incele. Temas, malzeme, ışık ve kenarlardaki açıkları kaydet. Kullanıcı her iki görsel hedefe ulaşıldığını doğrularsa kapat. Ön koşullar D01, D03.
- [x] **D05 Tekrarlanabilir Metal hız testi** · 1080p sabit çözünürlük, 32 ısınma, 180 ölçüm karesi, ortalama ve p95 kaydedilir. [main.rs](src/main.rs) · [benchmark.txt](output/benchmark.txt)
- [ ] **D06 M1 MacBook temel ölçümü** · Sonraya bırakıldı · Gerçek M1 MacBook’ta npm run bench:pack ile hazırlanan paketi çalıştır. Quality 1920×1080 ve ölçüm paneli kapalıyken temel sahneyi, örnek GLB’yi ve ormanı ayrı ölç. Güç, yük, ortalama ve p95’i kaydet. Hazır rapor M3 Pro’ya ait. Ön koşullar D05. [pack-mac.mjs](scripts/mac/pack-mac.mjs) · [Kullanim.txt](scripts/mac/Kullanim.txt) · [Measure.command](scripts/mac/Measure.command) · [review.mjs](scripts/mac/review.mjs) · [mac-metal.html](output/mac-metal.html)
- [ ] **D07 M1’de 60 FPS hedefini karara bağla** · Ön koşul bekliyor · Öncelikle temel sahnenin 16,67 ms bütçesini doğrula. Model ve yoğun sahneleri ayrı raporla. Temel sahne 60 FPS altında kalırsa açığı kaydet ve işi açık tut. Ön koşullar D06.

## Destekleyici işler

### Bitkiler ve uzak sahne · 9/9

- [x] **F01 Orman ve çam sırtı sahneleri** · İki yoğun bitki sahnesi aynı TS API’si ile çalışır. [nature.ts](game/nature.ts) · [ridge.ts](game/ridge.ts) · [ridge.png](output/ridge.png)
- [x] **F02 Uzakta titreşen ince yüzeyler** · Yaprak ve dallarda yavaş ve hızlı kamera hareketi kıyaslanır. [temporal.wgsl](src/screen/temporal.wgsl) · [foliage-check.txt](output/foliage-check.txt)
- [x] **F03 Yaprak geçirgenliği** · Arkadan ışıkta ve gölgede yaprak tepkileri ayrı ölçülür. [lighting.wgsl](src/shaders/lighting.wgsl) · [leaf-check.txt](output/leaf-check.txt)
- [x] **F04 Rüzgâr ve eşleşen gölgeler** · Çam, eğrelti ve otların uçlarıyla birlikte gölgeleri de hareket eder. [wind.rs](src/wind.rs) · [wind-check.txt](output/wind-check.txt)
- [x] **F05 Hareketli gölgelerde eleme** · Güneş yönünde görünmeyen bitkiler atlanırken etkin alanda derinlik kontrol edilir. [receivers.rs](src/renderer/receivers.rs) · [shadow_test.rs](src/renderer/shadow_test.rs) · [shadow-work.txt](output/shadow-work.txt)
- [x] **F06 Yaprak maskelerinin maliyeti** · Uygun yapraklarda tek kanallı maskelerin sonucu renkli referansla sınanır. [shadow_test.rs](src/renderer/shadow_test.rs) · [leaf-alpha.txt](output/leaf-alpha.txt)
- [x] **F07 Bitkilerde ayrıntı düzeyleri** · Kamera ve gölgelerde ekrandaki boyuta göre geometri seçilir. Geçişler hareketli kamerayla incelenir. [lod.rs](src/lod.rs) · [lod.txt](output/lod.txt)
- [x] **F08 Çok uzak ağaçlarda impostor** · Uzak çamlar çok açılı görünümlere kademeli geçer. Işık ve rüzgâr korunur. [impostor.rs](src/renderer/impostor.rs) · [impostors.txt](output/impostors.txt)
- [x] **F09 Görünmeyen nesneleri eleme** · Arazi veya duvarla tamamen kapanan nesneler için eşlenmiş kamera derinliği sınanır. [occlusion.rs](src/renderer/occlusion.rs) · [terrain.rs](src/renderer/terrain.rs) · [occlusion.txt](output/occlusion.txt)

### Hız ve kalite kontrolleri · 11/11

- [x] **P01 Sabit GI yüzeylerini yeniden kullanma** · Güneş hareketinde saklanan örnekler tam yüzey kaydıyla karşılaştırılır. [samples.rs](src/probes/samples.rs) · [gi-reuse-check.txt](output/gi-reuse-check.txt)
- [x] **P02 GPU zaman ölçümü** · H tuşu, WebGPU paneli ve Metal aşama raporu hazırdır. Ölçüm desteklenmediğinde uygulama çalışır. [profile.rs](src/profile.rs) · [gpu-profile.html](output/gpu-profile.html) · [gpu-profile.png](output/playwright/gpu-profile.png)
- [x] **P03 Görüntü testlerini tek komutta çalıştırma** · Derinlik, hareket, GI, bitkiler, yansımalar ve pozlama yeni karelerle sınanır. [check-render.mjs](scripts/check-render.mjs)
- [x] **P04 Uyarlamalı ekran ışığı · katkısız örnekler** · Aynı 14 örnekle gereksiz renk okumalarını atla. Metal’de eşlenmiş hız ve RGB sonuçlarını, WebGPU’da çalışan sahneyi kaydet. Ön koşullar P02. [indirect.wgsl](src/screen/indirect.wgsl) · [adaptive-light.txt](output/adaptive-light.txt)
- [x] **P05 Hareketli ışık için referans sekansı** · Üç sahnede 108 eşlenmiş kareyle kamera hareketi, güneş değişimi ve kamera kesmesi sırasında renk ve ardışık kare farkları ölçülür. Ön koşullar P04. [light_motion.rs](examples/light_motion.rs) · [adaptive-light.txt](output/adaptive-light.txt)
- [x] **P06 Önceki ışık örneklerini güvenle kullanma** · İki ekran geçmişi deneyi elendi. Sabit ortam kapanması haritasında yalnızca bütün filtre alanı doğrulanınca okumalar atlanıyor. P05 ve hız testleri geçti. Yoğun ormanda belirgin kazanç yok. Ön koşullar P05. [ambient-reuse.txt](output/ambient-reuse.txt) · [ambient.rs](src/renderer/ambient.rs) · [ambient_bounds.wgsl](src/shaders/ambient_bounds.wgsl) · [lighting.wgsl](src/shaders/lighting.wgsl) · [shadow_test.rs](src/renderer/shadow_test.rs)
- [x] **P07 İlk model yükleme maliyeti** · Altı sahnede motor önbelleği boşken ilk kare, ağaç kaydı ve sabit kareler ayrıldı. Ormanın ilk karesi M3 Pro’da 516 ms’den 316 ms’ye indi. İlk yükleme hâlâ duraklayabilir. Ön koşullar P02. [load-check.txt](output/load-check.txt) · [load.rs](src/load.rs) · [mesh.rs](src/mesh.rs) · [mips.rs](src/mips.rs) · [texture_check.rs](examples/texture_check.rs)
- [x] **P08 Sürüm öncesi platform eşlemesi** · Dört sahnede 148 Metal ve WebGPU çifti ölçüldü. Kamera düzeltmesiyle kanal farkı 3’ü aşan konum sayısı 110.736’dan 2.730’a indi. Ufuk düzeltmesinden sonra 5.230 ve 3.031 ölçüldü. Ormanda kamera kesmesinde değişkenlik var. Ön koşullar P05. [index.html](output/platform/index.html) · [report.txt](output/platform/report.txt) · [camera.tsv](output/platform/camera.tsv) · [metrics.tsv](output/platform/metrics.tsv) · [horizon-repeat.tsv](output/platform/horizon-repeat.tsv) · [frames.js](output/platform/frames.js) · [check-platform.mjs](scripts/check-platform.mjs) · [platform_check.rs](examples/platform_check.rs) · [scene.rs](src/scene.rs)
- [x] **P09 Yoğun ormanda kamera ve gölge filtresi** · M3 Pro’da altışar turda 1080p orman ortalaması 46,0 → 48,6 FPS. Kamera için %16,56 daha az bitki üçgeni, 16 kare boyunca eşleşen kamera ve gölge derinlikleri. 60 FPS hedefi açık. Ön koşullar F08, P02, P08. [forest-performance.md](output/forest-performance.md) · [forest-timing.tsv](output/forest-timing.tsv) · [forest-frames.tsv](output/forest-frames.tsv) · [nature.png](output/nature.png) · [nature.png](output/playwright/nature.png) · [tree_ranges.rs](src/renderer/tree_ranges.rs) · [shadow_test.rs](src/renderer/shadow_test.rs) · [lighting.wgsl](src/shaders/lighting.wgsl)
- [x] **P10 Gövde arkasındaki bitkiler ve güneş gölgeleri** · M3 Pro 1080p turunda ormanda kameraya %8,1 ve güneşe %5,3 daha az bitki üçgeni gönderildi. Ormanda süre değişken. Gölde düşüş %4,9 ve %33,5. Göl turu aynı derlemede 37,9 → 39,6 FPS, ayrı oyuncu paketlerinde 42,1 → 44,2 FPS. 48 kamera derinliği, 27 güneş haritası çifti ve Metal ile WebGPU görüntüleri kontrol edildi. 60 FPS açık hedef. Ön koşullar P09, W07. [plant-culling.md](output/plant-culling.md) · [metal.txt](output/plant-culling/metal.txt) · [packages.tsv](output/plant-culling/packages.tsv) · [gpu.txt](output/plant-culling/gpu.txt) · [frames.tsv](output/plant-culling/frames.tsv) · [repeat.tsv](output/plant-culling/repeat.tsv) · [trunk.rs](src/renderer/trunk.rs) · [woods.rs](src/renderer/woods.rs) · [receivers.rs](src/renderer/receivers.rs) · [tree_ranges.rs](src/renderer/tree_ranges.rs) · [shadow_test.rs](src/renderer/shadow_test.rs) · [wind.rs](src/wind.rs) · [plant_culling.rs](examples/plant_culling.rs)
- [x] **P11 Ağaç çizimlerini aynı üçgen sayısıyla birleştirme** · 1080p turda kameranın bitki çağrıları ormanda %33,0, gölde %28,5 azaldı. Aynanın toplam çağrıları %15,1 azaldı. Üçgenler, güneş çizimleri ve test edilen derinlikler korundu. M3 Pro oyuncu paketlerinde orman 50,6 → 50,3 FPS, göl 44,9 → 45,1 FPS. Düzenli hızlanma ölçülmedi. Ön koşullar P10. [tree-batches.md](output/tree-batches.md) · [metal.txt](output/tree-batches/metal.txt) · [packages.tsv](output/tree-batches/packages.tsv) · [frames.tsv](output/tree-batches/frames.tsv) · [tree_batches.rs](src/renderer/tree_batches.rs) · [shadow_test.rs](src/renderer/shadow_test.rs) · [plant_culling.rs](examples/plant_culling.rs)

## MVP sonrası

### Arayüz ve sahne araçları · 1/3

- [x] **UI01 Native editörün ilk sahne paneli** · Ayrı Mac editöründe egui ile 14 önizleme, kamera sıfırlama, rüzgâr, sis, bulutlar ve canlı FPS. M3 Pro’da iki sahnede ayrı ölçülen ortalama panel maliyeti CPU 0,18–0,20 ms, GPU 0,035–0,037 ms. Oyun ve web bağımlılıkları ayrı. Ön koşullar P09. [editor.md](output/editor.md) · [editor.png](output/editor.png) · [editor-forest.png](output/editor-forest.png) · [editor-frames.tsv](output/editor-frames.tsv) · [UI.md](roadmap/UI.md) · [ui-native.tsv](roadmap/ui-native.tsv) · [panel.rs](src/editor/panel.rs) · [mod.rs](src/editor/mod.rs) · [tests.rs](src/editor/tests.rs) · [editor.rs](tests/editor.rs) · [package-macos.mjs](scripts/package-macos.mjs)
- [ ] **UI02 Oyuncu için menü ve göstergeler** · Öneri · İlk oynanabilir örnekten önce menü, metin, gösterge, ölçekleme ve girdi odağını Mac ve web üzerinde sına. TypeScript arayüzü için önce onay al.
- [ ] **UI03 Native sahne editörü** · Öneri · Arazi ve nesne yerleştirme aşamasında masaüstü editöründe seçim, dönüşüm, geri alma ve kaydetmeyi tasarla. TypeScript dosyalarındaki kullanıcı değişikliklerini koru. Ön koşullar UI01.

### Özel su sistemi · 7/9

- [x] **W01 Göl ve kıyı için tasarım kararı** · C onaylandı. Tek seviyeli gölde tam çözünürlüklü aynalanmış kamera, gerçek tabana göre sığlık ve rüzgârlı yüzey. Diğer su türlerinin kararları ayrı. Ön koşullar UI01. [WATER.md](roadmap/WATER.md)
- [x] **W02 Orman Gölü ve kıyı** · Rüzgâr, dalgalar, Fresnel, kırılma, emilim, sığlık ışığı ve ıslak kıyı. 37 Metal ve WebGPU çifti. M3 Pro’da sabit 1080p kare süresi 22,02 ms’den 28,46 ms’ye çıktı. Su kadraj dışındayken üç geçiş de atlandı. Ön koşullar W01. [README.md](output/lake/README.md) · [lake.mp4](output/lake/lake.mp4) · [lake.png](output/lake/lake.png) · [shore.png](output/lake/shore.png) · [low-webgpu.png](output/lake/low-webgpu.png) · [editor.png](output/lake/editor.png) · [parity.tsv](output/lake/parity.tsv) · [metal.txt](output/lake/metal.txt) · [webgpu.txt](output/lake/webgpu.txt) · [lake.ts](game/lake.ts) · [lake-land.mjs](scripts/lake-land.mjs) · [lakebed.glb](assets/nature/lakebed.glb) · [lake.rs](src/renderer/lake.rs) · [lake.wgsl](src/shaders/lake.wgsl) · [lake_check.rs](examples/lake_check.rs)
- [x] **W07 Göl yansımasında görünmeyen ağaç ve yüzeyler** · Tam çözünürlükte rüzgâr ve dalga payıyla eleme. M3 Pro 1080p turunda yansıma ışığı %32,6 daha az piksel işledi, üçgen sayısı %5,6 azaldı. Tüm sahne 40,1 → 42,1 FPS. 16 ham tampon ve 68 eşlenmiş kare kontrol edildi. 60 FPS açık hedef. Ön koşullar W02. [visibility.md](output/lake/visibility.md) · [metal.txt](output/lake/visibility/metal.txt) · [webgpu.txt](output/lake/visibility/webgpu.txt) · [parity.tsv](output/lake/visibility/parity.tsv) · [metal-diff.tsv](output/lake/visibility/metal-diff.tsv) · [web-diff.tsv](output/lake/visibility/web-diff.tsv) · [lake_view.rs](src/renderer/lake_view.rs) · [lake_ranges.rs](src/renderer/lake_ranges.rs) · [shadow_test.rs](src/renderer/shadow_test.rs) · [lake_culling.rs](examples/lake_culling.rs)
- [x] **W03 Orman nehri** · B onaylandı. 36 m boyunca 3,6 m alçalan yatakta sabit kayaları dolaşan akış, köpük ve ıslak kıyı. Eğimde ekran yansıması, düzlükte göl aynası. 37 Metal ve WebGPU çifti. M3 Pro 1080p turunda 42,4 FPS. Açılışta 31,66 ms. 60 FPS hedefi açık. Ön koşullar W02. [RIVER.md](roadmap/RIVER.md) · [README.md](output/river/README.md) · [river.png](output/river/river.png) · [river.mp4](output/river/river.mp4) · [top.png](output/river/top.png) · [low-webgpu.png](output/river/low-webgpu.png) · [metal.txt](output/river/metal.txt) · [tour.tsv](output/river/tour.tsv) · [parity.tsv](output/river/parity.tsv) · [lake-check.tsv](output/river/lake-check.tsv) · [river.ts](game/river.ts) · [river-land.mjs](scripts/river-land.mjs) · [river.wgsl](src/shaders/river.wgsl) · [river_check.rs](examples/river_check.rs)
- [x] **W04 Deniz · Ege Koyu** · B onaylandı. 48 × 30 m kıyıda canlı sığ su, köpük, sıçrama ve yavaş kuruyan kum. C için dalga önü verisi saklanıyor. 810 karelik akış testi ve 37 eşlenmiş Metal ve WebGPU çifti. M3 Pro 1080p turunda 45,1 FPS. 60 FPS henüz sağlanmadı. Ön koşullar W01. [SEA.md](roadmap/SEA.md) · [README.md](output/sea/README.md) · [sea.mp4](output/sea/sea.mp4) · [sea.png](output/sea/sea.png) · [break.png](output/sea/break.png) · [shore-webgpu.png](output/sea/shore-webgpu.png) · [metal.txt](output/sea/metal.txt) · [tour.tsv](output/sea/tour.tsv) · [parity.tsv](output/sea/parity.tsv) · [solver.txt](output/sea/solver.txt) · [swash.png](output/sea/swash.png) · [sea.ts](game/sea.ts) · [sea-land.mjs](scripts/sea-land.mjs) · [sea.rs](src/renderer/sea.rs) · [surf.wgsl](src/shaders/surf.wgsl) · [sea.wgsl](src/shaders/sea.wgsl) · [sea_check.rs](examples/sea_check.rs)
- [x] **W05 Açık okyanus** · B onaylandı. Üç FFT katmanı, uzakta süzülen güneş parıltısı ve köpük, koya ortak dalga girişi. C için bölgesel etki çizimden ayrılabilir. 37 okyanus ve 37 koy kare çifti. M3 Pro 1080p Quality turunda okyanus 124,3 FPS, koy 45,0 FPS. Koyun süresi 0,57 ms arttı. Ön koşullar W01, W04. [OCEAN.md](roadmap/OCEAN.md) · [README.md](output/ocean/README.md) · [ocean.mp4](output/ocean/ocean.mp4) · [ocean.png](output/ocean/ocean.png) · [ocean-webgpu.png](output/ocean/ocean-webgpu.png) · [high.png](output/ocean/high.png) · [far.png](output/ocean/far.png) · [metal.txt](output/ocean/metal.txt) · [fft.txt](output/ocean/fft.txt) · [solver.txt](output/ocean/solver.txt) · [parity.tsv](output/ocean/parity.tsv) · [cove-parity.tsv](output/ocean/cove-parity.tsv) · [tour.tsv](output/ocean/tour.tsv) · [glints.tsv](output/ocean/glints.tsv) · [ocean.ts](game/ocean.ts) · [ocean-land.mjs](scripts/ocean-land.mjs) · [ocean.rs](src/renderer/ocean.rs) · [fft.wgsl](src/shaders/fft.wgsl) · [ocean.wgsl](src/shaders/ocean.wgsl) · [ocean_check.rs](examples/ocean_check.rs)
- [x] **W06 Su sahnelerinin bütçesi** · Aynı sürüm ve 1080p Quality ile 5.760 zaman örneği, 16 GPU profili ve 296 Metal ve WebGPU kare çifti. Göl, nehir ve koyda ana kamera geometrisi, okyanusta bulutlar en uzun aşama. M3 Pro üzerinde ilk üç sahne su kapalıyken de ortalamada 16,67 ms sınırını aştı. Ön koşullar W02, W03, W04, W05. [README.md](output/water/README.md) · [index.html](output/water/index.html) · [data.js](output/water/data.js) · [summary.tsv](output/water/summary.tsv) · [timings.tsv](output/water/timings.tsv) · [stages.tsv](output/water/stages.tsv) · [plants.tsv](output/water/plants.tsv) · [parity.tsv](output/water/parity.tsv) · [build.txt](output/water/build.txt) · [check-water.mjs](scripts/check-water.mjs) · [web.mjs](scripts/water/web.mjs) · [metal.mjs](scripts/water/metal.mjs) · [report.mjs](scripts/water/report.mjs) · [water.test.mjs](scripts/water.test.mjs) · [OCEAN.md](roadmap/OCEAN.md)
- [ ] **W08 Deniz C · Kıvrılıp devrilen dalgalar** · Öneri · W04’ün sakladığı dalga önü verisini kullanarak kıvrılmayı, çarpma anını ve köpüğü birlikte değerlendir. Geometri ve maliyet için yeni karar gerekiyor. Ön koşullar W04. [SEA.md](roadmap/SEA.md)
- [ ] **W09 Okyanus C · Yerel dalga etkileşimi** · Öneri · Ada, kaya veya hareketli nesnenin çevresinde dalga yönünü ve şiddetini yerel olarak değiştir. Açıkta W05 dalgalarını ve ufuk kararlılığını koru. Yöntem ayrıca seçilecek. Ön koşullar W05. [OCEAN.md](roadmap/OCEAN.md)

### Prosedürel arazi · 2/2

- [x] **A01 Tekrarlanabilir arazi üretimi** · B onaylandı. Dağ Vadisi 256 parça, 524.288 üçgen ve 15.165 ortak kenar ve köşe noktası içeriyor. Ayrı üretimlerde aynı tohum aynı sonucu verdi. Metal’de 16 karede kamera, güneş ve yansıma derinlikleri eşleşti. İki sürüm için Metal ve WebGPU görüntüleri, süreler ve native süreç belleği kaydedildi. [TERRAIN.md](roadmap/TERRAIN.md) · [README.md](output/valley/README.md) · [valley.png](output/valley/valley.png) · [valley.mp4](output/valley/valley.mp4) · [valley-webgpu.png](output/valley/valley-webgpu.png) · [editor.jpg](output/valley/editor.jpg) · [grid.txt](output/valley/grid.txt) · [depth.txt](output/valley/depth.txt) · [tiles.tsv](output/valley/tiles.tsv) · [summary.tsv](output/valley/summary.tsv) · [terrain.tsv](output/valley/terrain.tsv) · [load.tsv](output/valley/load.tsv) · [valley.ts](game/valley.ts) · [valley-field.ts](game/valley-field.ts) · [valley-land.mjs](scripts/valley-land.mjs) · [check-valley-grid.mjs](scripts/check-valley-grid.mjs) · [check-valley.mjs](scripts/check-valley.mjs) · [valley-bench.mjs](scripts/valley-bench.mjs) · [terrain_tiles.rs](src/renderer/terrain_tiles.rs) · [valley.glb](assets/nature/valley.glb)
- [x] **A02 Arazi, bitki ve su birleşimi** · Dağ Vadisi’nde 444 çamın tüm taban örnekleri zemine oturdu. 2.106 model parçasında ve 1.380 çakılda temas doğrulandı. Orman Nehri’nde 80 sabit taş yatağa değiyor. 74 Metal ve WebGPU kare çifti kaydedildi. M3 Pro 1080p vadi turunda ek ayrıntılarla Metal süresi 1,30 ms, WebGPU süresi 0,52 ms arttı. Ön koşullar A01, W03. [TERRAIN.md](roadmap/TERRAIN.md) · [README.md](output/contact/README.md) · [bank.mp4](output/contact/bank.mp4) · [bank.png](output/contact/bank.png) · [ground.tsv](output/contact/ground.tsv) · [river.txt](output/contact/river.txt) · [gravel.txt](output/contact/gravel.txt) · [valley-metrics.tsv](output/contact/valley-metrics.tsv) · [river-metrics.tsv](output/contact/river-metrics.tsv) · [summary.tsv](output/contact/summary.tsv) · [load.tsv](output/contact/load.tsv) · [depth.txt](output/contact/depth.txt) · [valley-contact.ts](game/valley-contact.ts) · [valley.ts](game/valley.ts) · [check-valley-contact.mjs](scripts/check-valley-contact.mjs) · [check-river-contact.mjs](scripts/check-river-contact.mjs) · [footprint.mjs](scripts/footprint.mjs) · [gravel.mjs](scripts/gravel.mjs) · [shrub.mjs](scripts/shrub.mjs)

### Büyük sahne ve açık dünya · 3/3

- [x] **B01 Genel sahne LOD’u** · B onaylandı. Vadi taşları ve otomobilde yakın ve dönüş derinliği eşleşti. 16 uzak görünümde en büyük siluet farkı bir piksel. Beş ayrıntı düzeyinde 340 taşın teması korundu. M3 Pro 1080p turunda kameraya %3,12 daha az taş üçgeni gönderildi. Çizim çağrıları arttı. Metal ve WebGPU sürelerinde güvenilir hız kazancı görülmedi. Ön koşullar A02. [WORLD.md](roadmap/WORLD.md) · [README.md](output/static-lod/README.md) · [valley-lod.png](output/static-lod/valley-lod.png) · [valley-full.png](output/static-lod/valley-full.png) · [car-lod.png](output/static-lod/car-lod.png) · [car-full.png](output/static-lod/car-full.png) · [shore-webgpu.png](output/static-lod/shore-webgpu.png) · [car-near-webgpu.png](output/static-lod/car-near-webgpu.png) · [summary.tsv](output/static-lod/summary.tsv) · [levels.txt](output/static-lod/levels.txt) · [static.tsv](output/static-lod/static.tsv) · [load.tsv](output/static-lod/load.tsv) · [web-load.tsv](output/static-lod/web-load.tsv) · [depth.txt](output/static-lod/depth.txt) · [edges.tsv](output/static-lod/edges.tsv) · [contact.tsv](output/static-lod/contact.tsv) · [car-summary.tsv](output/static-lod/car-summary.tsv) · [valley-summary.tsv](output/static-lod/valley-summary.tsv) · [rigid.rs](src/lod/rigid.rs) · [lod.rs](src/lod.rs) · [shadow_test.rs](src/renderer/shadow_test.rs) · [check-static.mjs](scripts/check-static.mjs) · [check-static-contact.mjs](scripts/check-static-contact.mjs) · [valley-bench.mjs](scripts/valley-bench.mjs)
- [x] **B02 Bölgesel yükleme ve boşaltma** · B onaylandı. Vadinin yükseklikleri sabit kalıyor. 64 bölgenin yüzey ayrıntısı önden geliyor. Metal ve WebGPU’da platform başına 708 karede yakın alan hazırdı. İki turda 16,66 MB okundu. Arazi tamponlarının tepe boyutu %18,5 azaldı. Gecikme deneyinde 68 kare tabana dayandı. M3 Pro uzun turu 36,9 FPS. 60 FPS açık. Ön koşullar B01. [WORLD.md](roadmap/WORLD.md) · [README.md](output/streaming/README.md) · [valley.png](output/streaming/valley.png) · [summary.tsv](output/streaming/summary.tsv) · [memory.tsv](output/streaming/memory.tsv) · [comparisons.tsv](output/streaming/comparisons.tsv) · [fault.tsv](output/streaming/fault.tsv) · [checks.txt](output/streaming/checks.txt) · [stream.rs](src/stream.rs) · [check-stream.mjs](scripts/check-stream.mjs)
- [x] **B03 Uzak koordinatlarda kararlılık** · B onaylandı. 1, 10 ve 100 km’de ölçüm yapıldı. 100 km’de 0,5 mm’lik 200 kamera adımında kayıp 187’den sıfıra indi. İki yönlü geçişte Metal kamera, gölge ve ayna derinlikleri eşleşti. Vadi ve okyanus Metal ve WebGPU’da karşılaştırıldı. Vadi standart turunda M3 Pro 46,8–47,1 FPS. Ön koşullar B02. [WORLD.md](roadmap/WORLD.md) · [README.md](output/distance/README.md) · [index.html](output/distance/index.html) · [checks.txt](output/distance/checks.txt) · [valley.tsv](output/distance/valley.tsv) · [ocean.tsv](output/distance/ocean.tsv) · [valley.png](output/distance/valley.png) · [engine.ts](ts/engine.ts) · [scene.rs](src/scene.rs) · [check-distance.mjs](scripts/check-distance.mjs)

### Fizik · 2/2

- [x] **R01 Fizik altyapısı seçimi** · Aynı M3 Pro üzerinde iki motor karşılaştırıldı. Kullanıcı Rapier 3D f64 ve sert temas ayarını onayladı. Bağımlılık ve lisanslar Mac ve web dağıtımına eklendi. Ön koşullar B03. [PHYSICS.md](roadmap/PHYSICS.md) · [README.md](output/physics/README.md) · [index.html](output/physics/index.html) · [quality.tsv](output/physics/quality.tsv) · [timing.tsv](output/physics/timing.tsv) · [main.rs](benchmarks/physics/src/main.rs) · [Cargo.toml](Cargo.toml) · [Cargo.lock](Cargo.lock) · [physics-licenses.mjs](scripts/physics-licenses.mjs) · [THIRD-PARTY.txt](licenses/physics/THIRD-PARTY.txt)
- [x] **R02 Çarpışma ve sabit zaman adımı** · TS body seçeneği onaylandı. Fizik Atölyesi 120 Hz adımla çalışıyor. Merkezde ve 100 km’de, 30/60/120 Hz kare süreleri ile 24 koşuda fizik sonuçları eşleşti. Dört kamera geçişiyle 19 gövde 4,53 saniyede durdu. Metal ve WebGPU’da sekizer kare doğrulandı. M3 Pro’da 1080p turu 70,8–71,3 FPS. Ön koşullar R01. [README.md](output/physics/workshop/README.md) · [physics.mp4](output/physics/workshop/physics.mp4) · [metal.png](output/physics/workshop/metal.png) · [web.png](output/physics/workshop/web.png) · [steps.tsv](output/physics/workshop/steps.tsv) · [summary.tsv](output/physics/workshop/summary.tsv) · [checks.txt](output/physics/workshop/checks.txt) · [sizes.tsv](output/physics/workshop/sizes.tsv) · [physics.rs](src/physics.rs) · [tests.rs](src/physics/tests.rs) · [trace.rs](src/physics/trace.rs) · [scene.rs](src/scene.rs) · [engine.ts](ts/engine.ts) · [physics.ts](game/physics.ts) · [check-physics-steps.mjs](scripts/check-physics-steps.mjs) · [check-physics-render.mjs](scripts/check-physics-render.mjs)

### Animasyon · 2/3

- [x] **N01 glTF iskeleti ve klipler** · GPU B ve model oluştururken animation seçeneği A onaylandı. Turna Göleti’nde iki bağımsız oynatım, poz geçmişi, güneş gölgesi ve su yansıması sınandı. Metal ve WebGPU’da 0 ve 100 km’de 80 görüntü karşılaştırıldı. M3 Pro’da 1080p kamera turu 34,5–34,6 FPS. Ön koşullar R02. [ANIMATION.md](roadmap/ANIMATION.md) · [README.md](output/animation/README.md) · [flight.mp4](output/animation/flight.mp4) · [editor.png](output/animation/editor.png) · [metal.png](output/animation/metal.png) · [web.png](output/animation/web.png) · [summary.tsv](output/animation/summary.tsv) · [timings.tsv](output/animation/timings.tsv) · [memory.tsv](output/animation/memory.tsv) · [loading.tsv](output/animation/loading.tsv) · [checks.txt](output/animation/checks.txt) · [README.md](assets/animation/README.md) · [flight.ts](game/flight.ts) · [engine.ts](ts/engine.ts) · [skin.rs](src/skin.rs) · [tests.rs](src/skin/tests.rs) · [poses.rs](src/renderer/poses.rs) · [skin.wgsl](src/shaders/skin.wgsl) · [animation.rs](src/renderer/shadow_test/animation.rs) · [check-flight.mjs](scripts/check-flight.mjs) · [check-flight-loading.mjs](scripts/check-flight-loading.mjs)
- [x] **N02 Klip geçişleri ve oyun kontrolü** · B ve model.play onaylandı. Süreli geçiş, kesintide poz ve hız takibi, bağımsız iki turna, gölge ve yansıma sınandı. Metal ve WebGPU’da 0 ve 100 km’de 216 görüntü karşılaştırıldı. M3 Pro 1080p takip kamerasında 33,3–33,4 FPS. Ön koşullar N01. [ANIMATION.md](roadmap/ANIMATION.md) · [README.md](output/transitions/README.md) · [flight.mp4](output/transitions/flight.mp4) · [compare.mp4](output/transitions/compare.mp4) · [summary.tsv](output/transitions/summary.tsv) · [timings.tsv](output/transitions/timings.tsv) · [checks.txt](output/transitions/checks.txt) · [flight.ts](game/flight.ts) · [engine.ts](ts/engine.ts) · [playback.rs](src/skin/playback.rs) · [transition_tests.rs](src/skin/transition_tests.rs) · [animation.rs](src/renderer/shadow_test/animation.rs) · [check-transitions.mjs](scripts/check-transitions.mjs) · [transition-video.mjs](scripts/transition-video.mjs)
- [ ] **N03 Animasyon C · Durum makinesi** · Öneri · Kullanıcı C’yi sonraya bıraktı. Koşullarla çalışan hareket durumlarını ve kesinti önceliğini ele al. Basit play çağrısını ve N02’nin geçiş kalitesini koru. Yöntemi ve TS API’sini önce onaylat. Ön koşullar N02. [ANIMATION.md](roadmap/ANIMATION.md)

### Ses · 2/2

- [x] **S01 Oynatma ve mekânsal ses** · B, Kira + CPAL ve scene.sound onaylandı. İki turnanın kanat sesleri klip zamanını, yönü ve uzaklığı izliyor. Su ve rüzgâr bağımsız. Mac ve WASM karışımları 0 ve 100 km’de üç rotada karşılaştırıldı. CoreAudio ve Chrome çıkışı sınandı. M3 Pro 1080p takip kamerasında 33,1–33,4 FPS. Ön koşullar N02. [SOUND.md](roadmap/SOUND.md) · [README.md](output/sound/README.md) · [flight.mp4](output/sound/flight.mp4) · [shore.wav](output/sound/shore.wav) · [summary.tsv](output/sound/summary.tsv) · [live.json](output/sound/live.json) · [checks.txt](output/sound/checks.txt) · [README.md](assets/audio/README.md) · [flight.ts](game/flight.ts) · [audio.rs](src/audio.rs) · [check-sound.mjs](scripts/check-sound.mjs) · [check-sound-live.mjs](scripts/check-sound-live.mjs) · [THIRD-PARTY.txt](licenses/audio/THIRD-PARTY.txt)
- [x] **S02 Ses ve yaşam döngüsü** · A seçildi. Aynı scene.sound çağrısıyla 256 sıfırlama, 120 saniye çevrimdışı duraklama, 96 hatalı ve 24 geçerli Mac yenilemesi sınandı. Chrome’da gizli sekmeden dönüş ve askıya alınan çıkış tek ses bağlamıyla çalıştı. Yazılımla tetiklenen kopmada CoreAudio yeniden açıldı. Fiziksel kulaklık değişimi doğrulanmadı. S01 ile 12 PCM kaydı eşleşti. Ön koşullar S01. [SOUND.md](roadmap/SOUND.md) · [README.md](output/sound/lifecycle/README.md) · [checks.txt](output/sound/lifecycle/checks.txt) · [web.json](output/sound/lifecycle/web.json) · [live.json](output/sound/lifecycle/live.json) · [summary.tsv](output/sound/lifecycle/summary.tsv) · [native.rs](src/audio/native.rs) · [web.rs](src/audio/web.rs) · [tests.rs](src/audio/tests.rs) · [check-audio-lifecycle.mjs](scripts/check-audio-lifecycle.mjs) · [script.rs](src/script.rs) · [host.js](ts/host.js)

### Uzun vadeli Three.js kapsamı · 2/3

- [x] **U01 Üç kullanım örneği ve Three.js özellik kataloğu** · Ürün, karakter ve doğa için 27 adım incelendi. Bunları içeren 58 özellikte Mac ve web kanıtları ayrıldı. 34 TS örneği, altı sahnenin iki turu ve Three.js kaput seçimi sınandı. Ön koşullar S02. [index.html](output/capabilities/index.html) · [README.md](output/capabilities/README.md) · [PARITY.md](roadmap/PARITY.md) · [frames.tsv](output/capabilities/frames.tsv) · [repeat.tsv](output/capabilities/repeat.tsv) · [product.json](output/capabilities/product.json) · [catalog.mjs](roadmap/parity/catalog.mjs) · [parity.mjs](scripts/parity.mjs) · [probe-product.mjs](scripts/probe-product.mjs) · [capture-parity.mjs](scripts/capture-parity.mjs)
- [x] **U02 A · Ortak fare ve klavye girişi** · A1 ile aynı TS sahnesinde WASD, kısa basış, tıklama konumu ve sürükleme çalışıyor. Q sahnesi, odak kaybı, panel sınırı, kısayollar ve sıcak yenileme sınandı. 14 hareket örneği Metal ve WebGPU arasında karşılaştırıldı. Ön koşullar U01. [README.md](output/input/README.md) · [controls.mp4](output/input/controls.mp4) · [editor.png](output/input/editor.png) · [browser.json](output/input/browser.json) · [parity.tsv](output/input/parity.tsv) · [motion.tsv](output/input/motion.tsv) · [timings.tsv](output/input/timings.tsv) · [input.ts](game/input.ts) · [engine.ts](ts/engine.ts) · [input.rs](src/input.rs) · [script.rs](src/script.rs) · [app.js](web/app.js) · [check-input.mjs](scripts/check-input.mjs) · [input-motion.mjs](scripts/input-motion.mjs) · [PARITY.md](roadmap/PARITY.md)
- [ ] **U06 Giriş A2 · Adlandırılmış eylemler** · Öneri · A1 korunarak tuş atama ve oyun kumandası desteğini ele al. Aynı hareketi iki farklı tuş düzeniyle ve kumandayla dene. Eylem adlarını ve TS arayüzünü önce onaylat. Ön koşullar U02. [PARITY.md](roadmap/PARITY.md)

## V2 araştırma ve geliştirme

### İlk kare ve hareket kalitesi · 0/5

- [ ] **Q01 İlk görünen kareden oturmuş görüntüye** · Öneri · Küp, fener, otomobil, göl ve iç mekânda ilk görünen kareyi ve 2, 8, 32, 120. kareleri Mac ve web’de al. Aynı sabit pozda pozlama, yansıma ve kenar hatalarını ayır. Boş ve eksik kareleri say. Ön koşullar P03, U01.
- [ ] **Q02 Hareket ve ses kabulü** · Öneri · Yavaş dönüş, hızlı kaydırma, ani kesme ve duruş içeren kayıtta iz, titreme ve ayrıntı kaybını birlikte ölç. Kanat olaylarıyla ses farkını kaydet. Dosya ve canlı çıktı sonuçlarını ayır. Ön koşullar Q01, S02.
- [ ] **Q03 Elle düzeltilmemiş model sınavı** · Öneri · Lisanslı 12 yeni glTF/GLB dosyasını iki hedefte tek çağrıyla aç. Şeffaflık, UV, normal, ölçek ve sıkıştırmayı sınıflandır. Dosya başına doğru görünüm, açık hata veya sessiz bozulma ile elle gereken adımları kaydet. Ön koşullar M03, M04.
- [ ] **Q04 İç mekân ışığı ve yansıma sınırları** · Öneri · İnce bölme, odadan dışarı geçiş ve iki hareketli parlak nesnede ışık sızıntısı, yansıma konum hatası ve toparlanma süresini ölç. GI ve gölge tekniği değişecekse seçenekleri sun. Ön koşullar L03, L06, Q02.
- [ ] **Q05 Eş koşullarda görsel tercih** · Öneri · D03 gelince ayarsız deneyle aynı içerik ve ışık deneyini ayır. Sabit kare ile hareketi kör ve rastgele sırada değerlendir. Görsel ödünleri, katılımcı sayısını, beraberlikleri ve kare sürelerini yayımla. Ön koşullar D03, Q02, Q03.

### Sabit kalitede kare bütçesi · 0/5

- [ ] **H01 Canlı sunum ve takılma kaydı** · Öneri · Aynı sürüm ve rotada Mac ve Chrome için ısınma, ilk görüntü, p50, p95, p99, kaçan yenilemeler ve bellek tepesini kaydet. Gerçek sunum aralığını GPU bekleyen turdan ve GPU profilinden ayrı tut. Ön koşullar D05, W06.
- [ ] **H02 Turna yansımasının güncelleme maliyeti** · Öneri · Kamera odağı, kuş pozu ve sabit yüzeyleri tek tek dondurarak güncellenen yansıma yüzlerini say. Deneyi tam içerikle doğrula. Mevcut yöntemde gereksiz güncellemeyi azaltırken hareketli yansımada donma ve boşluk oluşmamalı. Ön koşullar H01, Q02, N02.
- [ ] **H03 Ormanda görünmeyen opak yüzeyler** · Öneri · Göl, nehir, koy ve vadide arazi, kaya, gövde ve yaprağın maliyetini ayrı ölç. Ana kameranın gizli yüzeylerini güvenli ele. Su, gölge, ani kamera dönüşü ve ince ayrıntıları aynı rotada denetle. Ön koşullar H01, Q02, P11.
- [ ] **H04 Model yükleme ve bellek sınırı** · Öneri · Soğuk ve sıcak açılışta dosya, çözme, GPU yükü ve bekleme zamanını ayır. Vadide iki yönde 10 tur sonrası bellek büyümesi, iptal edilen istekler ve en uzun durmayı kaydet. Ön koşullar H01, B02, P07.
- [ ] **H05 Eşit görüntü maliyeti** · Öneri · Aynı cihaz, çözünürlük, malzeme, kamera, yük ve güç altında karşılıklı kalite ve maliyet eğrileri çıkar. Yeniden ölçekleme, ışın izleme ve kare üretimini kaydet. Eşleşmeyen koşullarda üstünlük ilan etme. Ön koşullar Q05, H01.

### İnsanlar ve yapay zekâ ajanları · 0/5

- [ ] **AI01 Yardımsız görev karşılaştırması** · Öneri · Yeni görevlerde Luma ve Three.js için ilk çalışan kare, süre, düzeltme ve yan etkiyi ölç. İnsanları ve ajanları ayrı raporla. Desteksiz görevi başardık sayma. Aynı görevleri uygun UE5 aracı olduğunda tekrarla. Ön koşullar U01, U02.
- [ ] **AI02 Sürümlü tanılar ve sahne envanteri** · Öneri · Tiplerden üretilen yetenek listesi, dosya ve satır bilgili hata, canlı nesne, varlık ve kare kimliği aynı revizyonu göstermeli. Yükleme, betik ve sıcak yenileme hatalarını iki platformda sına. Ön koşullar T02, S02.
- [ ] **AI03 Salt okunur yerel MCP** · Öneri · Mimari ve ana kütüphane onayından sonra geliştirme ortamında sahneyi, eksik varlıkları, son hatayı, görüntüyü ve kare süresini aynı revizyondan sun. Eski veriyi işaretle. Oyuncu paketine sunucu ekleme. Ön koşullar AI02, P02.
- [ ] **AI04 Geri alınabilen ajan düzenlemesi** · Öneri · Editörle ortak kimlikler kullan. Önizleme, onaylı değişiklik ve geri alma sırasında kullanıcı düzenini koru. Eski revizyonu reddet, yinelenen isteği bir kez uygula. Başarısız denemede sahne ve dosya aynı kalmalı. Ön koşullar AI03, UI03.
- [ ] **AI05 Ajanın sonucu kendisinin doğrulaması** · Öneri · Yeni oturumda hata bulma, değişiklik, görüntü ve süre kıyası, gerekirse geri alma döngüsünü MCP açık ve kapalı sına. Kullanıcı müdahalesi, maliyet ve yanlış başarı bildirimlerini say. Ön koşullar AI01, AI04, Q02, H01.

### Oyun ve proje üretimi · 1/8

- [x] **U03 B · Ürün parçası seçimi ve boya** · CPU ışın testi ve scene.pick() ile kaput, ön cam, kapı ve boşluk ayırt edildi. Sürüklemede boya yok. Ortak malzemeyi kullanan kapı ile ikinci otomobil kırmızı kaldı. Metal ve WebGPU’da geri alma, altı eşlenmiş kare, çizim, bellek ve yükleme kaydedildi. Ön koşullar U02, M01. [README.md](output/picking/README.md) · [pair.png](output/picking/pair.png) · [web.png](output/picking/web.png) · [browser.json](output/picking/browser.json) · [parity.tsv](output/picking/parity.tsv) · [stats.tsv](output/picking/stats.tsv) · [colors.tsv](output/picking/colors.tsv) · [clicks.tsv](output/picking/clicks.tsv) · [bench.tsv](output/picking/bench.tsv) · [car.ts](game/car.ts) · [picking.rs](src/picking.rs) · [renderer.rs](src/renderer.rs) · [scene.rs](src/scene.rs) · [engine.ts](ts/engine.ts) · [picking_check.rs](examples/picking_check.rs) · [check-picking.mjs](scripts/check-picking.mjs) · [replay-picking.mjs](scripts/replay-picking.mjs) · [PARITY.md](roadmap/PARITY.md)
- [ ] **U07 Seçim B · GPU ile parça kimliği** · Öneri · Aynı model ve glTF düğümü kimliğini kullan. Kesikli saydamlık, hareketli model, uzak LOD ve cam seçimini CPU ile karşılaştır. Okuma gecikmesini ve sahne değişiminde eski sonucu atmayı ölç. Yöntem ve olası TS değişimi için ayrı onay al. Ön koşullar U03. [PARITY.md](roadmap/PARITY.md)
- [ ] **U04 C · Çarpışmalı karakter ve takip** · Onay bekliyor · Hareket için A onaylandı. Çam Geçidi, kinematik kapsül ve takip kamerası Boşluk ile iki hedefte çalışıyor. Oyun API’si için A1 tek çağrı veya A2 ayrı kamera kararını bekle. Seçimi örneğe bağla, hatalı kullanımı ve sıcak yenilemeyi sına. U08 dinamik gövde ayrıca değerlendirilecek. Ön koşullar U03, R02, B03. [PARITY.md](roadmap/PARITY.md) · [PHYSICS.md](roadmap/PHYSICS.md) · [README.md](output/character/README.md) · [walk.mp4](output/character/walk.mp4) · [orbit.mp4](output/character/orbit.mp4) · [editor.png](output/character/editor.png) · [metal.png](output/character/metal.png) · [web.png](output/character/web.png) · [motion.tsv](output/character/motion.tsv) · [orbit.tsv](output/character/orbit.tsv) · [input.json](output/character/input.json) · [timings.tsv](output/character/timings.tsv) · [checks.txt](output/character/checks.txt) · [walker.md](assets/animation/walker.md) · [walker.mjs](scripts/walker.mjs) · [character.rs](src/physics/character.rs) · [follow.rs](src/follow.rs) · [footing.rs](src/skin/footing.rs) · [walk.ts](game/walk.ts) · [walk-motion.mjs](scripts/walk-motion.mjs)
- [ ] **U08 Karakter B · Dinamik gövde** · Öneri · Aynı giriş ve CharacterPose verileriyle kuvvet, itme ve hareketli platformları karşılaştır. Duvar, eğim ve basamak testlerini merkezde ve 100 km’de tekrarla. Kinematik davranışı ve kamera uyumunu koru. Uygulama için yeniden onay al. Ön koşullar U04. [PHYSICS.md](roadmap/PHYSICS.md)
- [ ] **U05 Oynanabilir orman gezintisi** · Öneri · Tek projede açılış menüsü, yürüme, göl kıyısında nesne seçimi, animasyon, adım sesi ve kayıttan dönüşü birleştir. Aynı TS oyununu Mac ve tarayıcıda 10 dakika kesintisiz dene. Ön koşullar U04, UI02, N03, S01.
- [ ] **J01 Bağımsız oyun projesi ve paket** · Öneri · Yeni projeyi motor kaynaklarındaki sahne listelerini değiştirmeden yarat. Yalnız gerekli varlık ve lisansları paketle. Temiz bir Mac ve tarayıcıda kur, çalıştır ve eksik dosya hatasını denetle. Ön koşullar C04, AI02.
- [ ] **J02 Özel davranış ve görsel genişletme** · Öneri · Çekirdeği çatallamadan bir yerel ışık, bir özel malzeme ve bir parçacık efekti kullanan dış örnek oluştur. Kararlı sınırları, desteklenmeyen cihazları ve performans etkisini tanımla. Mimari ve TS kararı önce gelir. Ön koşullar J01, Q04.
- [ ] **J03 Üretim kapsamının ikinci değerlendirmesi** · Öneri · İki bağımsız oyun projesinde navigasyon, ağ, sinematik zaman çizelgesi, çökme tanısı ve içerik üretimi açıklarını sırala. Her başlıkta mevcut çözüm, yeni uygulama, maliyet ve lisansı karşılaştır. Ön koşullar U05, J01.
