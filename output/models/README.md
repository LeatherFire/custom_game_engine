# Q03-B · Dış modeller ilk denemede nasıl göründü?

20 Aralık 2026 · [Karşılaştırmalı galeri](index.html) · [Kaynaklar, lisanslar ve özetler](sources.md) · [JSON kayıtları](results.json) · [Rüzgâr](wind.md) · [Kararlar](../../roadmap/MODEL-CHECK.md)

> Bu galeri Q03-B anındaki ilk ölçümü saklar. [M06-C karşılaştırmasında](../scattering/index.html) mandalina ve saksı bitkisinin geçirgenlik dokuları artık kullanılıyor. [Güncel sınırlamalar](../scattering/README.md)

**12 modelden 10’u iki hedefte de çizildi.** Altı modelde ilk bakışta sorun gözlenmedi. İki model uyarılarla açıldı. İki modelin açılması gerekçesiyle birlikte durduruldu. Kalan iki modelde yükleyici uyarı vermedi ama görüntü ayrıca incelenmeli. Bu son grubu doğrulanmış bozulma olarak saymadık. Uzantı ve sınır durumlarını özellikle içeren bu küçük seçki rastgele bir modelin başarı olasılığını göstermez.

Sketchfab kökenli mandalina ve kehribar ile tilkinin hareket verisini içeren Khronos sürümlerini kullandık. KayKit ve Poly Haven’dan da doğrudan örnekler aldık. Yayımlanan 24 dosyanın baytları korundu. Kaynak modeller deneme dizininde kalır. Ekran görüntüleriyle birlikte [yapımcı ve lisans kayıtlarını](sources.md) koruyun.

## Kendi dosyanı kontrol et

Modeli ve yan dosyalarını klasör yapısını koruyarak proje kökündeki `assets/` altına yerleştir. Örnek dosya yolunu değiştirerek çalıştır.

```sh
npm run --silent model:check -- assets/sample.glb
```

