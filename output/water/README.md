# W06 · 1080p su sahnelerinde kare süresi

[Çevrimdışı karşılaştırmayı aç](index.html) · [Özet](summary.tsv) · [Kare süreleri](timings.tsv) · [GPU aşamaları](stages.tsv) · [Bitki çizimleri](plants.tsv) · [296 kare çifti](parity.tsv)

**15 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · Quality**. İlk üç sahnede aynı sorun var. Su kapalıyken bile ortalama kare süresi 60 FPS için ayrılan 16,67 ms’yi geçiyor. Her iki platformda da su açıkken en uzun GPU aşaması ana kameranın sahne geometrisini çizmesi. Açık okyanusta en uzun aşama bulutlar ve 360 karenin tümü hedef sürenin içinde.

## Kamera turları

Değerler milisaniye cinsinden. Fark, iki su açık turun ortalamasından iki su kapalı turun ortalamasını çıkarır. P95, 360 karenin %95’inin aşmadığı süre. Son üç sütun su açık ölçüldü. FPS, 1.000’in ortalama kare süresine bölünmesiyle hesaplanır. Sonuçlar canlı pencere hızını ölçmüyor.

| Metal | Su kapalı | Su açık | Fark | P95 | FPS | ≤ 16,67 ms |
|---|---:|---:|---:|---:|---:|---:|
| Orman Gölü | 18,04 | 23,34 | +5,29 | 26,96 | 42,8 | 0/360 |
| Orman Nehri | 20,95 | 24,43 | +3,48 | 33,63 | 40,9 | 3/360 |
| Ege Koyu | 18,75 | 22,25 | +3,50 | 28,54 | 44,9 | 11/360 |
| Açık Okyanus | 4,98 | 7,78 | +2,80 | 9,55 | 128,5 | 360/360 |

| WebGPU | Su kapalı | Su açık | Fark | P95 | FPS | ≤ 16,67 ms |
|---|---:|---:|---:|---:|---:|---:|
| Orman Gölü | 17,31 | 21,33 | +4,02 | 24,30 | 46,9 | 0/360 |
| Orman Nehri | 20,19 | 23,32 | +3,14 | 31,80 | 42,9 | 18/360 |
| Ege Koyu | 18,00 | 21,18 | +3,18 | 26,70 | 47,2 | 34/360 |
| Açık Okyanus | 4,24 | 6,49 | +2,25 | 8,10 | 154,1 | 360/360 |

## İlk olarak neye bakalım?

1. **Ana kameranın opak yüzeyleri.** Metal’de göl, nehir ve koy için ortalamadan sırasıyla 6,67, 7,76 ve 5,59 ms kazanmak gerekiyor. Ana kameranın G-buffer geçişi bu sahnelerde 6,93, 6,03 ve 6,35 ms sürdü. WebGPU aynı sırayla 6,77, 6,02 ve 5,58 ms verdi. Metal’de ayrı bir tanı turunda opak yüzeyler 5,97, 5,34 ve 3,98 ms, yaprak ve maskeler 0,90, 0,66 ve 2,16 ms sürdü. Sonraki deneyde arazi, kaya ve gövdelerin örtülü kısımlarını ayrı ayrı sayalım. Mevcut ölçüm hangi nesnenin sorumlu olduğunu ayırmıyor.
2. **Göl ve nehir yansımaları.** Metal’de yansıma kamerası geometri için 5,38 ve 4,36 ms, aydınlatma için 4,45 ve 3,76 ms harcadı. Su yüzeyi 0,89 ve 0,91 ms sürdü. Su açıldığında [ana kameranın çizdiği bitki üçgenleri ve çizim sayıları](plants.tsv) iki tekrarda da sabit kaldı. [Yansımanın da gölge aldığı alan](../../src/renderer.rs) hesaba girince güneş için çizilen bitki üçgenleri gölde %4,4 ve nehirde %9,0 arttı. Koyda değişmedi. Su açık ve kapalı farkına bu ek işler de dahil.
3. **Koy ve okyanus.** Metal’de koyun su yüzeyi 2,47 ms, açık deniz dalgalarını hesaplayan FFT 1,69 ms, kıyı akışı 0,23 ms sürdü. Açık okyanusta bulutlar 2,32 ms, su yüzeyi 1,75 ms, FFT 1,46 ms sürdü. Seyrek kayalık okyanus ile yoğun ormanın içerikleri farklı. İki sahnenin toplam sürelerinden su tekniğinin hızını çıkaramayız.

