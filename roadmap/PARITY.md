# U01 · Luma ve Three.js ile neler yapılabiliyor?

15 Aralık 2026 · [Etkileşimli rapor](../output/capabilities/index.html) · [58 satır ve kanıtları](../output/capabilities/README.md) · [Yol haritası](../ROADMAP.md)

Önce **A** ile üç kullanım örneğini inceledik. Ardından **B** ile bu adımları daha geniş bir kataloğa yerleştirdik. Luma’da bir ürünü göstermek ve sinematik doğa sahnesi kurmak mümkün. U02 ile oyun kodu artık hareketi ve tıklamayı okuyabiliyor.

## U02 · Ortak giriş tamamlandı

**A1 onaylandı.** [Giriş Deneyi’nde](../output/input/README.md) ve aynı TypeScript sahnesinin web sürümünde seçim menüsünü kullan. `input.move`, `input.pointer`, `input.clicked` ve `input.dragging` mevcut `frame.input` içinde okunur. Sürükleme farkları, yakınlaştırma ve ok ekseni korunur. Her karede tek oyun çağrısı ve tek komut paketi vardır. [Uygulama örneği](../game/input.ts) ve [hareket kaydı](../output/input/controls.mp4) aynı küreyi gösterir. Olay başına yeni bir JS çağrısı eklemeden mevcut giriş yolu genişletildi. Yeni bağımlılık eklenmedi.

## U06 · Adlandırılmış eylemler

