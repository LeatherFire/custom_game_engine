# H07 · Çam Geçidi’nde dolaylı ışık

15 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome 159 · 1920 × 1080 Quality

[Önce](../reflections/after.png) ve [sonra](after.png) aynı yürüyüşün 284. Metal karesi. [B kararı ve ileride C](../../roadmap/V2.md#h07--dolaylı-ışık) · [Uygulama](../../src/renderer/gi_cache.rs) · [Canlı ortalamalar](summary.tsv) · [12 tur](timings.tsv) · [Rota bölümleri](phases.tsv)

## Canlı oynanış

| Üçer eşli tur | FPS önce → sonra | Ortalama ms | p95 ms | p99 ms | En uzun aralık ms |
|---|---:|---:|---:|---:|---:|
| Metal | 44,71 → 49,49 | 22,37 → 20,21 | 25,00 → 25,00 | 33,33 → 25,00 | 33,33 → 41,67 |
| Chrome WebGPU | 42,13 → 47,19 | 23,73 → 21,19 | 31,63 → 28,54 | 33,32 → 33,26 | 40,06 → 41,58 |

Tüm çiftlerde ortalama sunum aralığı kısaldı. Kazanç Metal’de 2,16 ms (+%10,7 FPS), Chrome’da 2,54 ms (+%12,0 FPS). 60 FPS için 16,67 ms bütçesine ulaşmak gerekiyor. Ortalama açık sırasıyla 3,54 ve 4,52 ms. Metal’de p99 iyileşti, Chrome’da yaklaşık aynı kaldı. En uzun tekil aralıklar iki platformda da büyüdü. Metal’de en uzun aralık terasta, Chrome’da yaklaşma sırasında. Bunların nedenini bu deney ayıramıyor. 50 ms üstü sunum aralığı görmedik.

- [Aynı rota](../../scripts/live/route.tsv), oyun paketi, modeller ve tam yerel yansımalar. Önceki oyuncu `dd22153` ile H07 başlangıcı `03a8184` arasında yalnız belgeler değişti. [Eski H06 sayıları](../reflections/README.md) farklı yük altında alındı. Tablonun iki sütunu da bu yeni oturumdan.
- [Sıralı ölçüm](../../scripts/live/paired.mjs) Metal’de eski, Chrome’da yeni oyuncuyla başladı. İkinci çiftlerde sıralama tersine döndü. İlk iki saniyeden sonra 13,2 saniyelik giriş planını uyguladık. Pencere sunumu serbest, kamera ve fizik örnekleri zaman içinde az da olsa ayrılabilir. Panel, GPU sorguları ve ekran kopyası kapalıydı. Her platform ve sürüm için üç turun geçerli sunum aralıkları tek dizide toplandı. Metal drawable sunumunu, Chrome sunum geri bildirimini ölçtük. Chrome’da fiziksel ekran taraması doğrulanmadı.
- Yeni Metal oyuncusunun ikinci turunda pencere zaman aşımına uğradı ve sunum kaydı çıkmadı. Yarım tur hariç tutuldu. Aynı çiftin başından itibaren sırayı koruyarak, ölçüm boyunca ekran uykusunu önleyerek devam ettik. Ağır deneyler sırayla çalıştı. Adaptör bağlıyken pil %61’den %58’e indi. Güç, sistem sıcaklığı ve diğer uygulamalar sabitlenmedi. M1 ve UE5 doğrulamaları açık.

## B seçeneği nasıl çalışıyor?

[Uygulama](../../ARCHITECTURE.md#h07--tek-bölgede-yüzey-kaydı) aynı bölgedeki taşların, yoğun modellerin ve alfa maskeli bitkilerin sabit yüzey örneklerini saklar. Hareketli gövdeler, karakterin yeni pozu, ışık yayan malzemeler ve liste dışında kalan tüm yüzeyler yeniden çizilir. O anki gölgeler, bulutlar ve güneşle hesaplanan tüm adaylar aynı hücrede yarışır. Çizilen bitkilerde rüzgâr ve hareketli gölgeler sürer. Dolaylı ışığın kendi izdüşümü önceden de bükülmemiş dalı kullanıyordu. DDGI, SSGI, ışın sayısı, çözünürlük ve malzeme hassasiyeti korundu.

İlk denemede bütün sabit yüzeyleri kaydetmek 64 MiB sınırını aştı. Yürüyüşte ilk bölge 2.153.277 örnek üretti. 52 baytlık listeye 1.290.554 sığıyordu. Eksik liste devreye girmedi. 547 adımda hiç tekrar kullanım olmadı. Maskesiz küçük parçaları ve katı bitki gövdelerini doğrudan çizdiğimiz ara denemede 405 kere kayıt kullanılabildi. İki bölgede taşma kaldı. Son sürümde emisyonu sıfır olan örnekte üç sıfırı saklamıyoruz. Işık yayan malzeme tam çizime gider. 40 baytlık kayıtla aynı belleğe 1.677.721 örnek sığıyor.

| Metal, sabit 1/60 saniye | Kare | İlk bölge ve değişim | Liste oluşturma | Kayıt kullanıldı |
|---|---:|---:|---:|---:|
| [Yürüyüş](walk-cache.tsv) | 547 | 15 | 15 | 517 |
| [Kamera turu](orbit-cache.tsv) | 265 | 1 | 1 | 263 |

İki rotada 780/812 karede (%96,1) sabit grubu yeniden çizmedik. Bu oran çizim süresindeki tasarrufu göstermez. En büyük doğrulanmış liste 1.368.840 örnek. Ayrılan tek listenin tepe büyüklüğü 67.108.848 bayt. İlk bölgede bir kare tam çizim, sonraki kare kayıt ve ondan sonra doğrulanmış listeyle başlıyoruz. Sonraki bölgelerde tamponu yeniden kullanıp sayacı sıfırlıyoruz. Zamanında doğrulanmayan liste yeniden kullanılmıyor. Bölge değişiminde yalnızca örtüşmeyen kısmı yenilemek H08 için ayrı bir karar.

İlk kayıt karesi yürüyüşte 72,06 ms, kamera turunda 68,04 ms sürdü. İki rotanın 16 kayıt karesinde ortanca süre 37,19 ms, yeniden kullanılan 780 karede 25,82 ms. [Bu ayrı testte](steps.tsv) işlemci GPU’yu her karede bekledi. Süreler karenin tamamını kapsıyor. İlk ayrılan belleğin maliyeti, sahne değişimi ve yeniden toplamanın her birine ne kadar süre gittiğini bu farktan çıkarmıyoruz.

## GPU üzerinde neler değişti?

[Önceki ayrı profil](../gi-walk.tsv) ve [yeni profil](gpu.tsv) aynı rota üzerinde birer tur. GPU zaman aralıkları örtüşebilir. Aşağıdaki sürelerden FPS hesaplanmaz. Her karede en az hareketli karakterin yüzeyleri çizildi.

| Platform | Yüzey kaydı ort. önce → sonra | Yeniden aydınlatılan kare | Yeniden aydınlatma, çalıştığı karelerde ort. | Işınlar ort. önce → sonra |
|---|---:|---:|---:|---:|
| Metal | 6,99 → 4,17 ms | 631/681 | 1,09 ms | 0,55 → 0,47 ms |
| Chrome | 7,73 → 4,65 ms | 540/650 | 1,09 ms | 0,53 → 0,48 ms |

Chrome’da ısınma sırasında beş GPU örneği eksik. Ölçüm penceresinde iki platformda da örnek kaybı yok. GPU tablosunda `NA` ilgili geçişin çalışmadığı anlamına gelir. WebGPU’da doğrulama işlemciye daha geç ulaşabilir. Listesiz geçen her karenin nedenini ayrı ölçmedik. Işınların sayısı ve çalışma yöntemi değişmedi.

## Görüntü ve hareket

Karakter yürüyüşü ile kamera dönüşünün 812 sabit adımından her platformda aynı 28 an seçildi. [Karşılaştırıcı](../../scripts/live/compare-images.mjs) oyun paketleri ve model imzalarını kontrol edip 1920 × 1080 çözülen pikselleri kıyasladı. 56 eski ve yeni çiftine ek olarak H07’yi yeniden çalıştırıp 56 kontrol çifti aldık. Ortalama hata, 0–255 aralığında RGB kanal başınadır. Hareket sütunu ardışık seçilmiş karelerin değişimleri arasındaki ortalama mutlak farkı gösterir.

| Platform ve karşılaştırma | Ortalama hata | En büyük fark | 3’ü aşan piksel | 10’u aşan piksel | Hareket |
|---|---:|---:|---:|---:|---:|
| Metal [yürüyüş](walk-metal.tsv) ve [dönüş](orbit-metal.tsv) | 0,001248 | 31 | 176 | 12 | 0,002589 |
| Metal tekrar [yürüyüş](walk-metal-repeat.tsv) ve [dönüş](orbit-metal-repeat.tsv) | 0,001600 | 31 | 156 | 10 | 0,003180 |
| Chrome [yürüyüş](walk-web.tsv) ve [dönüş](orbit-web.tsv) | 0,000537 | 10 | 34 | 0 | 0,001115 |
| Chrome tekrar [yürüyüş](walk-web-repeat.tsv) ve [dönüş](orbit-web-repeat.tsv) | 0,000561 | 9 | 28 | 0 | 0,001159 |

Eski ve yeni ortalama hata her iki platformda da tekrarın altında. Buna rağmen üç seviyeyi aşan piksel sayıları biraz daha yüksek. Metal’de 10’u aşan [12 pikselin](peaks.tsv) dokuzunda tekrar eski değeri verdi. Kamera dönüşü 167. karede karakterin solundaki kayalarda (676, 469) eski RGB (152, 155, 160), yeni (124, 128, 129), tekrar (152, 155, 160). Yürüyüşün 284. karesinde (1807, 428) fark tekrarda kaldı. Nedenlerini tek tek ayırmadık. Seçili görüntülerde belirgin yeni bir hareket izi görülmedi. Bu denetim sürekli video gözlemi veya her sahnede piksel eşitliği göstermiyor.

[Ayrı Metal testlerinde](checks.txt) hareket eden güneşle tam çizim ve kayıt arasındaki en yüksek kare ortalaması 0,000133/255. Karakter güncellenirken sabit taşların renk değişimi, yeniden kayıt, sayaç sıfırlama ve sahnenin yeniden yüklenmesi de sınandı. Kamera arkası kırmızı panelin katkısı 0,16389, önüne bölme gelince 0,00201 oldu. 2 cm bölmenin beş konumunda tüm karede kalan en yüksek katkı %1,57. Bu son iki test küçük sahnedeki ışık davranışını kontrol eder. Tek başlarına yoğun sahne önbelleğini çalıştırmazlar.

## Tekrar çalıştırma

Arşivden denetim için `npm run check` yeterli. [Canlı süreler](records.json.gz) ve [GPU ile sabit adım kayıtları](probes.json.gz) ayrı saklanıyor. [Canlı tur denetimi](../../scripts/live/reflections.mjs) sürüm çiftinin oyun paketini, modellerini, zaman penceresini ve rota kimliğini denetler. [GI denetimi](../../scripts/live/gi.mjs) ölçülen oyuncuyu doğrular. [Sabit adımlar](steps.tsv) GPU bekleyen Metal tekrarından gelir. PNG kayıtları zaman aralığının dışındadır.

Yeni karşılaştırma için [H06 hazırlığıyla](../reflections/README.md#tekrar-çalıştırma) biri `03a8184`, diğeri H07 olan iki ayrı sürümün `luma-live`, `luma.js`, `luma_bg.wasm` dosyalarını BASE ve RUN/new dizinlerine koyun. Yeni sürümün oyun paketi ve WebGPU çıktısı dist içinde olmalı. RUN ve OUT için daha önce kullanılmamış dizinler seçin. Eski sürümde de aynı kare paketleriyle yürüyüş ve kamera turunu çekin. Testler ayrı ayrı çalışır.

```sh
npm run build
cargo build --release --locked --example distance_check
LUMA_GI_STATS=1 node scripts/walk-motion.mjs RUN/new/walk --preview
LUMA_GI_STATS=1 node scripts/walk-motion.mjs RUN/new/orbit --preview --orbit
node scripts/live/compare-images.mjs --capture RUN/new/walk RUN/new/orbit
node scripts/live/compare-images.mjs --report metal BASE/walk RUN/new/walk
node scripts/live/compare-images.mjs --report web BASE/orbit RUN/new/orbit
node scripts/live/paired.mjs BASE RUN/new RUN/series
LUMA_LIVE_BUILD=RUN/new node scripts/live/run.mjs RUN/gpu metal-gpu web-gpu
node scripts/live/reflections.mjs RUN OUT --gi
node scripts/live/gi.mjs RUN OUT
cargo test --release --locked --lib renderer::relight_test -- --ignored --test-threads=1 --nocapture
cargo run --release --locked --example gi_check
cargo run --release --locked --example wall_check
cargo run --release --locked --example reflection_check
```
