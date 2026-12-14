# Gövde arkasındaki bitkiler ve güneş gölgeleri · P10

15 Aralık 2026 · Apple M3 Pro · Metal · 1920 × 1080 · Quality

**Orman Gölü turunda güneşe gönderilen bitki üçgenleri %33,5 azaldı.** Tüm karenin süresi ortalama 1,17 ms kısaldı. Yoğun ormanda kameraya %8,1 ve güneşe %5,3 daha az bitki üçgeni gönderildi. Ormanın toplam süresindeki kazanç ölçümden ölçüme değişti.

## Aynı uygulamada eleme kapalı ve açık

| Sahne ve kamera | Önce | Sonra | Ortalama FPS | Kare süresindeki düşüş |
| --- | ---: | ---: | ---: | ---: |
| Orman · açılış | 24,55 ms | 24,48 ms | 40,7 → 40,9 | %0,3 |
| Orman · tam tur | 21,91 ms | 21,88 ms | 45,6 → 45,7 | %0,2 |
| Göl · açılış | 31,08 ms | 28,35 ms | 32,2 → 35,3 | %8,8 |
| Göl · tam tur | 26,41 ms | 25,24 ms | 37,9 → 39,6 | %4,4 |

[Metal kayıtları](plant-culling/metal.txt) her sahnede iki ayrı A–B–B–A dizisini içerir. [Ölçüm aracı](../examples/plant_culling.rs) aynı derlemede A için önceki çizim yolunu, B için yeni elemeyi açar. Her blok aynı kamera, rüzgâr ve ışık saatiyle başlar. İlk 32 kare ısınmadır. Her sürümde 4 × 32 sabit ve 4 × 120 hareketli kare ölçüldü. Her karede GPU’nun bitmesi beklendi. Süreler CPU ve GPU’yu birlikte kapsar. Panel, piksel okuma ve zaman damgası ölçümü kapalıydı. FPS, dört bloğun ortalama kare süresinden hesaplandı.

Orman turunun iki dizisinde kare süresi sırasıyla %0,71 kısaldı ve %0,37 uzadı. Göl turunda her iki dizide de kısaldı. Gölün p95 süresi 30,46 → 29,79 ms ve 31,71 → 29,44 ms oldu. Makine prize bağlıydı. Adaptör, sıcaklık ve arka plan yükü sabitlenmedi. Farklı günlerdeki FPS değerleri doğrudan kıyaslanamaz. 60 FPS için 16,67 ms gerekir. M1 ve UE5 doğrulamaları açık.

## İki oyuncu paketini karşılaştırma

[180 karelik tam turlar](plant-culling/packages.tsv) önceki uygulamanın (`82c9284`) ve yeni `Luma.app` paketinin doğrudan karşılaştırmasıdır. Her sahnede paketler A–B–B–A sırasıyla ayrı süreçlerde, panel ve profil kapalı, `--bench-frames` ile çalıştı. Sahne ve JavaScript yükleyicisinin aynı olduğu dosya düzeyinde denetlendi. Her paket ve sahne için iki turun 360 kare süresi birlikte değerlendirildi.

| 1080p oyuncu | Ortalama süre | p95 | FPS |
| --- | ---: | ---: | ---: |
| Orman | 21,69 → 20,98 ms | 26,38 → 26,00 ms | 46,1 → 47,7 |
| Göl | 23,74 → 22,64 ms | 27,71 → 26,99 ms | 42,1 → 44,2 |

Bu ölçümde gölün 60 FPS bütçesine ulaşması için 5,97 ms daha gerekiyor. Ormanda eski paketin iki turu arasında 1,69 ms fark var. Bu fark 0,71 ms’lik ortalama kazançtan büyük. Orman için hız artışını kesin kabul etmiyoruz. Paket ölçümünün turu daha uzun, kamera adımı daha küçük ve oyun betiği her karede çalışıyor. Üstteki 120 karelik deneyi kendi referansıyla değerlendirmek gerekir.

