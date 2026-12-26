# Orman Gölü · W02

Bu sayfa ilk göl sürümünü belgeler. [W07 yansıma optimizasyonu ve güncel ölçümler](visibility.md)

14 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · Quality

[11 saniyelik çekim](lake.mp4) · [Native editör](editor.png) · [Kıyı yakın planı](shore.png) · [WebGPU ile su hizası](low-webgpu.png) · [Teknik karar](../../roadmap/WATER.md)

![Çamlar arasından Orman Gölü, Metal](lake.png)

## Görüntü

Aynı TypeScript sahnesinde suyun üstüne doğru ilerledik, su hizasına indik, geri dönüp sığ kıyıya geçtik. [37 kare çiftinin](parity.tsv) ortalama mutlak RGB kanal farkı 255 üzerinden 0,0313. Ardışık karelerdeki renk değişiminin ortalama farkı 0,0586. Hareket sırasında doğru eşleşme, bir kare kaydırılmış görüntüden daha yakındı. İki çıktı birebir eşit değil. 76.723.200 piksel karşılaştırmasının 120’sinde en az bir kanal farkı 32’yi aştı. En büyük tek kanal farkı 22. karede 145 oldu.

İlk su hizası çekiminde yansımanın kenarındaki açık şeritleri gördük. Yansıma sınırında aynı çekimin dalga uygulanmamış örneğine dönmek şeritleri giderdi. Kırılan ışın kuru kayayla karşılaşınca veya çok fazla yer değiştirince dip görüntüsünü koruyoruz. Bu, taşların uzamasını azaltıyor. Ekranda gizlenen yüzeylerin gerçek rengini elde edemiyoruz.

[Yakın çekimde](shore.png) güneş alan sığ taşlardaki çizgiler hareketli bir ışık deseni. Tam akışkan simülasyonu yapılmıyor. Su yüzeyi tek seviyeli ve yatay. Küçük dalgalar yüzey normalini değiştiriyor. Su altı kamerası, dalga kırılması, köpük ve birden çok göl bu örneğin kapsamı dışında.

## Maliyet

Bilgisayar adaptöre bağlıydı, pil yaklaşık %65’ti. Adaptör gücü ve arka plan yükü sabitlenmedi. Ekran çözünürlüğü ve yansıma çözünürlüğü aynı. Süreler kısa örneklerden geliyor.

| Aynı sabit kamera | Su kapalı | Su açık | Ek süre |
| --- | ---: | ---: | ---: |
| [Metal, GPU bitişini bekleyen 32 kare](metal.txt) | 22,02 ms | 28,46 ms | 6,43 ms |
| [WebGPU, canlı tarayıcıda 120 kare aralığı](webgpu.txt) | 18,33 ms | 25,28 ms | 6,95 ms |

Metal ölçümünde panel ve profil kapalı. 32 ısınma karesinden sonra her karede GPU bitişi beklendi. Ayrı GPU ölçümünde göl görünürken yansıma geometrisi, yansıma ışığı ve yüzey çizildi. Kamera göl sınırlarının dışına taşınıp ters yöne çevrildiğinde üçü de atlandı. Sürelerdeki küçük ters farkı hız kazanımı saymıyoruz. Aynı su bölgesinde 32. ve 64. kareler arasındaki parlaklık değişiminin standart sapması rüzgâr açıkken 3,45, kapalıyken 0,39 oldu. Bu gösterge yaprakların, dalgaların ve kalan zamansal değişimlerin birleşimini ölçüyor.

[180 karelik ayrı kamera turunda](orbit.txt) Mac oyuncu paketi ortalama 24,34 ms, p95 28,15 ms ve **41,1 FPS** verdi. Bu turda suyun ekranda kapladığı alan değişiyor. Başlangıç kadrajında 28,46 ms yaklaşık 35,1 FPS’ye denk geliyor. 60 FPS için 16,67 ms gerekiyor. M1 ölçümü ve UE5 karşılaştırması bekliyor.

[Önceki sürüm kontrolünde](baseline.txt) gölün TypeScript kurulumunu geçici paketin ana sahne yuvasına bağladık. Böylece göl kısayolu olmayan eski çalıştırıcı da aynı arazi, ağaçlar ve kamerayı yükledi. Panel kapalı, 32 ısınma ve 60 sabit kare. Kayıt sırası eski sürümde kuru yatak 21,17 ms, yeni sürümde su kapalı 20,44 ms, su açık 28,46 ms. İlk açılışta shader önbelleğinin durumu farklı olabildiğinden yükleme süreleri doğrudan karşılaştırılmamalı.

WebGPU testi görünür sekmede her karede TypeScript çağrısını, tuval görüntüsünü ve GPU gönderimini kontrol ediyor. İki turda su kapalı, ikisinde açık. İlk 40 aralık ısınma için ayrılıyor. Ekran yenilemesi ve tarayıcı zamanlaması ölçüme dahil. Metal ve tarayıcı satırlarından platform hız sıralaması çıkarılamaz.

## Diğer kontroller

- Oyuncu ve editör ayrı ayrı paketlendi. İki imza doğrulandı ve her paketin kendi çalıştırıcısıyla göl görüntüsü alındı. [Editör görüntüsünde](editor.png) panel 3B alanın yanında duruyor. Paneldeki anlık sayaç uygulama açılışını da içerdiği için yukarıdaki sabit kamera testiyle aynı ölçüm değildir.
- 36 Node testi, editör özelliğiyle 88 Rust testi, ayrıca 9 Metal testi ve 19 görüntü kontrolü geçti. Oyuncu ve editör için Clippy uyarı vermedi.
- [Göl dışındaki 148 Metal ve WebGPU çiftinde](standard.tsv) kanal başına ortalama mutlak fark küp ve kürede 0,0211, fenerde 0,0175, ormanda 0,0756 ve cam atölyesinde 0,0415 oldu. Bu sayılar platform farkını ölçüyor. UE5 yakınlığı veya M1 performansı için kanıt sağlamıyor.

## Tekrar üretme

Mac üzerinde depodaki [doğrulama araçlarını](../../GUIDE.tr.md#doğrulama) kurduktan sonra proje kökünde çalıştırın.

```sh
npm run build
cargo run --release --locked --example lake_check
cargo run --release --locked -- --scene lake --bench
npm run test:platform -- --scene lake
node scripts/check-lake-web.mjs
```

Çiftler her çalıştırmada yeni bir `output/playwright/platform-frames-*` klasörüne yazılır. Metal 00 genel görünüm, WebGPU 12 su hizası, Metal 36 yakın plandır. Aşağıdaki kayıt gerçek motor karelerinden oluşur. Oyun zamanı saniyede 60 adım ilerler ve her iki kareden biri videoya yazılır. Videonun oynatma hızı canlı FPS ölçümü değildir.

```sh
cargo run --release --locked --example lake_clip | ffmpeg -f rawvideo -pix_fmt rgba -s:v 1920x1080 -framerate 30 -i pipe:0 -an -vcodec libx264 -threads 3 -pix_fmt yuv420p -crf 16 -preset fast -movflags +faststart lake.mp4
```
