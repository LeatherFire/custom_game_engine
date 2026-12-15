# Açık Okyanus · W05

15 Aralık 2026 · [13 saniyelik Metal kaydı](ocean.mp4) · [Editör](editor.jpg) · [Eşlenmiş Metal karesi](ocean-metal.png) · [Aynı an WebGPU’da](ocean-webgpu.png) · [Teknik karar](../../roadmap/OCEAN.md) · [Uygulama](../../ARCHITECTURE.md#açık-okyanus)

![Açık okyanusta bazalt kemer ve güneşin yansıması](ocean.png)

**A** ile okyanusu, **D** ile [Ege Koyu’nu](sea.png) açın. **W** kısa dalgaları yatıştırır. Rüzgâr durduğunda uzaktan gelen uzun dalgalar sürer. [Rüzgârlı](low.png) ve [sakin](calm.png) karelerde aynı kamera ve sabit gök var. [Yüksekten](high.png) ve [sahne merkezinden yaklaşık 1,9 km uzakta](far.png) gök dinamiktir. Videonun her saniyesinde 60 adım hesaplandı ve her iki kareden biri yazıldı. Oynatma hızı 30 FPS.

## Hareketli kamera · Apple M3 Pro · Metal · 1080p Quality

[Ham kare süreleri](tour.tsv) panel kapalı, GPU her karede beklenerek ölçüldü. Her koşulda 180’er karelik iki tam tur var. Oynatıcı sırası her sahnede A1, B1, B2, A2. Mac güç kaynağına bağlıydı, pil %80’di. Adaptör gücü, sıcaklık ve arka plan yükü sabitlenmedi. P95 karelerin %95’inin aşmadığı süreyi ifade eder.

| Sahne | Ortalama | P95 | FPS |
| --- | ---: | ---: | ---: |
| Okyanus A · su kapalı | 5,62 ms | 7,50 ms | 178,0 |
| Okyanus B · su açık | 8,05 ms | 9,91 ms | 124,3 |
| Ege Koyu A · W04 | 21,68 ms | 27,58 ms | 46,1 |
| Ege Koyu B · W05 | 22,24 ms | 29,00 ms | 45,0 |

Okyanusta suyun açılması kare başına ortalama 2,43 ms ekledi. Kayalıklar ve gökyüzü iki koşulda da çizildi. Koyda su iki koşulda da açık. W04 oynatıcısı ile aynı rotada yeni sürümün farkı +0,57 ms. Daha yoğun geometri ve bitki içeren koy 16,67 ms hedefinin 5,58 ms üzerinde. Koy için iki koşul arasındaki farkın tamamını tek bir GPU işlemine atfetmek mümkün değil. Tarayıcı FPS’si, M1 ve UE5 bu ölçümün dışında.

## Sabit kameralar

[Okyanus](metal.txt) ve [koy](cove.txt) ayrı koşuldu. Her kamera ve koşul için 32 ısınma, 24 ölçüm karesi, ayrıca 4 GPU zaman örneği var. Geçişlerin süreleri örtüşebilir. Editör görüntüsündeki ilk FPS değeri panel açıkken alınan kısa bir örnektir. Tablodaki süreler ms cinsinden.

| Kamera | Kuru | Sulu | Sulu p95 | FFT ve filtreler | Yüzey |
| --- | ---: | ---: | ---: | ---: | ---: |
| Açılış | 5,230 | 7,351 | 9,440 | 0,547 | 1,690 |
| Yüksekten | 5,256 | 8,618 | 9,804 | 0,479 | 2,430 |
| Su hizası | 3,605 | 5,481 | 6,910 | 0,371 | 2,112 |
| Su hizası, rüzgâr kapalı | 3,620 | 5,047 | 5,321 | 0,425 | 1,209 |
| Uzak ufuk | 5,034 | 7,447 | 9,599 | 0,341 | 1,975 |

## Kalite kontrolleri

- [FFT testi](fft.txt) her dalga katmanında dört noktanın yüksekliğini, iki yatay hareketini ve düşey hızını ayrı bir doğrudan toplamla karşılaştırdı. Tüm örnekler yarı hassasiyet toleransında kaldı. Bir sonraki karede üç konum bileşeninin korunduğu da kontrol edildi.
- [Kıyı testi](solver.txt) 810 kare içinde 54 ayrı zamanda girişin orta 24 metresini kontrol etti. Açık su verisinden hesaplanan seviye ile sığ suyun ulaştığı seviye arasında 10.422 örnekte en büyük fark 0,0521 mm. Bu sayı girişteki uyumu gösterir. Gerçek deniz yüksekliği tahmininin doğruluğunu ölçmez. 795 kum hücresi ıslandı, 205’i su yüzüne çıktı, 188’inde kademeli kuruma gözlendi.
- [Yanal kamera hareketinde](glints.tsv) 59 ardışık kare üçlüsü incelendi. 480 × 60 piksellik iki şeritte önceki kareye göre ortalama parlaklık farkı sırasıyla 255 üzerinden 0,504 ve 1,356. İki komşu kareden de 32’den fazla sapan parlak veya koyu piksel sayısı her iki bölgede 1.699.200 örnekte sıfır. Bu test tüm kamera ve ışık koşullarını kapsamaz.
- [Aynı derlemeden](build.txt) 37 [okyanus](parity.tsv) ve 37 [koy](cove-parity.tsv) kare çifti. Metal ve WebGPU arasındaki ortalama mutlak kanal farkı 255 üzerinden sırasıyla 0,018707 ve 0,034779. En az bir kanalın mutlak farkının 32’yi aştığı piksel sayıları 29 ve 18. Görüntüler bire bir aynı değil.

## Bellek ve sınırlar

Üç adet 256 × 256 alan için başlangıç katsayıları, ara sonuç, yer değiştirme ve geçmiş tamponlarının her biri 3 MiB. Dokuz RGBA16F katman ve alt çözünürlükleri yaklaşık 6 MiB. Açık yüzeyin 32 bit indisleri 3,375 MiB. Toplam yaklaşık 21,38 MiB. Bunlar kaynak boyutlarından hesaplanan ek alanlar. Sürücü, ortak çizim hedefleri ve kaya modeli bu hesaba dahil değil. Koyda ayrıca yaklaşık 8,5 MiB sığ su durumu ve daha büyük bir indis tamponu var. Su kapalıyken dalga kaynakları bırakılır.

Dalgalar periyodik. Uzaktan bazı desenler seçilebilir. Açık okyanusta kayalıkların yansıması ekran dışına çıkınca ayrıntı kaybedebilir. Adalar ve hareketli nesneler dalgaların yolunu henüz değiştirmiyor. Koy tek yönde besleniyor. Kıvrılıp kapanan dalgalar ve su altı kamerası kapsam dışında.

## Yeniden üretim

Hazır GLB depoda. Yalnızca kayalıkları yeniden üretmek için Node 25 ile ilk komut gerekir. İki sürümü karşılaştırmak için önceki oynatıcıyı ayrı tutup aynı koy komutunu iki sürümde de çalıştırın.

```sh
node scripts/ocean-land.mjs
npm run build
cargo test --locked --release --lib ocean_ -- --include-ignored --nocapture --test-threads=1
cargo test --locked --release --lib sea_ -- --include-ignored --nocapture --test-threads=1
cargo run --locked --release --example ocean_check -- .tools/ocean/shots
cargo run --locked --release --example sea_check -- .tools/ocean/shots
npm run test:platform -- --scene ocean
npm run test:platform -- --scene sea --no-build
npm run app
output/Luma.app/Contents/MacOS/Luma --scene ocean --bench-frames
output/Luma.app/Contents/MacOS/Luma --scene ocean --no-water --bench-frames
output/Luma.app/Contents/MacOS/Luma --scene sea --bench-frames
cargo run --locked --release --example lake_clip -- --ocean | ffmpeg -f rawvideo -pix_fmt rgba -s:v 1920x1080 -framerate 30 -i pipe:0 -an -vcodec libx264 -threads 3 -pix_fmt yuv420p -crf 20 -preset medium -movflags +faststart ocean.mp4
```
