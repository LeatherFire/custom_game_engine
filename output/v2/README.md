# V2 başlangıç ölçümleri · 15 Aralık 2026

[Yol haritası](../../ROADMAP.md) · [Yorum ve deneyler](../../roadmap/V2.md) · [Etkileşimli görünüm](../../roadmap/index.html#evidence)

## Performans

Apple M3 Pro · Metal · 1920 × 1080 · Quality · sürüm `cc08995`. [Ortam ve SHA-256](run.json) · [5.400 kare](frames.tsv) · [Ölçüm kodu](../../scripts/mac/baseline.mjs).

Her sahnede üç ayrı başlangıç, her turda 32 ısınma ve 180 ölçüm karesi var. Sahne sırası tur başına üç kaydırıldı. Turna kendi rotasını izler. Diğer sahnelerde kamera döner. Panel, GPU profili ve görüntü okuma kapalı. Her karede CPU, GPU bitişini bekledi. Bu, pencerede sunulan canlı FPS veya tam ses çıkışı testi değildir.

| Sahne | Ort. ms | FPS eşdeğeri | p95 ms | p99 ms | Bütçede / 540 | Gereken p95 düşüşü | Üç tur ort. ms |
|---|---:|---:|---:|---:|---:|---:|---|
| Küp ve küre | 10,15 | 98,5 | 12,36 | 13,58 | 540 | — | 10,08 / 9,92 / 10,45 |
| Fener | 8,45 | 118,3 | 10,35 | 12,47 | 540 | — | 8,77 / 8,39 / 8,20 |
| Otomobil | 11,50 | 87,0 | 15,80 | 17,52 | 531 | — | 11,28 / 11,25 / 11,97 |
| Fizik Atölyesi | 14,18 | 70,5 | 17,39 | 18,70 | 507 | %4,2 | 14,16 / 14,08 / 14,30 |
| Dağ Vadisi | 22,40 | 44,6 | 28,44 | 32,14 | 4 | %41,4 | 22,88 / 21,73 / 22,59 |
| Orman Gölü | 22,98 | 43,5 | 26,70 | 44,77 | 0 | %37,6 | 23,72 / 22,38 / 22,83 |
| Turna Göleti | 29,92 | 33,4 | 32,46 | 34,37 | 0 | %48,7 | 29,44 / 30,14 / 30,18 |
| Orman Nehri | 23,84 | 42,0 | 33,43 | 37,64 | 12 | %50,1 | 23,43 / 24,03 / 24,05 |
| Ege Koyu | 22,06 | 45,3 | 28,40 | 30,57 | 21 | %41,3 | 21,54 / 22,34 / 22,29 |
| Açık Okyanus | 7,85 | 127,3 | 9,54 | 10,57 | 540 | — | 7,92 / 7,71 / 7,93 |

FPS eşdeğeri 1000 / ortalama ms. p95, 540 sıralı sürenin 513’üncüsüdür. Bütçe tam 1000/60 ms. Ortalama süreyle 5 sahne, p95 ile 4 sahne bütçede. Gereken düşüş, p95 süresinin bütçeyi aşan kısmının kendi süresine oranı. Bu ölçümler UE5 hızını veya M1 performansını göstermez.

Yerel release oyuncusunu ve oyun paketini hazırladıktan sonra yeni dizine `node scripts/mac/baseline.mjs .tools/yeni-tur` ile tekrar ölç. Aynı sette olayları, ısınmayı ve kamerayı koru. Süre karşılaştırması için sürümü ve güç durumunu birlikte kaydet.

## UE5 örneklemi

Altı alanda eşit sayıda seçilmiş 30 sonuca bakıldı. Var 10, kısmi 8, eksik 12. Var, o satırdaki dar sonucu gösterir. Kısmi, bileşen mevcut olsa da hedeflenen akışın bitmediğini belirtir. Eksik, incelenen sürümde doğrulanmış bir yol bulunamadığı anlamına gelir. Kısmiye puan verilmedi. Bu seçki Epic’in resmi puanlaması değildir. Satırların ekonomik değeri ve geliştirme maliyeti farklıdır.

Epic bağlantıları karşılaştırılan işlevi tanımlar. UE5 çalıştırılmadı. Kapsam tüm UE5 platformları ve araçları için genel bir yüzde vermez. Üretim araçları, özel eklentiler ve içerik ekosisteminin yalnız küçük bir bölümü burada.

### Işık ve malzeme

| İş | Luma | Sınır ve dayanak | Karşılık |
|---|---|---|---|
| Modeli metalik ve pürüzlü yüzeylerle göstermek | Var | [Fenerde hazır malzemeler.](../../output/lantern.png) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine) |
| Güneşi değiştirip atmosfer ve gölgeleri izlemek | Var | [Teras ve güneş turu.](../../output/sky-check.txt) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine) |
| Kadraj dışından gelen dolaylı ışığı göstermek | Var | [Renkli duvar ve engel deneyi.](../../output/gi-check.txt) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/lumen-global-illumination-and-reflections-in-unreal-engine) |
| Odaya hareketli spot ve nokta ışığı eklemek | Eksik | [Doğrudan ışık olarak tek güneş.](../../ts/engine.ts) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine) |
| Kendi malzeme efektini oyun projesinde tanımlamak | Eksik | [Özel yüzey programı oyun koduna açık değil.](../../output/capabilities/README.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine) |

