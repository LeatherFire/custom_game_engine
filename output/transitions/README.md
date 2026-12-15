# N02 · Kanat çırpmadan süzülmeye

**15 Aralık 2026 · Apple M3 Pro · 1920 × 1080 Quality**
[6 saniyelik uçuş](flight.mp4) · [Anlık ve yumuşak geçiş yan yana](compare.mp4) · [Native editör](editor.png) · [Karar ve örnek](../../roadmap/ANIMATION.md)

**E** ile Turna Göleti’ni açın. **←** öndeki turnayı süzdürür. Hemen **→** ile yeniden kanat çırptırın. İkinci kuş kendi ritminde kalır. **E** otomatik geçişleri ve kamera takibini yeniden başlatır. [Oyun](../../game/flight.ts) iki otomatik geçiş için farklı başlangıç anları ve 0,55 saniyelik süre kullanır. Oyuncu komutları 0,35 saniyede tamamlanır.

| Metal · 45. kare | Chrome WebGPU · 45. kare |
|---|---|
| [![Metal üzerinde geri dönüş](metal.png)](metal.png) | [![WebGPU üzerinde geri dönüş](web.png)](web.png) |

## Geçişin ortasında geri dönüş

- **Poz.** [Gerçek GLB ile testte](../../src/skin/transition_tests.rs) uçuşun 0,60 saniyesi dolunca süzülmeyi başlattık. 0,15 saniye sonra geri döndük. Aynı andaki eklem matrisleri değişmedi. En dış kanat köşesinde konum sıçraması 0 m ölçüldü. Aynı ara pozdan doğrudan Flight başlangıcına atlasaydık fark 0,923 m olacaktı. Bu, model uzayındaki tek bir dönüşün ölçümü.
- **Hız.** Kesintiden hemen önce kanat ucunun ileri farkla tahmini hızı 0,678 m/s. Yeni geçişe girerken hız vektörleri arasındaki fark 0,095 m/s. Hız devamlılığı yaklaşık. 30, 60 ve 120 Hz’de örtüşen zamanlarda matris farkı sekiz ondalıkta sıfır. Ayrıca 240 ardışık yön değişiminde poz korundu.
- **Çizim.** [Metal testi](../../src/renderer/shadow_test/animation.rs) 23.912 köşenin konumunu ve önceki poz geçmişini CPU hesabıyla denetler. Aynı anda yeniden hedeflenince güneş derinlik haritası değişmedi. Zaman ilerleyince değişti. 100 km’de 48 m referans değişimi, GPU pozu yeniden kurulması, yanlış klip adı ve sıcak yenileme [kontrolleri](checks.txt) geçti.
- **Girdi.** [Komut günlüğünde](commands.tsv) 36, 45, 78 ve 115. karelerde birer ek komut var. Üç kare basılı tutulan tuş aynı hedefi tekrarlamadı. Glide 84, Flight 88 bayt ekledi. Her iki koşuda diğer turnanın dönüşümü ve kamera paketleri aynı. Canlı Chrome denemesinde E, sol, sağ, M, sol, M, X, E tuşları ile kamera takibi, fener ve otomatik uçuşa sıfırlama ayrıca sınandı.

[Yan yana videoda](compare.mp4) aynı 140 oyun karesini 60 Hz’de hesaplayıp 30 kare/s hızla gösterdik. Solda `fade: 0`, sağda `fade: 0.35`. Tam çözünürlüklü Metal kaydından iki eş 960 × 940 alan alındı. Yeniden çizilen kareler ile ölçümdeki 27 ortak karenin [sol](replay-cut.tsv) ve [sağ](replay-smooth.tsv) karşılaştırmaları saklandı. [Tam kadraj video](flight.mp4) ise otomatik uçuşun 360 ayrı karesini 60 kare/s ile oynatır. İki video da çevrimdışı üretildi.

## İki platform ve uzak dünya

[Deney](../../scripts/check-transitions.mjs) iki platform × iki uzaklık × iki geçiş yöntemi × 27 seçilmiş kare ile **216 görüntü** karşılaştırdı. 0 ve 100 km’de tüm sahneyle kamera birlikte taşındı. Aşağıdaki en yüksek değerler 0–255 ölçeğindeki RGB ortalama mutlak farklarıdır. Zamansal sütun seçilen ardışık karelerin değişimini karşılaştırır. N01 sınırları sırasıyla 0,05 ve 0,10. [Özet](summary.tsv) · [Tüm kareler](comparisons.tsv) · [Derleme](build.txt)