Bir 180 karelik turda gövde arkasında ormanda 1.092 parça ve 3.053.515 üçgen, gölde 1.499 parça ve 7.930.545 üçgen atlandı. Bunlar kareler boyunca toplanan sayaçlardır. Aynı bitki birden çok karede sayılabilir. Uygulamadaki `Camera occlusion` satırı duvar ve araziyi, `Trunk occlusion` satırı ağaç gövdelerini sayar.

## GPU’ya gönderilen bitki geometrisi

| Tam turda kare başına | Yoğun orman | Orman Gölü |
| --- | ---: | ---: |
| Ana kamera üçgenleri | 1.130.581 → 1.039.394 | 1.530.651 → 1.455.822 |
| Üç güneş haritasının toplam üçgenleri | 2.424.017 → 2.296.742 | 6.164.557 → 4.100.056 |
| Opak gövdenin tamamen örttüğü parça | 6,17 | 8,95 |
| Gövde arkasında atlanan üçgen | 17.409 | 47.170 |
| Kamera çizim çağrıları | 73,30 → 90,80 | 38,62 → 47,44 |
| Güneş çizim çağrıları | 19,09 → 34,11 | 21,00 → 41,77 |

Parça bir modelin tek malzeme bölümüdür. Aynı bitki birden fazla parça içerebilir. Gövde sayacı yalnız ana kamerayı kapsar. Tam parçalara ek olarak gövdenin arkasındaki üçgen gruplarını da üçgen sayacına dahil eder. Görüş alanı ve rüzgâr sınırıyla atlananlar ayrıca toplamları düşürür. Çağrılar yalnız indisli bitki çizimlerini kapsar. Uzak ağaç görsellerinin kendi çağrıları bu sayaca girmez.

## GPU zamanları

[Metal zaman damgaları](plant-culling/gpu.txt) ayrı bir A–B–B–A dizisinde, blok başına 120 karelik tam turla ölçüldü. Her satır geçişin ilk ve son zaman damgası arasındaki ortalama süredir. Geometri geçişi sahnedeki diğer modelleri de kapsar. GPU bu geçişleri örtüştürebilir. Süreler toplanamaz.

| Geçiş · ms | Orman | Göl |
| --- | ---: | ---: |
| Kamera geometrisi | 4,75 → 4,69 | 7,30 → 7,14 |
| Yakın gölge | 4,45 → 4,33 | 2,02 → 2,14 |
| Orta gölge | 4,23 → 4,08 | 4,09 → 3,43 |
| Uzak gölge | 3,78 → 3,70 | 4,40 → 3,63 |
| Tüm GPU aralığı | 19,72 → 19,37 | 23,89 → 22,62 |

En büyük düşüş gölün orta ve uzak gölgelerinde görüldü. Yakın gölge aralığı bu ölçümde 0,12 ms uzadı. Ormanda GPU aralığı ortalama 0,35 ms kısaldı. Fazladan görünürlük denetimleri ve çizim çağrıları da tüm karenin maliyetine girer. Bu tek ölçümle bunların payları ayrı ayrı belirlenemez.

## Hangi bitki atlanıyor?

- [Gövde denetimi](../src/renderer/trunk.rs) çamın gerçek kabuk üçgenlerini ve dikişlerini inceler. Yalnız kapalı, opak ve tam ayrıntıda çizilen gövde şeritleri kullanılabilir. Uygun olmayan modeller normal biçimde çizilir.
- [Ana kamera](../src/renderer/woods.rs) bir bitkiyi veya üçgen grubunu yalnız tüm sınırı güvenli gövde alanının arkasında kaldığında atlar. Kenarlarda piksel ve rüzgâr payı vardır. Yaprak araları, iki gövde arasındaki boşluk ve eşit derinlikler korunur.
- [Güneş](../src/renderer/receivers.rs) ana kameraya veya göl yansımasına ulaşabilen gölgeleri ayrı hesaplar. Kameradan gizlenen nesne hâlâ gölge düşürebilir. Güneşteki en büyük kazanç, göl varken iki kameranın da göremediği yerlere giden gölgeleri elemekten gelir.
- [İndis grupları](../src/renderer/tree_ranges.rs) her ayrıntı seviyesinde ayrı tutulur. Güneş için aynı aralıklar birleştirilir. Kamerada çizim sırası korunur. Küçük kesimlerde çizimi bölmemek çağrı artışını sınırlar. Ayrıntı eşikleri, rüzgâr animasyonu, gölge filtresi, TAA ve çözünürlük aynı kaldı.

