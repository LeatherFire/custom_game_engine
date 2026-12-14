# Aynı ağaç parçalarını birlikte çizme · P11

15 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · Quality

**Kamera turunda ana kameranın bitki çizim çağrıları ormanda %33,0, gölde %28,5 azaldı.** Gölün yansıma kamerasında bütün sahne için çağrılar %15,1 azaldı. Gönderilen bitki üçgenleri ve güneş geçişi korundu. Tüm sahnenin kare süresinde düzenli bir hızlanma ölçemedik.

## Aynı derlemede gruplama kapalı ve açık

[Metal kayıtlarında](tree-batches/metal.txt) A önceki P10 görünürlük denetimini kullanır. B aynı listeye [ağaç gruplamayı](../src/renderer/tree_batches.rs) uygular. [Ölçüm aracı](../examples/plant_culling.rs) her sahnede A–B–B–A sırasıyla blok başına aynı 32 ısınma karesini, ardından açılışta 32 veya turda 120 ölçüm karesini çalıştırır. Aynı saat, kamera ve rüzgâr kullanılır. Süre GPU’nun bitişini içerir. Panel, GPU profili ve görüntü okuma kapalıdır.

| Sahne | Ana kamerada bitki çağrısı/kare | Aynada tüm çağrılar/kare | Ortalama süre | FPS |
| --- | ---: | ---: | ---: | ---: |
| Orman · açılış | 167,28 → 104,34 | — | 22,34 → 22,09 ms | 44,8 → 45,3 |
| Orman · tur | 90,80 → 60,82 | — | 19,74 → 19,69 ms | 50,7 → 50,8 |
| Göl · açılış | 65,25 → 47,50 | 47,94 → 42,25 | 24,52 → 24,13 ms | 40,8 → 41,4 |
| Göl · tur | 47,44 → 33,94 | 43,11 → 36,62 | 22,37 → 22,28 ms | 44,7 → 44,9 |

Turda p95 ormanda 22,99 → 23,99 ms, gölde 25,78 → 25,63 ms. Kamera sayacı indisli bitki çizimlerine aittir. Uzak ağaç görsellerini kapsamaz. Turda kare başına bitki üçgenleri iki sürümde de ormanda 1.039.394, gölde 1.455.822. Güneş için çağrılar ormanda 34,11 ve gölde 41,77 olarak kaldı.

## Oyuncu paketleri

[180 karelik turlarda](tree-batches/packages.tsv) A önceki uygulamadır (`0c1f120`), B yeni pakettir. `--bench-frames` ile sahne başına A–B–B–A sırasıyla dört ayrı süreç başlatıldı. Aynı paket için iki turun 360 kare süresi bir arada değerlendirildi. Her karede oyun betiği de çalıştı.

| Sahne | Ana kamerada bitki çağrısı / 180 kare | Ortalama süre | p95 | FPS |
| --- | ---: | ---: | ---: | ---: |
| Orman | 16.322 → 10.932 | 19,76 → 19,87 ms | 22,78 → 22,77 ms | 50,6 → 50,3 |
| Göl | 8.497 → 6.114 | 22,26 → 22,19 ms | 25,84 → 25,70 ms | 44,9 → 45,1 |

İki ayrı turda da paketlerin toplam bitki üçgenleri birebir aynı çıktı. Ormanda kameraya 186.713.568, güneşe 413.150.163 üçgen, gölde kameraya 262.606.262, güneşe 735.313.225 üçgen gönderildi. Her turda güneş sırasıyla 6.161 ve 7.523 çağrı kullandı.

Gruplama CPU’da da çalışıyor. Çizim çağrılarının azalması aynı üçgenlere uygulanan gölgelendirme ve ekran efektlerinin maliyetini düşürmüyor. Paket turunda ormanın kare süresi 0,11 ms uzadı, gölün süresi 0,07 ms kısaldı. Makine prize bağlıydı. Adaptör kapasitesi, sıcaklık ve arka plan yükü sabitlenmedi. Farklı oturumlardaki mutlak FPS değerlerinden hızlanma sonucu çıkarmıyoruz. 60 FPS için kare başına 16,67 ms gerekiyor. M1 ölçümü ve UE5 karşılaştırması bekliyor.

## 1080p renk karşılaştırması

[37’şer karelik kayıtlar](tree-batches/frames.tsv) ileri ve geri hareketi, beklemeyi, ani kamera geçişini ve gölde kıyıya yaklaşmayı içerir. `metal` ve `web` satırları P10 ile P11’in aynı platformdaki sonuçlarıdır. `parity` P11’in Metal ve WebGPU görüntülerini karşılaştırır.