[Klavye ve kumanda deneyi](../output/workbench/README.md#tuşları-ve-kumandayı-değiştirme) · [Kayıt denetimi](../scripts/vehicles/input-report.mjs)

A2 için onaylanan A ile eylemler oyunun `Game.json` dosyasında, `input` bölümünde tanımlanır. **Proje → Girdiler** veya sahnede **İçerik → Girdiler** ile ekle, değiştir ve kaydet. Yeni eşleme sonraki oynatmada veya yeni pakette geçerlidir. Eski A1 hareketi, işaretçi ve fareyle bakış korunur. Sahne değiştirmeyi harf veya rakam tuşlarına bağlama.

```json
{
  "input": {
    "reset": [{ "source": "KeyR" }, { "source": "PadY" }],
    "steer": [
      { "source": "KeyA", "scale": -1 },
      { "source": "KeyD" },
      { "source": "PadLeftX", "deadZone": 0.13 }
    ]
  }
}
```

[TypeScript](../scripts/vehicles/regent.ts) ve [Rust](../scripts/vehicles/regent.rs) güncellemesinde `input.pressed("reset")` bir kez basmayı, `held` tutmayı, `released` bırakmayı, `value("steer")` −1 ile +1 arasındaki ekseni verir. Aynı karede kısa bir basıp bırakma iki kenarı da verir. Tanımsız eylemler sıfır veya yanlış döndürür. Aynı yöne birden çok cihaz komut verirse en güçlü değer seçilir. Ters yönler birbirinden çıkarılır. Odak kaybı ve duraklamada basılı durumlar temizlenir.

Tuşları yazarken oyuna ikinci bir liste gömmeyin. TS ve Rust için `input.bindings("steer")` birden fazla aygıt bağlandığında bile tüm tanımları sırayla verir. Her kayıtta `source`, `scale`, TS için `deadZone` ve Rust için `dead_zone` bulunur. Varsayılan çarpan 1, ölü bölge 0. Bağlantı yoksa liste boştur. [TS ipuçları](../scripts/vehicles/hints.ts) ve [Rust ipuçları](../scripts/vehicles/hints.rs) her yön için birincil atamayı gösterir. Sadece kumanda atandıysa çubuk veya düğme görünür. Hangi aygıtın en son kullanıldığını otomatik saptama bu kapsamın dışında.

[Kaynak adları ve sınırlar](../src/actions.rs) iki hedefte ortaktır. 64 eylem, her birinde 1–12 benzersiz giriş. `scale` sıfır hariç −1…1, `deadZone` 0…0,95. Eşik dışında kalan aralık yeniden ölçeklenir. Apple GameController genişletilmiş profili ile tarayıcının ilk bağlı standart Gamepad profili aynı 17 düğme ve dört eksen sırasını izler. Chrome’da otomatik denemede fiziksel tuş olayları ve sentetik kumanda verisi kullanıldı. Gerçek bir kumandayla bağlantı ve titreşimli geri bildirim doğrulanmadı.

[Sürüş eşlemeleri](../scripts/vehicles/bindings.mjs) yalnız örnek varsayılanlarıdır. Bir proje kendi adlarını seçebilir. D1 editöründe **Oynat** yerleşik sürüş önizlemesi için bu örnek adlarını okur. Özel eylemlerini işleyen kendi programını **Kod → Çalıştır** ile dene. **+ Sürüş** yalnız eksik adları [ortak tanımdan](../scripts/vehicles/driving.json) ekler. Daha önce atanmış tuşları değiştirmez. `input` hiç tanımlanmamış eski projelerde editör WASD ve okları kullanır. Boş `input` dâhil açık bir eşlemede eksik eylemler devre dışıdır.

## U03 · Tıklanan parçayı seçmek ve boyamak

**A onaylandı ve uygulandı.** Tıklama anında CPU, kameradan çıkan ışının en yakın üçgenini bulur. [Otomobil örneği](../game/car.ts) güncelleme içinde `scene.pick()` çağırır. `hit.model` ve `hit.node` birlikte kimliktir. `hit.part` adı verir. `hit.setColor('#005fb8')` yalnız o parçayı boyar. `hit.setColor(null)` ilk rengi geri getirir.

Mevcut glTF yükleyicisini genişlettik. Parçaları aynı malzeme içinde toplarken özgün aralıklarını saklıyoruz. Böylece boyanmamış bir otomobil için her düğümü ayrı çizme masrafı yok. Seçilen aralığın iki yanındaki parçalar gruplarını korur. [İki araç deneyinde](../output/picking/README.md) model çizimleri 23 → 26 → 23 oldu. Aynı modelin ikinci örneği seçim geometrisini paylaşır. Girişte olay başına yeni bir JS çağrısı yok. Yeni ana kütüphane eklenmedi.

**U07 · B için ayrılan yol.** GPU görünür parça kimliğini verebilir. [PickId](../src/picking.rs) model ve düğüm numarasını, ışın hesaplamasından bağımsız olarak isme ve TS sonucuna dönüştürür. İleride ekranda çizilen LOD, dokudaki saydam delikler ve iskelet pozları için GPU ile karşılaştır. Camın ilk yüzeyi seçilebilmeli. Okuma gecikmesini, sahne değişiminde eski sonuçların atılmasını ve bellek maliyetini ölç. B ayrı bir karar olarak duruyor.

## U04 · Çarpışmalı karakter ve takip kamerası

**Hareket için A onaylandı.** [Çam Geçidi](../output/character/README.md) yerleşik karakter, Rapier kinematik kapsülü, zemine uyarlanan botlar ve engellerden kaçınan kamera ile oynanabiliyor. [Dinamik gövde B](PHYSICS.md) U08 olarak kaydedildi. Mevcut ölçümler yalnız kinematik yola ait.

**TS için A1 onaylandı.** `scene.character({ position: [0, 0, 0] })` karakteri ayak noktasında oluşturur. Yürüyüş, WASD, fareyle bakış ve yumuşak takip birlikte açılır. Geometri yoksa `scene.character()` tek başına da çalışır. [Boş sahnede üç çift kare](../output/character/empty.tsv) karşılaştırıldı. Kendi zemin ve engellerinde `body: 'fixed'` kullan. A2 ile kamera ve karakteri ayrı yönetme seçeneği uygulanmadı.

[TS testleri](../ts/engine.test.mjs) geçersiz konum, ikinci oyuncu, elle kamera çakışması ve yanlış zamanda oluşturmayı kapsar. [JavaScriptCore](../src/script.rs) sıcak yenileme ve basamak çıkmayı, [Chrome girişi](../output/character/input.json) WASD, sürükleme ve tuş bırakmayı sınar. N03 otomatik animasyon geçişleri, U06 tuş eşleme ve [V2 deneyleri](V2.md) bağımsız başlıklar.

## A · Üç kullanım örneği

| Amaç | Hazır | Kısmi | Eksik | İlk açık |
|---|---:|---:|---:|---|
| [Ürün görüntüleyici](parity/product.mjs) | 5 | 2 | 1 | Seçim ve boya hazır. Parçayı adıyla arayıp ayrı döndürme eksik. |
| [Oynanabilir karakter](parity/character.mjs) | 6 | 3 | 0 | Yerleşik karakterde duvar teması ve takip hazır. Koşu, genel klip seçimi ve adım sesi açık. |
| [Doğa gezintisi](parity/nature.mjs) | 6 | 2 | 2 | Kamera rotası, su, bitki, sis ve ses var. Gölde yürüyüş eksik. Göl ve nehir ayrı sahneler gerektiriyor. |
| **27 adım** | **17** | **7** | **3** | Her adım bir kez sayıldı. |

### Ürün · Boyayı hangi parça paylaşıyor?

[Otomobilde](../game/car.ts) kaput ve sol kapı aynı boyayı kullanıyor. [Three.js deneyi](../scripts/probe-product.mjs) Chrome’da aynı GLB’yi [GLTFLoader](https://threejs.org/docs/pages/GLTFLoader.html) ile açtı. Aynı kamera ve 1920 × 1080 alanında kaputa isabet eden bir piksel bulup Playwright ile tıkladı. [Raycaster](https://threejs.org/docs/pages/Raycaster.html) en yakın kesişimde `BodyHood` parçasını buldu. Yalnız onun malzemesini kopyaladık.

[Deney kaydında](../output/capabilities/product.json) (543, 709) noktasında kaputun rengi `#970a05` değerinden `#005fb8` değerine geçti. Kapının rengi `#970a05` kaldı. Deney tarayıcıdaki Three.js nesnelerini denetledi. Yeni boya ile görüntü çizilmedi. Luma’da [yükleyici](../src/mesh.rs) uyumlu parçaları malzemeye göre birleştiriyor. U03’te [aynı pikselde](../output/picking/clicks.tsv) kaputu seçtik. [İkinci otomobilin kaputu ve ilk otomobilin kapısı](../output/picking/pair.png) kırmızı kaldı. Düğümü yalnız adıyla aramak hâlâ eksik. [Three.js seçim örneği](https://threejs.org/examples/webgl_interactive_cubes.html) bu etkileşimi incelemek için yararlı.

### Karakter · Hangi parçalar gerçekten çalışıyor?

[Fizik Atölyesi](../output/physics/workshop/README.md) kutu, küre ve engelleri doğruluyor. [Turna Göleti](../output/transitions/README.md) iki klip arasındaki geçişi, [ses deneyi](../output/sound/README.md) kanat sesinin klibi izlemesini doğruluyor. [Çam Geçidi](../output/character/README.md) bunlara basamak, duvara dayanma, kayma, ayak uyarlaması ve takip kamerası denetimini ekliyor. Three.js tarafında [hareket ve çarpışma](https://threejs.org/examples/games_fps.html) ile [iskeletli kliplerin karışımı](https://threejs.org/examples/webgl_animation_skinning_blending.html) ayrı örnekler. Oynanabilir bir karakter için uygulamanın bu parçaları birleştirmesi gerekiyor.

### Gezinti · Aynı sahnede neler var?

[Orman Gölü](../output/water/README.md) su, gökyüzü, bitkiler ve kamera efektlerini birlikte çalıştırıyor. [Vadide](../output/streaming/README.md) yakın yüzey ayrıntıları bölgesel yükleniyor. [Gölette](../output/sound/lifecycle/README.md) su ve rüzgâr sesi birlikte çalıyor. Tek bir kesintisiz yürüyüşte tüm bunlar henüz ölçülmedi. Three.js’in [WebGPU okyanus örneği](https://threejs.org/examples/webgpu_ocean.html) hareketli su ve gökyüzü yansımasını gösteriyor. Nehir ve gölün doğal birleşimi ayrıca tasarlanmalı.

## B · Yedi başlıkta 58 özellik

[Katalog](parity/catalog.mjs) 27 adımı birer kez kullanıyor ve 31 özellik ekliyor. **30 hazır, 13 kısmi, 15 eksik.** Sahne ve geometri, dosya ve malzeme, kamera ve etkileşim, ışık ve görüntü, doğa ve büyük dünya, hareket ve fizik, ses ve dağıtım incelendi. Senaryolar dışında üst nesneye bağlama, özel geometri, hareketli doku, morf hedefleri ve tekil ses denetimi gibi açıklar da var.

F15 için [native editör](../output/placement/README.md) eksen tutamaçlarını ve yerleştirmeyi hazır sahnelerde sunar. F17 için [nokta ve spot ışıklar](../output/lights/README.md) ve [isteğe bağlı gölgeleri](../output/local-shadows/README.md) iki hedefte oyun kodundan denendi.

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

`npm run parity` iki rapor dosyasını üretir. [Denetim](../scripts/parity.mjs) kimlikleri, kanıt dosyalarını, örneklerin tiplerini, ilk TS komut paketlerini ve görüntü özetlerini sınar. 36 örnek bağımsız kurulur. GPU veya ses sistemi bu kısa örneklerin parçası değildir.

Yeni ölçüm için [Mac ve web araçlarını](../GUIDE.tr.md#doğrulama) hazırla. Aşağıdaki komutlar önce ayrı bir klasöre yazar. Sonuçları gözden geçirmeden kayıtlı ölçümlerin üstüne yazma.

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

[Deniz C](SEA.md), [okyanus C](OCEAN.md) ve [ses kontrolü B](SOUND.md) ileride ayrı değerlendirilecek.

## U05 · Orman gezintisi

**26 Aralık 2026 · U05-B, K1 ve H1 onaylandı.** Tek bağımsız TypeScript oyununda menü, yürüme, göl kıyısında seçim, animasyon, adım sesi ve kayıttan dönüşü birleştir. Metal ve WebGPU’da onar dakika sürekli oyna. Açılışı, geçişleri ve yükleme sonrası durumu denetle. Üçüncü işarette gezgin selam verir. Tekrar oyna ve kaldığın yerden devam et ayrı işlemlerdir.

- **A · Kısa yürüyüş.** Tek kıyıda işaretli bir nesneyi bul ve başlangıç noktasına dön. İlerleme için tek kontrol noktası.
- **B · Kıyı rotası.** Seçildi. Menüden başla, üç işareti sırayla bul, gezginin selamıyla görevi tamamla. Son işaretten devam et. U04’ün mesafeye bağlı karakterini, N03’ü ayrı gezginde, mevcut seçim ve sesi kullan. Kayıt ve hızlı yeniden başlatma sınanır.
- **C · Serbest keşif.** Birden fazla rota, envanter ve birden çok kayıt ekle. İçerik ve veri yönetimi için ayrıca tasarım gerekir.

[Kıyı Nöbeti](../output/trail/README.md) ile B uygulandı. Yeniden açılıştan sonraki etkin süre Metal’de 629,3 ve WebGPU’da 612,1 saniye. İki ortamda da kayıt yükleme, silme, bozuk veri ve yazma hatası sınandı. Ölçüm tek Apple M3 Pro üzerinde yapıldı.

### U05 · Oyun API’si

- **K1 seçildi.** `scene.save.read()`, `write(veri)`, `clear()` ve `status` tek küçük JSON nesnesi için. Başlangıçta oyuna ait kayıt okunur. Uygulama başarılı kareden sonra yazar ve sonraki karede sonucu iletir. Mac’te Application Support, tarayıcıda aynı kaynak ve Game.json kimliği kullanılır. K2 adlandırılmış birden çok yuva gerektiriyor. `scene.state` sıcak yenilemeye özel kalır.
- **H1 seçildi.** `scene.character()` çağrısı önceki tamamlanmış fizik adımından `position`, `distance` ve `grounded` okuyan, `reset(konum)` ile aynı oyuncuyu yeniden yerleştiren denetleyiciyi verir. Eski çağrı biçimi korunur. H2’de her başlatmada tüm sahneyi kurmak gerekir.
- **S1 seçildi.** U05’ten sonra [J07 geliştirici önizlemesi](../output/preview/README.md) ayrı bir sürüm olarak doğrulandı. J06’nın native proje yöneticisi kapsam dışı.

[İskele deneyi](../output/animator/README.md) dur-kalk sırasında ayak kaymasını ölçüyor. Hareketle eşleme ve genel ayak sabitleme için ayrı bir karar gerekecek.