Komut JSON döndürür. GPU gerekmez. Hata kodu 2 açmayı engelleyen bir sorun olduğunu gösterir. Uyarı içeren dosyada da çıkış 0 olabilir. `issues` dizisinde sorunlu alan, varsa düğüm ve malzeme, açıklama ve önerilen düzeltme var. Örneğin [eksik dokuda](index.html#missing) `RESOURCE_MISSING` kodundan `Pano` düğümüne, `Yüzey` malzemesine ve `/images/0/uri` alanına ulaşılabilir. Bu komut dosyayı değiştirmez. GPU alanları çizimden sonra eklenir.

## İlk görüntüler ve model belleği

| Model | Metal ms | WebGPU ms | Doku KiB | Geometri KiB | Gözlem ve gerekirse elle yapılacak işlem |
|---|---:|---:|---:|---:|---|
| [Mandarin Orange](index.html#orange) | 163,8 | 338,6 | 28.672,0 | 2.237,2 | Uyarı. Renkli ışık geçirgenliği ve örnekleme ayarlarını kontrol et. M06 adayı. |
| [Mosquito in Amber](index.html#amber) | 494,2 | 1.060,1 | 240.298,7 | 1.160,6 | Görsel risk. Böcek zor seçiliyor. Başka açıdan ve kaynak görüntüyle kırılmayı incele. |
| [Fox](index.html#fox) | 94,1 | 91,4 | 5.461,3 | 91,1 | Görsel risk. Uzunluk yaklaşık 155 m. Kadraj uzakta, atmosfer baskın. Kaynak birimini doğrula. |
| [Diffuse Transmission Plant](index.html#plant) | 171,9 | 314,6 | 40.960,0 | 2.958,6 | Uyarı. Yaprak damarları görünüyor. Renkli geçirgenlik, yerel ışık, örnekleyici ve iskeletsiz animasyon eksiklerine bak. |
| [Negative Scale Test](index.html#scale) | 45,4 | 58,7 | 2.730,8 | 354,5 | İşaretler ve yüz yönleri tutarlı. İşlem gerekmedi. |
| [Normal Tangent Mirror Test](index.html#normal) | 142,8 | 177,9 | 65.536,0 | 255,4 | Aynalı normal ve teğetlerde kabartma görünüyor. İşlem gerekmedi. |
| [Multi UV Test](index.html#uv) | — | — | — | — | Hata. Aynı malzemenin renk ve emisyon dokuları ayrı UV kümelerinde. Tek kümeye aktarılmış bir kopya gerekir. |
| [Alpha Blend Mode Test](index.html#alpha) | 212,8 | 551,0 | 96.938,7 | 7,3 | Üç eşik, geçişli alfa ve opak yüzey ayrılıyor. İşlem gerekmedi. |
| [Box · Draco](index.html#draco) | — | — | — | — | Hata. Zorunlu Draco için çözücü yok. Sıkıştırmasız geometri içeren sürümü kullan. |
| [Avocado](index.html#avocado) | 133,1 | 284,9 | 65.536,0 | 24,6 | Çekirdek, kabuk ve iç yüzey ayrılıyor. İşlem gerekmedi. |
| [Armchair](index.html#chair) | 75,9 | 61,8 | 5.461,3 | 25,5 | Dış tampon, doku ve minderler görünüyor. İşlem gerekmedi. |
| [Wooden Stool 01](index.html#stool) | 94,4 | 131,0 | 16.384,0 | 618,9 | Alt klasörden ahşap dokuları geldi. İşlem gerekmedi. |

Süreler çizilen 10 farklı modelde ortanca **Metal 138,0 ms**, **Chrome WebGPU 231,4 ms**. En büyük doku yükü kehribarda yaklaşık 234,7 MiB. Başarısız yüklemelerin tanıya kadar süreleri JSON’da saklı. Galeride ilk kare süresi boş bırakıldı.

- M3 Pro, 768 × 512, Quality, panel kapalı. Harici güç bağlıydı. Pil ve arka plan yükü sabitlenmedi. Her dosyada bir ilk kare ölçüldü. M1, 1080p60 ve UE5 karşılaştırması açık.
- [Sahne](../../scripts/models/scene.ts) yalnız `scene.model(path)` çağrısıyla özgün ölçek ve dönüşümleri kullanır. Model sınırları kadrajı belirler. 45° dikey görüş açısı, aynı bakış yönü, varsayılan ışık. Elle ayar, klip seçimi, model dönüşümü yok. Aynı TypeScript paketi iki oyuncuya verildi.
- [Metal](../../examples/model_check.rs) için ilk paket ile GPU kuyruğu tamamlanması arasındaki süre ölçüldü. [WebGPU](../../scripts/models/browser.mjs) yerel HTTP, yan dosyaları bekleyen ara adımlar ve son GPU beklemesini içerir. Cihaz açılışı, doğrulayıcı, kamera hazırlığı, betik derlemesi ve PNG kaydı hariç. Ön inceleme disk önbelleğini ısıtır. Süreler uygulamanın sıfırdan başlatılmasını veya sürekli FPS’yi ölçmez.
- `geometryBytes` yüklenen köşe ve indis tamponlarını, `textureBytes` malzeme dokularını ve küçük doku seviyelerini toplar. İki platformun değerleri eşit. Geçici CPU verisi, sürücü hizalaması, iskelet verisi ve ortak çizim hedefleri hariç. Bu kapsam toplam GPU belleğini vermez.
- Renk ve ışık yayma dokuları sRGB, normal ve malzeme verileri doğrusal olarak kayda geçti. [Rapor](results.json) UV, teğet, normal, alfa, ölçek, sıkıştırma ve uzantı kullanımını içerir. On çiftin RGB kanal başına ortalama mutlak farkı 0–255 aralığında en fazla 0,0152, tek kanaldaki en yüksek fark 17. İki hedefin aynı yanlışı yapması mümkündür. Karar ilk karelerin görsel incelemesine dayanır. Eşlenmiş bir sanatçı referansı yok.
- Mandalina ve yaprak için [KHR_materials_diffuse_transmission](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_diffuse_transmission/README.md) eksik. Renkli ışık geçişi M06 önerisi. Kehribardaki farklı UV kümeleri ayrı malzemelerde kullanılabiliyor. Çoklu UV kontrolü tek malzemenin iki ayrı koordinat kümesine ihtiyaç duymasını sınıyor.

## Model sayısına dahil edilmeyen kontroller

[Khronos doğrulayıcısı](https://github.com/KhronosGroup/glTF-Validator) 12 özgün modelde toplam 0 hata, 11 uyarı, 22 bilgi, 9 ipucu üretti. Luma her iki hedefte aşağıdaki dört [yapay örneği](../../scripts/models/fixtures.mjs) doğru ayırdı.

| Örnek | Khronos hatası | Luma kodu | İlgili yer |
|---|---:|---|---|
| [Yan doku eksik](index.html#missing) | 1 | `RESOURCE_MISSING` | Pano, Yüzey, missing.png |
| [Malzeme indisi 42](index.html#index) | 1 | `INVALID_INDEX` | Pano, ilk geometri parçası |
| [Zorunlu uzantı](index.html#required) | 0 | `UNSUPPORTED_REQUIRED_EXTENSION` | Yüzey, KHR_materials_unlit |
| [Bozuk PNG](index.html#corrupt) | 1 | `TEXTURE_DECODE` | Pano, Yüzey, doku 0 |

[Aynı bitkiye iki ad](wind.md) verdik. `fern.glb` ile Frond rüzgârı ve dört ek ayrıntı seviyesi seçildi. `specimen.glb` ile ikisi de kapandı. Yükleyici artık bu bağımlılık için uyarı verebiliyor. Davranış değişmedi. 32. görünür karede [Metal özgün](frames/fern-metal-31.png), [Metal yeni ad](frames/specimen-metal-31.png), [WebGPU özgün](frames/fern-web-31.png) ve [WebGPU yeni ad](frames/specimen-web-31.png) karşılaştırılabilir. Web’de yükleme sırasında ek adımlar olduğu için hareketi her platformda kendi içinde karşılaştır. Zaman içinde iki kare arasındaki tüm değişimi rüzgâra bağlama.

## Mevcut sahnelerin kontrolü

Testlerde 227 Rust birim testi, ayrıca 35 donanım testi ve 87 JavaScript testi geçti. Oyuncu ve editör uygulamalarının imzaları denetlendi. Kehribar iki hedef için yeniden paketlendi. `npm run test:platform -- --scene car` ve ardından `npm run test:platform -- --no-build` beş sahnede 37’şer adımda toplam 185 Metal ve WebGPU görüntü çiftini karşılaştırdı. 1920 × 1080 çözünürlükte [kare sırası kontrolü](../../scripts/check-platform.mjs) geçti.

| Sahne | Ortalama RGB farkı, 0–255 | Hareket farkı |
|---|---:|---:|
| Küp ve küre | 0,021068 | 0,039601 |
| Fener | 0,017506 | 0,033293 |
| Doğa | 0,075795 | 0,141729 |
| Cam atölyesi | 0,041347 | 0,077589 |
| Otomobil | 0,019785 | 0,037360 |

Bu karşılaştırma aynı sürümün iki platformunu kapsıyor. Önceki sürümle performans farkı ölçülmedi.

## Tekrarlama

Node 25, proje bağımlılıkları, Chrome, Rust WASM hedefi ve projedeki `.tools/wasm-bindgen` ile depo kökünde çalıştır. [Kilit dosyası](../../scripts/models/validator/package-lock.json) yalnız geliştirme alanına kurulur. İlk indirmede internet gerekir.

```sh
mkdir -p .tools/q03/validator
cp scripts/models/validator/package*.json .tools/q03/validator/
npm ci --ignore-scripts --prefix .tools/q03/validator
node scripts/models/corpus.mjs
node scripts/models/corpus.mjs --verify
npm run test:models
```

Her tur yeni bir `.tools/q03/run-…` dizini açar. [İnceleme betiğindeki](../../scripts/models/report.mjs) yargıları yeni görüntülerle kontrol et. Süre ve tabloyu güncelle. Yalnız gözden geçirilmiş turu aşağıdaki komutlarla kaydet. `DIZIN` yerine koşunun yazdığı dizini kullan.

```sh
node scripts/models/report.mjs --reviewed DIZIN
node scripts/models/gallery.mjs
npm run check
```

Son komut internet veya GPU kullanmadan kayıt, kaynak özeti, PNG ve galeri tutarlılığını denetler. Yeni gözlem yapmaz. [Q07 için](../../roadmap/MODEL-CHECK.md) kaynak ve yan dosya özetleri ile tanılar `sourceRecord` içinde. `derivative` boş. [AI02](../../roadmap/DIAGNOSTICS.md) bu tanıyı canlı sahne sürümüyle eşleştirme önerisidir.
