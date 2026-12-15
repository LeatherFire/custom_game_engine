# H09 · Çam Geçidi’nde bölge geçişleri

15 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome 159.0.8154.59 · 1920 × 1080 · Quality

[Canlı turları kare kare incele](index.html) · [Önceki H07](../gi-cache/README.md) · [Sonraki karar](../../roadmap/V2.md#h08--sıradaki-karar)

**En büyük sıçrama, bölge değiştikten sonra sabit yüzeyler yeniden kaydedilirken geliyor.** Mevcut sürümdeki üç Metal turunda 30 ms’yi aşan 11 sunum aralığının 10’u kayıt karesine, biri GPU onayı gelmeden yapılan tam çizime denk geldi. Bir önceki oturumdaki 41,67 ms Metal ve 41,58 ms Chrome aralıkları burada tekrarlanmadı. O karelerin nedenini geriye dönük olarak saptayamadık.

## Geçişin hangi kısmı pahalı?

Kamera 80 cm’lik ızgarada bir sonraki bölgeye geçtiğinde motor eski yüzey listesini bırakıyor. Önce yeni bölgeyi tam çiziyor ve ışınların tümünü güncelliyor. Bölge bir kare daha korunursa sabit yüzeyleri bu kez listeye de yazıyor. Her kaydın ayrı bir sayacı var. GPU listeye her şeyin sığdığını bildirene kadar motor tam çizime devam ediyor. Bu süre boyunca işlemciyi durdurup yanıt beklemiyor.

| H07 · Metal · üç canlı tur | Eşlenen aralık | Ortalama | 30 ms üzeri |
|---|---:|---:|---:|
| Bölge değişimi | 51 | 23,20 ms | 0 |
| Yeni yüzey kaydı | 51 | 26,47 ms | 10 |
| Onay öncesi tam çizim | 49 | 22,45 ms | 1 |
| İlk kullanım | 47 | 19,86 ms | 0 |
| Sonraki kullanım, yansıma merkezi değişti | 567 | 20,54 ms | 0 |
| Sonraki kullanım, yansıma merkezi sabit | 1.253 | 18,58 ms | 0 |

[Yansıma merkezi sabitken](modes.tsv) de yeni kayıt 25,79 ms, sonraki kullanım 18,58 ms. Kayıt sırasında görülen sıçramalar yaklaşma, basamaklar ve teras gibi farklı bölümlere yayılıyor. [Rota bölümleri](phases.tsv) ve [tekil olaylar](events.tsv) üzerinden kontrol edilebilir. 30 ms eşiği belirgin sıçramaları ayırmak için seçildi. 60 FPS bütçesi 16,67 ms.

- [Kayıt ve ilk kullanım](transitions.tsv) arasında Metal’de 47 kez iki kare, Chrome’da 43 kez altı ve iki kez beş kare geçti. Motor onayı gelmeden Metal’de **49**, Chrome’da **231** kare tam çizildi. Kamera bir sonraki bölgeye geçtiği için Metal’de 51 kaydın 4’ü, Chrome’da 50 kaydın 5’i kullanılmadan geçersiz oldu. Chrome’daki 51 kaymanın birinde arka arkaya bölge değiştiği için kayıt başlamadı.
- Onay, motorun gönderimden sonra sonucu ilk kez gördüğü kareyi gösteriyor. Sürücünün tam yanıt anını bilmiyoruz. Eski kaydın yanıtı yeni kayda bağlanmıyor. Hareketli yüzeyler, ışık ve gölgeler her durumda güncel kalıyor.
- Chrome’da oyun kareleri ve GPU işleri eşleşiyor. Tarayıcının sunum bildiriminde aynı kimlik yok. H07 GPU turundaki 652 sunum dizisinin 650’si için iki farklı zaman var. Sıradan veya en yakın zamandan bir eşleşme üretmedik. Grafikte Chrome’un üst çizimi ve alt olay şeritleri ayrı okunmalı.

## Kayıt maliyetini ayırma

[Sabit kamera deneyinde](../../src/renderer/relight_test.rs) ışık saati, ızgara, kamera ve karakter girdisi aynı tutuldu. Her ölçümde 1.333.465 sabit ve 289.884 canlı üçgen vardı. Üç çalıştırmada işlem sırasını döndürerek her adımı üç koşulda ölçtük. Bu deneyde her kare sonunda GPU’nun tamamlamasını bekledik. [24 eşli adımın](isolate.tsv) sonuçları ekran sunumu veya canlı FPS hesabına katılmadı.

| İşlem | CPU ve GPU tamamlanana kadar ortanca süre |
|---|---:|
| Hazır listeyi kullan | 21,80 ms |
| Tam çiz, liste yazma | 25,32 ms |
| Tam çiz ve listeyi yaz | 29,05 ms |

Aynı adım içindeki farkların ortancası tam çizime dönmek için **2,80 ms**, kayıt işlemini eklemek için **3,68 ms**. İkisi de 24 eşleşmenin 23’ünde daha uzun sürdü. Kayıt ile hazır liste arasındaki farkın ortancası **7,27 ms** ve 24 adımın tamamında pozitif. Her fark ayrı hesaplandığından ortancalar toplanmaz. Kayıt işlemi liste yazımı, sayaç ve geri okuma hazırlığını birlikte içeriyor.

## 60 FPS’ye kalan mesafe

[Tur sonuçları](timings.tsv) · [Birleşik sonuç](summary.tsv) · [GPU ölçümleri](gpu.tsv)

| Üçer tur | FPS | Ortalama | p99 | En uzun |
|---|---:|---:|---:|---:|
| Metal · mevcut H07 | 51,11 | 19,57 ms | 25,00 ms | 33,33 ms |
| Metal · deney | 50,87 | 19,66 ms | 25,00 ms | 33,33 ms |
| Chrome · mevcut H07 | 48,25 | 20,73 ms | 32,31 ms | 38,18 ms |
| Chrome · deney | 48,87 | 20,46 ms | 32,38 ms | 38,31 ms |

Bu oturumdaki H07 ölçümünde ortalamadan Metal’de 2,90 ms, Chrome’da 4,06 ms kazanmak gerekiyor. Metal’de hazır liste ve sabit yansıma merkeziyle bile 18,58 ms ölçtük. Her geçiş ucuzlasa da diğer karelerde işimiz kalıyor. Önceki oturumdan farklı FPS değerleri H09 kazanımı sayılamaz.

### Üç deneme ve karar

Bir kayıtta 1,05–1,41 milyon doğrulanmış örnek var. Örnek başına 40 baytla yaklaşık 40–54 MiB veri yazılıyor. Tek sayacın yükünü bölmeyi denedik. Aşağıda her yapı için ayrı bir GPU turunda yalnız kayıt karelerinin GI yüzey geçişi ortalaması var.

| Sürüm | Metal | Chrome |
|---|---:|---:|
| H07 · tek sayaç (`base`) | 10,01 ms | 13,31 ms |
| 16 iç içe yazma sırası (`interleaved`) | 10,51 ms | 14,24 ms |
| 16 ayrı alan, sayaçlar 128 bayt aralıklı (`blocks`) | 9,57 ms | 12,14 ms |
| Ayrı alanlar ve hacim dışını doku okumadan eleme (`new`) | 9,97 ms | 12,68 ms |

H07’de aynı geçiş bölge değişiminde 6,18 / 6,76 ms ve onay beklerken 6,35 / 6,97 ms. Bölge değişiminde ışın geçişinin ortalaması 1,29 / 1,49 ms. GPU zaman aralıkları örtüşebilir. Bunlar tek başına kazanılabilir süreler değildir. Birer GPU turu yalnız ön inceleme içindir.

Canlı eşli karşılaştırmaya son denemeyi aldık. Chrome’da üç çiftte de ortalama iyileşti, Metal’de üç çiftten ikisi yavaşladı. Metal’de 30 ms’yi aşan aralık sayısı 11’den 13’e çıktı. Sabit kapasiteli alanlardan biri erken dolarsa tam çizime daha sık dönülebilir. Görsel eşdeğerlik ayrıca kanıtlanmadı. [Deneyin değişiklikleri](deney.patch) yalnız tekrarlanabilirlik için saklandı. **Oyuncuda H07 çizimi korundu.** Çözünürlük, malzeme, hareket, yansımalar ve GI kalitesi değiştirilmedi.

## Ölçüm koşulları ve tekrar

- H07 tabanı `b208ced` ve H09 ölçüm ekleri. [Aynı 13,2 saniyelik rota](../../scripts/live/route.tsv), yerel yansımalar açık, aynı oyun paketi ve modeller. Canlı 12 turda ölçüm paneli, GPU zaman sorguları ve zorunlu bekleme kapalı. Her platformda ikinci çiftin sırası ters. Ayrı 8 GPU turunun süreleri canlı sonuçlara girmiyor.
- Metal’de başlangıçta sırada kalan bir ısınma aralığı her turda sunum ortalamasında yer alıyor. Oyun karesine bağlanamadığı için tür tablosu üç H07 turunda 2.021 aralığın 2.018’ini kullanıyor. Yalnızca iki ucu da ölçüm penceresinde kalan aralıklar sayılıyor. Chrome’da penceredeki tekil sunum geri bildirimleri kullanılıyor.
- Birkaç tekrarda pencere zaman aşımına uğradı. Eksik turları dışarıda bıraktık ve tamamlanan çiftleri sakladık. Ağır ölçümler sırayla çalıştı. Adaptör bağlı görünürken pil %58’den %56’ya indi. Arka plan yükü ve güç sınırı sabitlenmedi. M1 ve UE5 doğrulamaları ayrı bekliyor.
- `node scripts/live/regions.mjs --check` [ham arşivden](records.json.gz) tabloları ve grafiğin verisini yeniden hesaplar. `npm run check` aynı denetimi içerir. Yeni ölçümler için `npm run build`, `node scripts/live/build-metal.mjs` ve WASM tarafında `--features live-check` ile derle. Her sürümün `luma-live`, `luma.js`, `luma_bg.wasm` dosyalarını ayrı tut. [Eşli çalıştırıcı](../../scripts/live/paired.mjs) her iki klasörü alır. Ek GPU turları için `LUMA_FRAME_IDS=1 LUMA_LIVE_BUILD=KLASÖR node scripts/live/run.mjs ÇIKTI metal-gpu web-gpu` kullanılır.
- Sabit adımları yeniden almak için `cargo test --release --locked --lib isolate_probe_recording -- --ignored --nocapture --test-threads=1` çalıştırılır. `H09` ile başlayan satırların ilk alanını çıkarıp `isolate.tsv` olarak sakla. [Rapor üreticisi](../../scripts/live/regions.mjs) bu dosyayı, `series/base` ve `series/new` altında eşli turlarla GPU profillerini, `interleaved` ve `blocks` altında yalnız ek GPU profillerini okur.