Mevcut CPU görünürlük denetimini genişlettik. GPU’da derinlik piramidi daha karmaşık engelleri de kullanabilir. Ek derinlik geçişi, hareketli yapraklar ve önceki kareden yeni açılan bölgeler için ayrı doğrulama gerektirir. Yeni kütüphane, dış kod veya model eklenmedi.

## Görüntü denetimi

[Metal testi](../src/renderer/shadow_test.rs) 960 × 540 çözünürlükte hareket eden bir çam, orman ve göl için 16’şar kareyi karşılaştırdı. 48 kamera derinliği çifti bit düzeyinde eşleşti. Ön plandaki çam çekilince gövde arkasında elenen parça sayısı sıfıra indi, yerine dönünce tekrar arttı. Bu testte görüşe bağlı gölge daraltmasını kapatarak 27 güneş haritası çiftini de kontrol ettik. Yalnız en uzak kademenin okunmayan iç alanında fark kabul edildi. Ayrı bir testte rüzgâr durduğunda ve kamera 180° döndüğünde ormanın ve gölün orta gölge haritası yeniden çizilen referansla eşleşti.

[1080p kare kayıtlarında](plant-culling/frames.tsv) `metal` ve `web` önceki sürümle yeni sürümü kendi platformunda karşılaştırır. `parity` yeni Metal ile yeni WebGPU arasındaki farktır. Her satır aynı girdi ve kamera rotasındaki bir kare çiftidir. Sahne başına 37 çiftte hareket, geri dönüş, duraklama ve ani kamera geçişi vardır. Göl rotası kıyıya da yaklaşır. Bu defa görüşe bağlı gölge daraltması, DDGI, hacimsel sis, rüzgâr, TAA ve gölde ayna açıktır.

| Karşılaştırma | Ortalama mutlak kanal farkı / 255 | En büyük tek kanal farkı / 255 | Farkı 32’yi aşan piksel sayısı |
| --- | ---: | ---: | ---: |
| Orman · Metal önce → sonra | 0,001491 | 26 | 0 |
| Orman · WebGPU önce → sonra | 0,002040 | 52 | 1 |
| Göl · Metal önce → sonra | 0,000583 | 19 | 0 |
| Göl · WebGPU önce → sonra | 0,001143 | 111 | 74 |
| Orman · Metal ↔ WebGPU | 0,076088 | 119 | 63 |
| Göl · Metal ↔ WebGPU | 0,031983 | 145 | 178 |

Her satır 76.723.200 piksel konumunu kapsar. Son renkler birebir eşleşmedi. Gölün tarayıcı karşılaştırmasında 74 konumun 70’i hareketin ilk iki karesinde görüldü. Orman ve göl dışındaki küp, fener ve atölye sahneleriyle birlikte toplam 185 Metal–WebGPU çifti kontrol edildi.

[Tarayıcıda aynı göl rotasını](plant-culling/repeat.tsv) yeni sürümle bir kez daha kaydettik. İlk harekette eski ve yeni sürüm arasında 32 birimi aşan 57 piksel, yeni sürümün kendi iki kaydı arasında da aynı sayıda ve aynı tepe konumunda görüldü. Eski sürüm ile ikinci kayıt arasında o karede bu eşiği aşan piksel yoktu. 37 karedeki en yüksek tek kanal farkı yeni sürümün kendi iki kaydında da 111 oldu. Tek bir renk farkından geometri kaybı sonucu çıkarılamıyor. Tarayıcıdaki bu değişkenlik devam ediyor.

## Tekrar ölçmek için

```sh
npm run build
for scene in nature lake; do
  cargo run --locked --release --example plant_culling -- --scene "$scene"
  cargo run --locked --release --example plant_culling -- --scene "$scene" --profile
done
cargo test --locked --release --lib -- --ignored --test-threads=1
npm run test:render
npm run test:platform
npm run test:platform -- --scene lake --no-build
```