### Dünya

| İş | Luma | Sınır ve dayanak | Karşılık |
|---|---|---|---|
| Rüzgârda hareket eden ve gölge veren orman kurmak | Var | [Tanınan bitki modelleriyle.](../../output/wind-check.txt) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers) |
| Tek seviyede nehir, göl ve deniz birleştirmek | Kısmi | [Yüzeyler ayrı sahnelerde.](../../output/water/README.md) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers) |
| Araziyi üretip editörde şekillendirmek | Kısmi | [Vadi çevrimdışı üretiliyor.](../../output/valley/README.md) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers) |
| Yakınlaşınca dünya hücrelerini yükleyip uzaklaşınca bırakmak | Kısmi | [Yalnız yüzey ayrıntıları.](../../output/streaming/README.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/world-partition-in-unreal-engine) |
| Yoğun bir ağın yalnız gerekli geometri kümelerini diskten getirmek | Eksik | [Sabit LOD var. Sanallaştırılmış geometri akışı yok.](../../output/static-lod/README.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-virtualized-geometry-in-unreal-engine) |

### Oynanış

| İş | Luma | Sınır ve dayanak | Karşılık |
|---|---|---|---|
| Sert cisimleri bir engele düşürüp durdurmak | Var | [Kutu, küre ve sabit zemin.](../../output/physics/workshop/README.md) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers) |
| Tuşlarla karakter yürütüp duvar boyunca kaymak | Kısmi | [Tek eksen ve dönüşüm yazımı var. Karakter denetimi eksik.](../../output/capabilities/README.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-systems-in-unreal-engine) |
| Bir oyun karakterine engelin çevresinden yol buldurmak | Eksik | [Navigasyon sorgusu yok.](../../ts/engine.ts) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-systems-in-unreal-engine) |
| İki oyuncunun hareketini ağda eşlemek | Eksik | [Çoğaltma altyapısı gösterilmedi.](../../ARCHITECTURE.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-systems-in-unreal-engine) |
| Oyun içinde odak alan menü ve gösterge kurmak | Eksik | [Panel yalnız native editörde.](../../output/editor.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-ui-designer-quick-start-guide-in-unreal-engine) |

### Hareket ve ses

