# Dağ Vadisi · A01

[14 saniyelik Metal kaydı](valley.mp4) · [WebGPU](valley-webgpu.png) · [Kıyıdan](shore-webgpu.png) · [Yüksekten](high.png) · [Native editör](editor.jpg)

![Dağ Vadisi, Metal üzerinde 1920 × 1080](valley.png)

15 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · Quality

**Z** tuşuyla veya editörün sahne listesinden açılır. Aynı [TypeScript sahnesi](../../game/valley.ts) ve [GLB](../../assets/nature/valley.glb) iki platformda da çalışır. Vadi, göl ve yamaçlarıyla önceden hazırlanmış 720 × 690 m’lik sınırlı bir alandır. Açık dünya akışı ve kameraya bağlı arazi ayrıntı seviyeleri henüz yok.

## Geometri

[Üretim kaydında](grid.txt) 319721 ile iki kez üretilen konum ve normal tablolarının SHA-256 değerleri aynı. 319722 her iki tabloyu da değiştiriyor. Modeli bellekte üretmek 421–474 ms sürdü. Bu süreye dosyayı diske yazma veya oyunu açma dahil değil.

- 513 × 513 köşe ve 524.288 üçgen var. 16 × 16 parça, her parçada 32 × 32 hücre bulunuyor. İki parçanın paylaştığı 14.940 köşe ve dört parçanın paylaştığı 225 köşe aynı konum, normal, teğet, renk ve UV kaydını kullanıyor. Bu noktalardaki en büyük yüzey yüksekliği farkı 0 m.
- Referans ve parçalı dosyalarda tüm ikili içerik birebir aynı. Tek fark GLB içindeki parça başına üçgen sayısı. Referansta 524.288, diğerinde 2.048. Malzeme ve doku çözünürlüğü sabit.
- [Metal derinlik testinde](depth.txt) 16 farklı kamera konumunda ana derinlik, üç güneş gölgesi kademesi ve 19.555.200 yansıma derinlik örneği eşleşti. Test diğer bütün ayarları sabit tutarak karşılaştırma motorundan yalnızca parça tablosunu kaldırdı.

## Görüntü denetimi

[37 karelik rota](route.tsv) manzaradan yamaca, ardından su hizasına iner. Kamera iki yönde x=0 sınırını geçer. Son bölümde yüksekten bakar. Her arazi sürümünde aynı 37 kare Metal ve WebGPU’da ayrı ayrı kaydedildi. [Dosya özetleri](build.txt) çekimler için kullanılan paketleri gösterir.

| Karşılaştırma | Ortalama RGB farkı | Hareket farkı | 32’yi aşan piksel sayısı |
|---|---:|---:|---:|
| [Metal ve WebGPU, tek parça](single.tsv) | 0,020370 | 0,039745 | 4 |
| [Metal ve WebGPU, bölünmüş](tiles.tsv) | 0,020671 | 0,040159 | 7 |
| [Metal, tek parça ve bölünmüş](metal.tsv) | 0,002062 | 0,004029 | 0 |
| [WebGPU, tek parça ve bölünmüş](web.tsv) | 0,000816 | 0,001434 | 3 |

RGB farkı 0–255 ölçeğinde kanalların ortalama mutlak farkıdır. Hareket farkı ardışık karelerin RGB değişimlerini karşılaştırır. Eşik sayıları tüm karelerin toplamıdır. Rotada yeni bir çatlak veya sürekli ışık çizgisi görmedik. Renkler birebir eşleşmedi. WebGPU’da iki sürüm arasındaki 32’yi aşan üç örnek 17, 24 ve 25. karelerdeydi. Kaynağı kesinleşmedi. WebGPU derinliği ayrıca okunmadı.

## Performans

[İki tur ortalamaları ve p95](summary.tsv) · [Ham süreler](timings.tsv) · [Üçgenler ve çizim çağrıları](terrain.tsv) · [GPU profilleri](stages.tsv) · [Başlangıç ve bellek](load.tsv) · [Tarayıcı](browser.tsv) · [Derleme](bench-build.txt)