| Yumuşak geçiş | Görüntü | Zamansal |
|---|---:|---:|
| Metal, merkez ve 100 km | 0,000259 | 0,000495 |
| WebGPU, merkez ve 100 km | 0,000574 | 0,001090 |
| Metal ve WebGPU, merkez | 0,031614 | 0,060026 |
| Metal ve WebGPU, 100 km | 0,031643 | 0,060051 |

Ortalama eşikler her iki geçişte de geçti. Tekil kanal farkları 144’e ulaşabiliyor. [Dört komut karesinin](jumps.tsv) bir önceki kareye göre toplam değişimi anlık kesmeye kıyasla üstte %13,4, su tarafında %3,6 azaldı. Üst alan 0–582, alt alan 647–1079 satırlarını içeriyor. Bu alanlarda kamera, rüzgâr ve su da hareket eder. Yalnızca kanat ucunun ölçümü yukarıdaki poz testidir. [Bölgesel farklar](motion.tsv)

### Göl düzeltmesi

[İlk denemede](initial.tsv) 139. karede iki platform arasındaki ortalama fark 0,05464’e yükseldi. 100 km’de en büyük 19 sapma iki yöntemde de aynı su piksellerinde görüldü. `aea1cef` sürümünün Metal ve WASM derlemeleriyle geçiş komutlarını kaldırıp aynı yolu oynattık. [Önce](before.tsv) 0,05463 ölçüldü. [Göl yüzeyindeki](../../src/shaders/lake.wgsl) dalga konumunu piksel ışınıyla düzlemi kesiştirerek hesapladık. [Sonra](after.tsv) aynı karede 0,02956 ölçüldü. Örnekler, eşikler ve çözünürlük korunuyor.

Sürümler arasında su pikselleri değişti. [Metal](change-metal.tsv) ve [WebGPU](change-web.tsv) için 27 karede eski ve yeni görüntünün en yüksek ortalama farkları sırasıyla 0,05334 ve 0,06023. [Orman Gölü](lake-change.tsv) başlangıcında 0,01483, küp ve kürede sıfır. [37 Orman Gölü çifti](lake.tsv), [N01’in 80 görüntüsü](n01.tsv) ve [700 ms gecikmeli yükleme](loading.tsv) yeni sürümle yeniden sınandı.

## Süre ve bellek

[İlk tur](flight1.txt) ve [ikinci tur](flight2.txt) takip kamerasıyla 180’er kare. Panel ve profil kapalı. Metal ortalaması 30,00 ve 29,98 ms, **33,3 ve 33,4 FPS**. Donanım Apple M3 Pro, güç adaptöre bağlı, pil şarjda. Arka plan yükü ve ısıl durum denetlenmedi. 60 FPS hedefi açık. M1 ve UE5 ölçümleri ertelendi.

[Seri kare ölçümü](timings.tsv) ilk 32 kareyi dışarıda bıraktı. 100 km’de Metal’de yumuşak geçiş 29,95 ms, anlık geçiş 29,71 ms. WebGPU’da 30,23 ve 30,49 ms. [Aynı kameralı geçişsiz karşılaştırmada](baseline.tsv) önceki Metal 29,00 ve 29,74 ms, yeni Metal 29,80 ve 29,91 ms. WebGPU’da tek koşuda 29,07’den 30,02 ms’ye çıktı. Bu farklara göl değişikliği de dahil. Hız kazancı gözlenmedi. [İskelet sayaçları](memory.tsv) iki modelde 28 eklem matrisi, 765.184 bayt ağırlık, 1.792 bayt palet ve 2.486.848 bayt poz verisi gösteriyor. Kesintide CPU’da tutulan yerel poz ve hız bu GPU sayılarına dahil değil.

## Yeniden çalıştırma

macOS, Metal, Chrome WebGPU, FFmpeg ve projenin WASM araçları gerekir. Her koşuda yeni bir kayıt dizini kullanın. Video betiği macOS sistem yazı tiplerini ve FFmpeg drawtext filtresini kullanır.

```sh
npm test
cargo build --locked --release --example distance_check --example timelapse --bin luma-engine
cargo build --locked --release --lib --target wasm32-unknown-unknown
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
cargo test --release --locked --lib
cargo test --release --locked --lib -- --ignored --test-threads=1
node scripts/check-transitions.mjs .tools/n02/yeni
node scripts/transition-video.mjs .tools/n02/yeni
node scripts/check-flight.mjs .tools/n02/tek-klip
node scripts/check-flight-loading.mjs
npm run test:platform -- --scene lake
target/release/luma-engine --scene flight --bench-frames
```

[Animasyon kararı](../../roadmap/ANIMATION.md) · [N03 için saklanan durum makinesi hedefi](../../roadmap/ANIMATION.md#n03--animasyon-durum-makinesi)