| İş | Luma | Sınır ve dayanak | Karşılık |
|---|---|---|---|
| İskeletli modelin iki klibini yumuşak geçişle oynatmak | Var | [Turna üzerinde iki klip.](../../output/transitions/README.md) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers) |
| Hareketli nesneye bağlı sesi konumlandırmak | Var | [Yön ve mesafe ölçüldü.](../../output/sound/README.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/working-with-audio-in-unreal-engine) |
| Hareket durumlarıyla klip geçişlerini yönetmek | Kısmi | [Seçim elle oyun kodunda. Durum makinesi eksik.](../../game/flight.ts) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/state-machines-in-unreal-engine) |
| Özel parçacık efekti tasarlamak | Eksik | [Genel parçacık sistemi yok.](../../output/capabilities/README.md) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| Editörde çok kameralı film zaman çizelgesi hazırlamak | Eksik | [Kodla tek kamera rotası var.](../../output/editor.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/cinematics-and-movie-making-in-unreal-engine) |

### Üretim araçları

| İş | Luma | Sınır ve dayanak | Karşılık |
|---|---|---|---|
| Editörde nesne seçmek, taşımak, geri almak ve kaydetmek | Kısmi | [Sahne önizleme ve ayar paneli var.](../../output/editor.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/level-editor-modes-in-unreal-engine) |
| Varlığı içe aktarmak, bağımlılıklarını görmek ve yeniden aktarmak | Kısmi | [Dosya yükleniyor. Varlık tarayıcısı eksik.](../../src/load.rs) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/working-with-content-in-unreal-engine) |
| Görsel düğümlerle tekrar kullanılabilir davranış kurmak | Eksik | [Oyun mantığı TypeScript ile yazılıyor.](../../ts/engine.ts) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-blueprints-visual-scripting-in-unreal-engine) |
| Ajanın MCP ile açık sahneyi sorgulaması | Eksik | [Yerel çalışma belgeleri var. Luma MCP sunucusu bulunamadı.](../../AGENTS.md) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor) |
| Editör içeriğini kodla topluca değiştirip kaydetmek | Eksik | [Oyun komutları editör otomasyonu sağlamıyor.](../../ARCHITECTURE.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/scripting-the-unreal-editor-using-python) |

### Ölçüm ve teslim

| İş | Luma | Sınır ve dayanak | Karşılık |
|---|---|---|---|
| Mac için bağımsız yerel oyuncu paketi oluşturmak | Var | [Yerel imza. Mağaza dağıtımı kapsam dışında.](../../scripts/package-macos.mjs) | [Epic](https://dev.epicgames.com/documentation/unreal-engine/packaging-your-project) |
| GPU aşamalarını kare bazında ölçmek | Var | [Geometri, su, ışık ve görüntü işlemleri.](../../output/water/stages.tsv) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content) |
| Kamera rotasını tekrar oynatıp görüntü farkı çıkarmak | Var | [İki hedefte eşlenen kareler.](../../output/platform/report.txt) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content) |
| Yükleme takılmasını CPU ve GPU izinde ilişkilendirmek | Kısmi | [Toplu yükleme ve GPU süreleri ayrı.](../../output/load-check.txt) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content) |
| Dağıtımdaki çökmeleri simgeli hata raporunda birleştirmek | Eksik | [Birleşik çökme raporu kanıtı yok.](../../ARCHITECTURE.md) | [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content) |

## Ajan pilotu

[Aynı görev tanımı](istem.txt) · [İlk yanıt 1](pilot1.ts) · [İlk yanıt 2](pilot2.ts) · [İlk yanıt 3](pilot3.ts) · [Paket doğrulaması](../../scripts/pilot.test.mjs)

Üç temiz Codex oturumunda aynı model ailesi, aynı ayrıntılı istem ve aynı TS sözleşmesi kullanıldı. Derleme ve düzeltme hakkı olmadan ilk dosyalar alındı. Beş desteklenen görevde 15/15 cevap tip ve komut kontrolünü geçti. Alt parça boyama üç oturumda da çözülemedi. Üçü de sınırlamayı yorumda doğru bildirdi. Aynı görevlerin tekrarı 15 farklı görev sayılmaz. Görüntünün doğruluğu, süre, insan kullanımı, MCP ve diğer motorlarla hız farkı ölçülmedi.

Denetimi tekrarlamak için `node --test scripts/pilot.test.mjs` çalıştır. Bu işlem saklanan çıktıları denetler. Yeni bir ajan deneyi için boş oturumlar gerekir.
