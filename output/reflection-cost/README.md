# H11 · Yerel yansıma maliyeti

[Motordaki uygulama](../../ARCHITECTURE.md#h11--yansıma-yüzlerinde-görünürlük-ve-aydınlatma) · [İki sürümün kayıtları](records.json.gz) · [Sunum zamanları](spikes.tsv) · [Görüntü ölçümü](quality/summary.tsv)

**Çam Geçidi’nde yansımalar için gönderilen üçgen sayısı %14,63 azaldı.** İki platformda da üç çiftin üçünde ortalama hız arttı. M3 Pro’da sürekli 60 FPS hâlâ açık. Metal’de 16,67 ms bütçesine ulaşmak için ortalamadan yaklaşık 2,53 ms, Chrome’da 3,24 ms daha kazanmak gerekiyor.

## 1080p Quality · Canlı sunum

Her satırda önce H08 (`1003ffc`), ardından H11 var. Aynı oturumda [tur kayıtlarından](timings.tsv) hesaplandı.

| Hedef | Ortalama FPS | Ortalama ms | p95 ms | p99 ms | En uzun ms | 30 ms üzeri |
|---|---:|---:|---:|---:|---:|---:|
| Metal | 50,87 → **52,08** | 19,66 → 19,20 | 25,00 → 25,00 | 25,00 → 25,00 | 83,33 → 25,00 | 4 → 0 |
| Chrome WebGPU | 49,33 → **50,22** | 20,27 → 19,91 | 25,09 → 25,06 | 30,83 → 30,13 | 41,66 → 36,80 | 31 → 20 |

[Toplu sonuç](summary.tsv) üç turun bütün geçerli sunum aralıklarının ortalamasını kullanır. Metal’de ilk eski sürüm turu 83,33 ms’lik bir kesinti içeriyor. Birinci çifti iki taraftan çıkarınca Metal 51,46 → 52,13 FPS, Chrome 49,28 → 50,21 FPS. Hız farkının büyüklüğü oturuma duyarlı. Üç çift uzun vadeli kararlılık garantisi vermez.

## H08’deki 41,67 ms

![H08 Metal ikinci turunda gönderim ve sunum zamanları](presentation.svg)

H08’in [önceki arşivinde](../scroll/records.json.gz) ikinci Metal turunun 666 ve 668 numaralı sunumları arasında 41,66658 ms var. [Kayıt kodu](../../src/live.rs) eksik bildirimi −1 olarak ayırıyor. 667 gönderilmiş, ancak Metal sunum zamanı olarak **0** döndürmüş. [Apple’ın açıklamasına göre](https://developer.apple.com/documentation/metal/mtldrawable/presentedtime) bu değer henüz sunulmamış veya atlanmış bir kareyle uyumlu.

- Gönderim adımları 24,73583 ve 16,87271 ms. İki uçta gönderimden sunuma gecikme 54,23562 ve 54,29366 ms. Aradaki 0,05804 ms fark eklendiğinde ölçülen aralık elde ediliyor.
- 667 ve 668’de yüzey edinme 22,40 ve 14,22 ms, CPU çizim kaydı 2,26 ve 2,56 ms. Aynı yönde dönen, merkezi değişen, altı yüzü çizilen ve GI listesi hazır 137 gönderimin p95 değerleri sırasıyla 23,02 ve 2,74 ms. İki kare de bu değerlerin altında. Altı yüz yenilenmiş, iki karede de yeni GI şeridi veya geçiş kaydı yok.
- Bu, görünen aralığın nasıl oluştuğunu açıklıyor. 667’nin neden geçerli bir sunum zamanı almadığını uygulama kaydı tek başına ayıramıyor. O turda GPU zaman sorgusu kapalı. Bir yansıma geçişinin 41,67 ms sürdüğüne veya bu olayı tetiklediğine dair kanıt yok.
- Aynı oturumda tekrar ölçülen H08’in en uzun aralığı başka bir noktada, duvar boyunca ilerlerken görüldü. 393 ve 397 arasında 394–396 sıfır zamanlı. 396’da yüzey alımı 77,52 ms sürdü. Bu üç gönderimdeki eksik sunum zamanı, her takılmayı kamera dönüşüne bağlamamamız için bir neden. [Tur başına karşılaştırmada](spike-stats.tsv) `near` 11.425 ± 125 ms, `moving` ise aynı dönüş yönü, hareketli merkez, altı yüz ve hazır GI koşuludur. Chrome sunumlarını oyun karelerine tek tek eşleştirmiyoruz.

Bu oturumdaki ikinci ölçümde aynı 250 ms pencerede hem H08’in 37 aralığı hem H11’in 38 aralığı en çok 25,01 ms sürdü. İki sürümde de bu pencerede sıfır sunum kaydı yok. Önceki 41,67 ms olayı tekrarlanmadı. H11’in giderdiği sonucuna varılamaz.

## Ayrı GPU turları

[Geçiş pencerelerinin](passes.tsv) ortalamaları ms cinsinden. Geometri yeniden kullanılınca o karede geometri çizimi sıfırdır. `outside`, son GI kaymasından sonraki ilk altı adımı ve kayma anını dışlar. `moved`, yansıma merkezi veya dünya başlangıcı değiştiğinde altı yüzün yeniden çizildiği karelerdir. `cached`, geometri çizmeden ışık yenileyen karelerdir.

| Hedef ve durum | Yüzey çizimi | Işık | Filtre | İlk ve son GPU işareti arası |
|---|---:|---:|---:|---:|
| Metal, geçiş dışı | 4,47 → 4,26 | 6,70 → 7,02 | 0,42 → 0,41 | 23,11 → 22,60 |
| Metal, hareketli merkez | 9,24 → 8,53 | 5,89 → 7,27 | 0,49 → 0,46 | 25,43 → 24,48 |
| Metal, kayıt hazır | 0 → 0 | 7,23 → 7,05 | 0,32 → 0,31 | 21,00 → 20,55 |
| WebGPU, geçiş dışı | 4,38 → 3,96 | 6,42 → 6,57 | 0,33 → 0,34 | 18,77 → 18,49 |
| WebGPU, hareketli merkez | 9,56 → 8,63 | 6,15 → 6,67 | 0,35 → 0,36 | 20,61 → 19,85 |
| WebGPU, kayıt hazır | 0 → 0 | 6,82 → 6,75 | 0,26 → 0,27 | 17,86 → 17,87 |

**En net kazanç hareketli merkezde yüzey çiziminde.** Bu durumda aydınlatmanın zaman penceresi iki platformda da uzadı. Ardışık GPU geçişlerinin zamanları örtüşebilir, önceki işi beklemeyi kapsayabilir. İzole aydınlatma maliyetinin değişimini bu saatlerden çıkaramayız. Filtre, ışığa göre çok daha kısa. [CPU kayıtlarında](spike-stats.tsv) Metal çizim hazırlığının ortanca süresi 2,20 → 2,35 ms. Eklemenin CPU maliyeti de var. GPU profilinde her iki Chrome turunda ikişer örnek eksik. Eksik veriler ortalamaya sıfır olarak girmedi.

**H12 önerisi.** Geometri aynıyken yansıma aydınlatmasında tamamen boş kalan bölgeleri ölç. Aralarında tek yaprak dahi olan bölgeleri koru. Geçişleri ve aydınlatmayı ayrı kıyasla. GPU zamanlarını toplama. Değişikliği ancak canlı sunumda kazanç sağlıyor ve sabit kamera, hareketli ışık, malzeme değişimi ve boşalan yüz denetimlerini geçiyorsa tut.

## Görüntü ve iş miktarı

[H08](quality/h08.png) ve [H11](quality/h11.png) aynı kameranın 806. Metal adımını gösteriyor. [Görüntü tablosu](quality/images.tsv) bütün örneklerin piksel imzalarını, tepe farkının yerini, renklerini, 32 × 32 alan ortalamalarını, ardışık kare değişimlerini ve ilgili yüz maskelerini içeriyor.

- [Sabit adımlarda](quality/steps.tsv) platform başına 913 Çam Geçidi ve 265 otomobil adımı. Önceki, yeni ve yeni sürümün tekrar çekimlerinde kamera, oyun paketi ve varlık imzaları doğrulandı. Çam Geçidi’nin 120 ısınma adımı ve son sınır örneği dışarıda tutulunca 792 oyun adımı kalır. WebGPU’da yüz ve merkez maskeleri, Metal’de ayrıca [üçgen sayıları](quality/triangles.tsv) var.
- Metal’de bu 792 adımda yansımaya gönderilen üçgenler 1.892.438.906 → 1.615.530.125. Yüz çizim maskesi değişmeden çizilen 543 adımın tamamında sayı azaldı. Merkez hareketliyken %17,54, sabitken %6,36, 794–812 dönüşünde %18,61 ve 11,425 saniyeyi çevreleyen 805–806 çiftinde %18,29 azalma var. Görüş hacmi kırpması ile örtme birlikte ölçüldü. Bu oranlar FPS artışı değildir.
- Otomobil glTF sahnesinde yalnız ilk adımda tam çizim var. İki sürümde de 98.746 üçgen gönderildi. Aynı kodun başka bir sahnede otomatik çalışması aynı kazancı sağlamıyor.
- İki platformda 94 önce/sonra ve 94 tekrar çifti. [Sahne başına sonuçlar](quality/scenes.tsv) otomobili ve yürüyüşü ayrı tutar. Ortalama mutlak RGB farkı 0–255 ölçeğinde Metal’de 0,000702, Chrome’da 0,000651. Aynı H11 tekrarı 0,000379 ve 0,000384. Fark tekrar düzeyinden büyük, piksel eşitliği yok. En büyük tekil kanal farkı Metal’de 21, Chrome’da 32. 10 seviyeyi aşan 6 ve 7 piksel var. En kötü 32 × 32 alan ortalaması 0,103 seviyenin altında.
- Her iki platformda 19 ardışık dönüş görüntüsünden elde edilen 18 farkın ortalaması 0,000613 ve 0,000426. Bunlar seçilen anların ve hareket farklarının testidir. Tüm sahnelerde algısal eşitliği kanıtlamaz. Yüz boyutu 512 × 512, altı yön, filtre örnekleri, gölgeler, GI, SSR, TAA, kaplama ve malzeme ayrıntısı korundu.

## Genel davranış ve sınırlar

H11, yerel yansıma etkin bir sahnede her yüzün gerçek görüş alanından ve opak geometrisinden karar verir. Bir glTF duvarın kutusunun içini kendiliğinden doldurmaz. Yeterince büyük, kesintisiz ve doğrulanabilen panel bulunmazsa nesne çizilir. Sadece ana kameradan gizlenen bir nesne yansımada kalabilir. H06 ve H08 de ortak motor yollarıdır. Düzlemsel su aynası, içeriğe bağlı rüzgâr tanıma ve Dağ Vadisi’ne özel B02 yükleme yolu ayrı kapsamlara sahiptir.

- [Metal doku sınaması](metal-tests.txt) kameranın arkasındaki duvarın gizlediği küreyi, ışık değişimini, duvarın açılışını ve boşalan yüzü sınar. İlk çizimde 13.548 → 1.452 üçgen. +Z yüzünün renk ve teğet düzlemi verileri örtme kapalı ve açıkken dört adımda da bayt bayt eşleşti.
- **Sonradan bulunan önbellek hatası.** Sabit gözle ilk iki arazi sayfası hazır olduğunda yüzey yenileme maskesi 0 kalıyordu. [Düzeltmeden](../../src/stream.rs) sonra 63, yani altı yüz. İstek gönderilmesi tek başına yenileme nedeni değil. Bu koruma canlı ve sabit adımlı H11 kıyasından sonra eklendi. O iki sahnede sayfalı arazi yok. Sayfa değişen vadide tam yenileme ek maliyet getirebilir. Buradaki FPS değerleri vadiye genellenemez.
- Son dağıtım kodunda [Dağ Vadisi](quality/valley-platform.tsv) ve [otomobil](quality/car-platform.tsv) için ayrıca 37’şer adımda Metal ve WebGPU karşılaştırıldı. Ortalama RGB farkları 0,020537 ve 0,019768. Bunlar iki platformun farkı, yukarıdaki sürüm karşılaştırmasından ayrı.
- Kıyıda ıslak malzemenin yalnız zamana bağlı değişmesi, bir sonraki geometri yenilemesine dek yerel küpe yansımayabilir. Kıyı ve düzlemsel su aynası bu deneyde ölçülmedi. Bu sınır H11 öncesinde de vardı.

## Deneyi yineleme

Apple M3 Pro, macOS 26.6 ve Chrome 159.0.8154.59. Turlar aynı makinede seri çalıştı. Her turun başında ve sonunda adaptör bağlı göründü. Pil %70’ten %68’e indi. Adaptör kapasitesi, arka plan yükü ve ısıl durum sabitlenmedi. M1 ve UE5 doğrulaması bu deneyde yok.

[Aynı rota](../../scripts/live/route.tsv), 2 saniye ısınma, 13,2 saniye oynanış. Her platformda üçer çift, ikinci çiftte ters sıra. Canlı turlarda ölçüm paneli ve GPU zaman sorguları kapalı. Dört ayrı GPU turu ve sabit adım çekimleri FPS’ye katılmadı. Yeni ve önceki sürümün `luma-live`, `distance_check`, `luma.js` ve `luma_bg.wasm` çıktılarını ayrı klasörlerde tut. [H08’in derleme tarifi](../scroll/README.md) geçerli. Ölçüm WASM’ında `live-check` açık, dağıtımda kapalı.

```sh
node scripts/live/paired.mjs BASE NEW SERIES
LUMA_LIVE_BUILD=BASE node scripts/live/run.mjs SERIES/base metal-gpu web-gpu
LUMA_LIVE_BUILD=NEW node scripts/live/run.mjs SERIES/new metal-gpu web-gpu
node scripts/live/scroll.mjs --reflection SERIES
node scripts/live/spikes.mjs
node scripts/live/crossings.mjs --reflection --capture BASE SHOTS/base
node scripts/live/crossings.mjs --reflection --capture NEW SHOTS/new
node scripts/live/crossings.mjs --reflection --capture NEW SHOTS/repeat
node scripts/live/crossings.mjs --reflection --report SHOTS
cargo test --release --locked --lib renderer::shadow_test::cube -- --ignored --test-threads=1 --nocapture
npm run check
```

[Ölçüm denetimi](../../scripts/live/scroll.mjs), [sunum analizi](../../scripts/live/spikes.mjs) ve [görüntü denetimi](../../scripts/live/crossings.mjs) kayıtlı arşivlerden tekrar çalışır. Görüntü arşivinde örneklerin imzaları ve ölçümleri tutulur. Bütün PNG’ler için çekimi yinelemek gerekir.