| Sahne ve karşılaştırma | Ortalama mutlak kanal farkı / 255 | En yüksek kanal farkı / 255 | Farkı 32’yi aşan piksel konumu |
| --- | ---: | ---: | ---: |
| Orman · Metal önce → sonra | 0,001060 | 31 | 0 |
| Orman · WebGPU önce → sonra | 0,001715 | 52 | 1 |
| Göl · Metal önce → sonra | 0,000640 | 111 | 10 |
| Göl · WebGPU önce → sonra | 0,001025 | 99 | 59 |
| Orman · Metal ↔ WebGPU | 0,075691 | 119 | 62 |
| Göl · Metal ↔ WebGPU | 0,031391 | 145 | 129 |

Her satır 76.723.200 piksel konumunu kapsar. Son renkler birebir aynı çıkmadı. Gölde en büyük farklar ilk iki hareket karesindeydi. [Önceki sürümün kendi tekrarlarında](plant-culling/repeat.tsv) aynı karelerde, aynı konumlarda 99 ve 111 birimlik tepe farkları görülmüştü. Bu durum tek başına bir ağacın kaybolduğunu göstermez. Aşağıdaki derinlik ve çizim sırası kontrolleri doğrudan geometriyi sınar.

## Görüntü ve geometri

[Metal testi](../src/renderer/shadow_test.rs) ormanı ve gölü 960 × 540 boyutta rüzgâr açıkken 16’şar kamera yönünde çizdi. İki sürümde de kameranın ve güneşin gönderdiği bitki üçgenleri, gövde arkasında kalan parça ve üçgenler, güneş çizim çağrıları ve aynaya gönderilen geometri aynıydı. Ana kamera derinliği 32 çiftin tümünde, göl aynasının okunan alanındaki derinlik 16 çiftin tümünde birebir eşleşti. Bu testte 453 orman ve 214 göl kamera çağrısı, ayrıca 110 ayna çağrısı önlendi.

Ham malzeme rengi ve metal oranı tamponunun kare başına en yüksek ortalama mutlak kanal farkı ormanda 0,000848/255, gölde 0,002931/255 oldu. Gruplama iki tarafta da kapalıyken bağımsız kontrol kayıtlarında da küçük renk farkları görüldü. Renk ölçümünde sıfır fark varsaymıyoruz. Derinlik için bit düzeyinde eşitlik arıyoruz.

[Ek sıralama testi](../src/renderer/tree_batches.rs) gerçek ağaç modelini kullanarak 32 dizide 128’er örneği, bazıları tam üst üste gelecek şekilde dağıtır. Her örneğin tüm verisini ve indis aralığını, yalnızca bir kez çizildiğini ve kesişebilen tüm çiftlerin özgün sırayı koruduğunu kontrol eder.

## Yöntem seçimi

Mevcut wgpu örnekli çizimlerini CPU’da düzenliyoruz. Her iki kamera için görünürlük ve ayrıntı kararı verildikten sonra aynı modele, malzemeye ve üçgen aralığına sahip grupları arıyoruz. Bir grubun atlayacağı ağaçların tamamından rüzgâr payıyla ayrı durması gerekiyor. Bu koşul sağlanmazsa iki yönde de taşımayı denedikten sonra sırayı koruyoruz. Tek harekette en çok 24 örneğin verisi yer değiştiriyor.

Tüm sahneyi indis aralığına göre sıralamak, eşit derinlikte ilk görünen dalı değiştirebilirdi. GPU’da dolaylı çizim ayrı komut tamponları ve iki platformda ek doğrulama gerektirirdi. Mevcut yol yeni GPU geçişi, gölgelendirici, kütüphane veya TypeScript değişikliği gerektirmiyor.

Güneş için ayrı bir kısa denemede, kesişen indis aralıklarını biraz genişletmek iki sahnede de kare başına yaklaşık 1,7–1,8 çağrı azalttı. Ancak yaklaşık 1.060 ek üçgen gerektirdi. Bu denemeyi çıkardık. Güneşin önceki gruplaması ve [P10 görünürlük denetimi](plant-culling.md) korunuyor.

## Tekrar ölçmek için

```sh
npm run build
cargo run --locked --release --example plant_culling -- --scene nature --batching
cargo run --locked --release --example plant_culling -- --scene lake --batching
cargo test --release --locked --lib tree_batching -- --ignored --test-threads=1 --nocapture
npm run test:render
npm run test:platform
npm run test:platform -- --scene lake --no-build
```

`--batching` kullanılmadığında karşılaştırma önceki P10 deneyini çalıştırır. Oyuncu ile editörde yeni gruplama varsayılan olarak açıktır.