| Platform | Düzen | Ortalama | p95 | FPS | 16,67 ms içinde |
|---|---|---:|---:|---:|---:|
| Metal | Tek parça | 21,96 ms | 28,06 ms | 45,54 | 21/360 |
| Metal | Bölünmüş | 21,39 ms | 26,89 ms | 46,75 | 41/360 |
| WebGPU | Tek parça | 21,44 ms | 26,80 ms | 46,64 | 47/360 |
| WebGPU | Bölünmüş | 21,03 ms | 26,30 ms | 47,55 | 43/360 |

Ana kameranın gönderdiği arazi üçgenleri 180 karede 94.371.840’tan 34.590.720’ye indi. **%63,35 daha az arazi üçgeni** çizildi. Bitişik parçalar birleştirildiğinde dahi arazi çizim çağrıları 180’den 2.113’e çıktı. Tüm sahnenin ortalama süresindeki fark Metal’de 0,57 ms ve WebGPU’da 0,41 ms. WebGPU’da 60 FPS bütçesindeki kare sayısı dört azaldı. Metal’de sahne geometrisi 6,28 ms, yansıma geometrisi 5,23 ms ve yansıma aydınlatması 3,38 ms sürdü. Aşamalar örtüştüğü için süreler toplanmaz.

Metal’de iki başlangıcın ortalamasında yükleme ve ilk kare tek parçada 701 ms, bölünmüş sürümde 712 ms sürdü. Tüm sürecin tepe yerleşik belleği ortalama 348,8 ve 352,0 MiB, tepe bellek ayak izi 1.663,3 ve 1.663,8 MiB ölçüldü. Aradaki küçük farkı tek başına araziye bağlayamayız. Parça kutularının alanı 24 bayttan 6.144 bayta çıktı. WebGPU bellek tüketimi bu ölçüme dahil değil.

[W06 yönteminde](../water/README.md) olduğu gibi 32 ısınma karesi ve 180 adımda bir tam tur kullanıldı. Sıra tek, parçalı, parçalı, tek. Ölçüm paneli kapalıydı. GPU zaman damgaları ayrı turlarda alındı. FPS her karede GPU’yu bekleyen testten hesaplanıyor. Editör görüntüsündeki sayaç ısınma sırasında panel açıkken alınmıştır. Video 60 Hz simülasyondan 30 kare/s olarak kaydedilmiştir. Adaptör takılıydı, pil yaklaşık %76’dan %74’e indi. Sıcaklık ve arka plan yükü sabitlenmedi. Sonuçlar M1 veya UE5 doğrulaması sağlamaz.

Ayrıca önceki sürümde bulunan [Orman Gölü’nü aynı kamera turunda](lake.tsv) kontrol ettik. Metal’de panel kapalı iki turun ortalaması [W06’da](../water/summary.tsv) 23,34 ms, A01’de 23,36 ms çıktı. Bu fark turdan tura değişimin altında.

## Tekrarlama

Proje kökünde Node 25, macOS, Chrome, Rust ve [WebGPU test araçları](../../GUIDE.tr.md#doğrulama) ile çalıştırılır. İki arazi dosyası geçici bir çalışma dizininde aynı model yolundan sunulur. Görüntü komutu her çalıştırmada yeni bir çıktı klasörü bekler.

```sh
node scripts/valley-land.mjs
node scripts/check-valley-grid.mjs
npm run build
cargo build --release --locked --bin luma-engine --example platform_check
cargo build --release --locked --lib --target wasm32-unknown-unknown
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
cargo test --locked --release --lib valley_tiles_preserve_depth -- --ignored --nocapture --test-threads=1
node scripts/check-valley.mjs .tools/valley/review
node scripts/valley-bench.mjs .tools/valley/tour
```

Yalnızca hazır parçalı sahneyi iki platformda karşılaştırmak için `npm run test:platform -- --scene valley` yeterli. [Kamera kaydı](../../examples/lake_clip.rs) için `cargo run --release --locked --example lake_clip -- --valley` çıktısını 1920 × 1080 RGBA, 30 kare/s olarak FFmpeg’e aktarın.
