# H08 · Çam Geçidi’nde bölgesel yenileme

15 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome 159.0.8154.59 · 1920 × 1080 Quality

[Canlı karşılaştırma ve görüntü ayırıcısı](index.html) · [H09 teşhisi](../regions/README.md) · [Teknik karar](../../ARCHITECTURE.md#h08--bölgesel-yenileme)

**H08 ile geçişten sonraki kare daha düzenli geliyor.** Önceki H07, yürüyüş boyunca yeni bir bölgeye girince sabit yüzeylerin tamamını yeniden çiziyordu. H08 önceki bölgeyle ortak yüzeyleri koruyor. İçeri giren şeritleri ve düzenlenen nesnelerin etkilediği kısmı yeniliyor. Korunan yüzeylerin ışığı ve gölgeleri yeniden hesaplanıyor. Karakter her karede güncel pozuyla çiziliyor.

## Canlı oynanış

Her sütunda önce H07, sonra H08 var. [12 tur](timings.tsv) iki platformda ayrı ayrı birleştirildi. Süreler milisaniye cinsinden.

| Platform | FPS | Ortalama ms | p99 ms | En uzun ms | 30 ms üzeri aralık |
|---|---:|---:|---:|---:|---:|
| Metal | 50,84 → **51,47** | 19,67 → 19,43 | 25,00 → 25,00 | 33,33 → **41,67** | 13 → **4** |
| Chrome WebGPU | 48,86 → **49,67** | 20,47 → 20,13 | 33,33 → 28,50 | 41,70 → 33,53 | 48 → **14** |

Her iki platformda üç çiftin üçünde ortalama sunum aralığı kısaldı. [Birleşik hız](summary.tsv) Metal’de %1,23, Chrome’da %1,66 arttı. 60 FPS için gereken 16,67 ms’ye ortalama **2,76 ms** ve **3,46 ms** kaldı. 30 ms yalnız belirgin gecikmeleri saymak için seçilen bir eşik.

[Metal kare kimlikleri](events.tsv) ile eşlenen sunum aralıklarını geçişe uzaklıklarına göre ayırdık. Yeni bir geçiş önceki zaman aralığını keser. Başlangıçta sırada kalan ısınma sunumları genel hıza girebilir, bunlara oyun karesi atanmıyor. Chrome’da sunum ve oyun kareleri arasında güvenilir ortak kimlik olmadığı için aşağıdaki tablo yalnız Metal’i kapsıyor.

| [Metal](transitions.tsv) | Aralık sayısı | Ortalama ms | En uzun ms | 30 ms üzeri |
|---|---:|---:|---:|---:|
| Bölge değişti | 50 → 51 | 24,00 → 22,06 | 33,33 → 33,33 | 3 → 1 |
| Bir kare sonra | 50 → 50 | 25,67 → 21,83 | 33,33 → 25,00 | 8 → 0 |
| 2–6 kare sonra | 228 → 224 | 20,69 → 19,96 | 33,33 → 41,67 | 1 → 2 |
| Diğer kareler | 1.679 → 1.707 | 19,23 → 19,21 | 33,33 → 33,33 | 1 → 1 |

**Metal’de en uzun aralık büyüdü.** İkinci turun 668. karesinde, rota zamanı 11,425 saniyeyken 41,67 ms görüldü. Son kaymadan altı kare geçmişti. Bu karede doğrulanmış liste kullanıldı, yansıma merkezi değişti ve altı yüzün geometri çizimi istendi. Tek örnek nedenini belirlemeye yetmiyor. Bu ölçüm sonuçlara dahil.

## Neyi azalttık?

- [Canlı turlarda](summary.tsv) Metal’de 51 kaymanın 50’sinde, Chrome’da 52 kaymanın 45’inde bölgesel kayıt kullanıldı. Hızlı geçişlerde önceki kayıt doğrulanmadan yeni bölgeye geçilirse tam çizim sürer. Metal’de tam çizilen kare sayısı 147’den 3’e, Chrome’da 323’ten 49’a indi. Turlar gerçek zamanlı olduğu için oyun karesi ve kayma sayıları farklı olabilir.
- Üç turda dolaylı ışık için gönderilen sabit üçgenler Metal’de 178,54 milyondan 36,51 milyona, Chrome’da 390,81 milyondan 143,54 milyona indi. %79,55 ve %63,27 azalma yalnız bu çizim grubuna ait. Kısmi kayıtta ve onay beklerken mevcut sabit üçgenlerin yaklaşık %27–28’i çizime gönderildi. Canlı nesnelerin ayrıntısı ve ana görüntünün çözünürlüğü korundu.
- H07’de azami liste 67.108.848 bayt, H08’de 67.108.860 bayt. İkisi de 64 MiB altında. Yeni düzende boş yuva adresleri de bu sınıra dahil. Kapasite yaklaşık 1,68 milyondan 1,53 milyon örneğe indi. Çok yoğun sahnelerde daha erken tam çizime dönülebilir. Süreç ağacında ölçülen tepe RSS Metal’de 313 → 314 MiB, Chrome’da 1.482 → 1.368 MiB. Bu değer paylaşılan sayfaları birkaç kez sayabilir, GPU belleğini tek başına göstermez.
- [Dört ayrı GPU profilinde](gpu.tsv) geçişten sonraki karede GI yüzey toplama aralığı Metal’de 10,12 → 5,45 ms, Chrome’da 12,49 → 6,26 ms. İşin bir kısmı geçiş karesine taşındı. O karede aynı aralık 6,03 → 6,33 ms ve 6,30 → 7,79 ms. Yeniden aydınlatma ayrı bir geçiş. GPU süreleri örtüşebilir. Bu sütunlar toplanarak FPS hesaplanmaz.
- [Geçiş dışında](outside.tsv) yerel yansıma geçişi iki platformda her profilli karede çalıştı. Metal’de ortalama 6,76 ms, Chrome’da 6,41 ms ölçüldü. Bunlar tasarruf sözü vermiyor. Yansımanın ışık ve filtre işlemlerini ayrı ölçmek sonraki olası adım.

## Görüntü kontrolü

[H07](quality/h07.png) ve [H08](quality/h08.png) aynı yürüyüşün 284. Metal karesini gösterir. 282. karede bölge değişti. [Ayırıcıyı](index.html#preview) hareket ettirerek karşılaştırabilirsin.

Her iki platformda da 547 yürüyüş ve 265 kamera adımı aynı oyun paketleriyle çalıştı. [Sabit adım kaydında](quality/steps.tsv) H07’de 780/812, H08’de 808/812 karede sabit yüzeyler kullanıldı. Açılışlar hariç 14 geçişin tamamında hem yeni yüzey yazıldı hem ortak alan kullanıldı. Deney her adımda GPU’yu beklediği için bu sayılar canlı oyundaki yanıt gecikmesini temsil etmez.

[140 karşılaştırma ve 140 tekrar](quality/summary.tsv) için her platformda 57 yürüyüş ve 13 dönüş anı seçildi. Renk farkları 0–255 aralığında mutlak RGB ortalamasıdır. Hareket farkı her gerçek geçişte, önceki kareden o kareye renk değişiminin iki çalıştırma arasındaki mutlak farkıdır.

| Karşılaştırma | Metal RGB | Chrome RGB | Geçişte hareket farkı Metal / Chrome | En yüksek 32 × 32 blok ortalaması Metal / Chrome |
|---|---:|---:|---:|---:|
| H07 ile H08 | 0,001281 | 0,001351 | 0,003093 / 0,003299 | 0,08268 / 0,07943 |
| H08 tekrarları | 0,001823 | 0,001179 | 0,004434 / 0,002852 | 0,07650 / 0,06868 |

[En yüksek tek kanal farkı](quality/images.tsv) 29/255. Bu değer dört grupta da bölge değişmeyen kamera turunun 158. karesinde aynı pikselde (1479, 515) çıktı. Tekrarda aynı iki renk ters sırada. Chrome’daki ortalama fark aynı sürümün tekrarından biraz daha yüksek. Örneklenen sahnede belirgin kalite kaybı görülmedi. Bütün karelerin birebir eşit olduğu veya her modelde eşdeğerlik kanıtlandığı söylenemez.

[Metal kontrolleri](metal-tests.txt) ayrıca şunları kapsıyor.

- Taşların rengi değiştiğinde, yanıt bilerek geciktirildiğinde ve yanıt geldikten sonra tam çizimle 4 milyon hücrenin tamamı eşleşti.
- Çapraz orman geçişinde tam çizime kıyasla 187.923 dolu hücre ölçeğinde 2 doluluk farkı ve 4 milyon hücrede 108 paketlenmiş değer farkı bulundu. Aynı 1080p karede en yüksek kanal farkı 1/255, ortalama RGB farkı 0,000041/255. Eski onay gelmeden geri dönme ve ani sıçramada tam çizim denetlendi.
- Hareketli güneş, renk yansıması, 2 cm duvar ve yerel yansıma kontrolleri geçti. Duvar ölçümünde en yüksek kalan renk oranı tüm alıcıda %1,57. Büyük dünya başlangıcı değişince tam geçersiz kılma ve 26 komşu yönü [birim testleriyle](../../src/renderer/gi_cache.rs) sınandı.

## Yöntem ve tekrar

- H07 için H09 ölçüm araçları olan `5edafd3` tabanını kullandık. [Aynı 13,2 saniyelik rota](../../scripts/live/route.tsv), iki saniye ısınma, aynı oyun paketi ve modeller, açık yerel yansımalar. Üçer çiftte ikinci çiftin sırası tersine çevrildi. Panel, zorunlu bekleme ve GPU zaman sorguları canlı oynanışta kapalı. Ayrı GPU ölçümlerinde eksik profil örnekleri sıfır kabul edilmiyor.
- Dış girdinin kestiği bir ön deneme ve pencerenin yaklaşık 18 saniye durarak rotanın sonunu atladığı bir ön deneme sonuçlara girmedi. Tamamlanan 12 kontrol turu ve dört GPU turu sırayla çalıştı. Adaptör bağlı gözükürken pil %57’den %54’e indi. Arka plan yükü ve güç sınırı sabitlenmedi. M1 ve UE5 karşılaştırmaları bekliyor.
- `npm run check` [canlı ölçüm arşivini](records.json.gz) ve [görüntü karşılaştırma arşivini](quality/images.json.gz) donanım gerektirmeden denetler. Arşivde çözülmüş görüntülerin imzaları, hesaplanan farklar, kamera ve paket kimlikleri var. Tüm PNG’leri saklamak yerine bir çift örnek eklendi.
- Tekrar için iki sürümün `luma-live`, `luma.js`, `luma_bg.wasm` ve `distance_check` çıktılarını ayrı klasörlerde tut. `npm run build`, `node scripts/live/build-metal.mjs` ve `cargo build --release --locked --example distance_check` kullan. WASM ölçüm derlemesinde `--features live-check` gerekir. Normal oyuncuda bu özellik kapalıdır.

```sh
node scripts/live/paired.mjs BASE NEW SERIES
LUMA_LIVE_BUILD=BASE node scripts/live/run.mjs SERIES/base metal-gpu web-gpu
LUMA_LIVE_BUILD=NEW node scripts/live/run.mjs SERIES/new metal-gpu web-gpu
node scripts/live/scroll.mjs SERIES
node scripts/live/crossings.mjs --capture BASE SHOTS/base
node scripts/live/crossings.mjs --capture NEW SHOTS/new
node scripts/live/crossings.mjs --capture NEW SHOTS/repeat
node scripts/live/crossings.mjs --report SHOTS
cargo test --release --locked --lib renderer::relight_test -- --ignored --nocapture --test-threads=1
cargo run --release --locked --example gi_check
cargo run --release --locked --example wall_check
cargo run --release --locked --example reflection_check
```