Aşamalar örtüşüyor. Bu süreleri toplayarak kazanılabilecek süreyi hesaplayamayız. Ayrıntılı tanı turu G-buffer çizimini bölüp ek bellek işlemleri yapıyor. [Göl](lake-detail.txt), [nehir](river-detail.txt), [koy](sea-detail.txt) ve [okyanus](ocean-detail.txt) kayıtlarını yalnızca tanı için kullanıyoruz. Bu çalışmada çizim kalitesi ve motorun varsayılanları korundu. Herhangi bir hız kazanımı iddia etmiyoruz.

## Görüntü denetimi

Her sahne ve su durumu için 37 eşlenmiş Metal ve WebGPU karesi var. Değerler 0–255 ölçeğinde ortalama mutlak RGB farkı ve ardışık karelerdeki RGB değişiminin platformlar arasındaki ortalama mutlak farkı. Düşük ortalama, tüm piksellerin eşleştiği anlamına gelmez. [Piksel eşikleri ve uç değerler](parity.tsv) ayrıca saklandı.

| Sahne | RGB açık | RGB kapalı | Hareket açık | Hareket kapalı |
|---|---:|---:|---:|---:|
| Göl | 0,03130 | 0,03341 | 0,05862 | 0,06215 |
| Nehir | 0,03898 | 0,04452 | 0,07467 | 0,08520 |
| Koy | 0,03473 | 0,03319 | 0,06612 | 0,06268 |
| Okyanus | 0,01871 | 0,01441 | 0,03669 | 0,02365 |

[İnceleyicide](index.html) 00, 06, 12 ve 36 numaralı kareler için toplam 64 özgün 1080p PNG bulunur. Üst köşedeki etiketler özgün dosyayı açar. Görüntü rotası suya yaklaşır ve açı değiştirir. Grafikteki sabit hızlı dönüş turu ayrı ölçülür. Çekim sırasında ölçüm yapılmaz.

## Yöntem ve tekrar

- [Tek komut](../../scripts/check-water.mjs) için macOS’ta `npm run bench:water` çalıştırılır. [Platform testinin](../../GUIDE.tr.md#doğrulama) gereksinimlerine ek olarak GPU zaman damgası desteği gerekir. Derleme ve ölçümler sırayla yapılır. Ham çekimler `output/playwright/platform-frames-*` altındadır. Komut yeni raporu `.tools/water-*/report/index.html` altında açılmaya hazır bırakır. Ham dosyalar ve derlemeler korunuyorsa `npm run bench:water -- --report .tools/water-XXXXXX` aynı klasördeki verilerden tekrar üretir.
- Her turda aynı TS oyunu, 32 ısınma karesi ve 180 adımda tam kamera dönüşü kullanılır. Simülasyon adımı 1/60 saniyedir. Önce su kapalı, sonra iki kez açık, son olarak kapalı ölçülür. 5.760 karenin tümünde panel ve GPU sayaçları kapalıdır. İlk dönüşteki yüksek süreler dahil tüm örnekler tutulur. Farklar yuvarlamadan önce hesaplanır.
- [Metal](../../src/main.rs) ekran dışı hedefte aygıtı, [WebGPU](../../scripts/water/web.mjs) Chrome tuvalinde kuyruğu her karede bekler. JS ve bekleme maliyetleri farklıdır. Platformlar arasında hız sıralaması yapmıyoruz. [Tarayıcı ve varlıklar](web.tsv) ile [derleme özetleri](build.txt) kaydedildi.
- Her koşul için ek bir turda [GPU süreleri](stages.tsv) kaydedildi. 16 turda toplam 2.880 kare ölçüldü, atlanan kare yok. Aşama ortalaması çalışmadığı karelerde sıfır içerir. Ham aralık ve yalnızca etkin karelerin ortalaması ayrı sütunlardadır. Ek dört Metal tanı turu bu sayılara dahil değildir.
- Ölçüm sırasında güç kablosu takılıydı, pil yaklaşık %78’den %76’ya düştü. Arka plan yükü, adaptör gücü ve sıcaklık sabitlenmedi. İki tekrar küçük farkların kalıcı olduğunu göstermeye yetmez. M1 ve UE5 doğrulamaları bekliyor.
