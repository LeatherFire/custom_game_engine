# R02 · Fizik Atölyesi

**15 Aralık 2026** · [Metal videosu · 1080p60](physics.mp4) · [Editör](editor.png) · [Metal karesi](metal.png) · [WebGPU karesi](web.png) · [Oyun kodu](../../../game/physics.ts) · [Motor seçimi](../../../roadmap/PHYSICS.md)

![100 km ötede pirinç küre domino sırasını devirirken](metal.png)

Mac oyuncusunda, editörde ve web oyununda **X** tuşuyla açılır ve tekrarlanır. Varsayılan kamera dünya merkezinden yaklaşık 100 km uzakta. X ekseninde +60 km ve Z ekseninde −80 km öteleme kullanılır. Başlangıç paketi kurulduktan sonra TS hiçbir gövdeye hareket komutu göndermez. Küreler, kemer, kutular ve on domino taşı toplam 19 hareketli gövdedir. Zemin, kaide ve basamak sabit. Dekor yalnız çizilir.

## Ölçülen sonuçlar

- [24 koşu](steps.tsv) iki hedefi (native ve Node üzerinde WASM), iki konumu, 30/60/120 Hz kare döngülerini ve hareketli veya sabit çizim referansını kapsar. Her koşuda 30 saniye boyunca 900 ortak zaman örneğinde 19 gövde incelendi. Fizik sabit 120 Hz. Bunlar sentetik kare süreleridir. Ölçülen çizim hızları aşağıda.
- Her hareketli koşuda çizim referansı dört kez 48 m değişti. Geçiş olan ve olmayan koşulda fizik konumu, dönüşü, doğrusal hızı ve uyku durumu birebir eşleşti. Aynı sahne ve mesafede üç kare hızında ve iki platformda fizik konumları eşleşti. Merkez ve 100 km'deki konumlar ortak koordinatlara getirildiğinde en büyük fizik farkı 0,000001 mm altında, çizim matrisinden geri alınan konum farkı en fazla 0,00191 mm.
- On taş da devrildi. 4,53 saniyeden itibaren 19 gövde de uyudu. Son bir saniyede yatay kayma sıfırdı. Her tekrar sonunda sıfırlama paketi uygulandı. Oyun dünyası boşaldı ve Rapier dünyası bırakıldı. Bu test işletim sisteminin işlem belleğini ne zaman geri alacağını ölçmüyor.
- Tarayıcı görüntü deneyi ayrıca gerçek Chrome WebGPU ve Metal üzerinde, ikişer 180 karelik rotayla çalıştı. 12, 24, 31, 42, 54, 84, 120 ve 179 numaralı kareler kaydedildi. Aynı platformun iki mesafesi arasında en büyük tek kanal farkı 255 üzerinden 3. En kötü karede ortalama mutlak fark Metal’de 0,000135, WebGPU’da 0,000033. Aynı konumdaki Metal ile WebGPU arasında en büyük tek kanal farkı 16. [Özet](summary.tsv) · [Kare karşılaştırması](comparisons.tsv) · [Ardışık çekimler](motion.tsv)
- [Testler](checks.txt) sahne değişimi, JavaScriptCore sıcak yenileme, hatalı güncellemeden geri dönüş, destek kaldırıldığında uyuyan gövdenin uyanması, geçersiz şekiller ve yeniden yerleşimi de kapsar. [Uygulama ayrıntıları](../../../ARCHITECTURE.md#r02--katı-cisimler)

## İki sorun nasıl ortaya çıktı?

1. [İlk denemede](first-attempt.tsv) kamera uzağa taşınmış kopyada domino hareketi değişti. Metal'de en kötü kare ortalama farkı 0,504 ile 0,05 sınırını aştı. Yakındaki gövdelerde de gerektiğinde konum artığını TS paketine ekledik. İlk fizik gövdesine yakın bir referans seçtik. Gövde yerleştirmede 10 nanometrelik aralık kullanıyoruz. Tekrarlanan fizik adımlarında yuvarlama uygulanmıyor. Eski test sınırları korundu.
2. [İlk kemerin uzun deneyinde](initial-arch.tsv) üst küre platformdan yuvarlandı ve 24 m genişliğindeki zeminden dışarı çıktı. İki mesafede de oldu. Kemer ayakları 43 × 76 cm’den 65 × 85 cm’ye genişletildi. Küre hâlâ serbest bir gövde. Bu çözüm örnek sahnenin geometrisiyle ilgili. Sınırlı bir zeminin dışındaki nesneler düşmeye devam eder.

## Performans ve boyut

Apple M3 Pro, Metal, Quality, 1920 × 1080, ölçüm paneli kapalı, aynı standart kamera turu. Her tur 180 kare. Oyuncu her kareden sonra GPU’nun tamamlamasını bekledi. Önceki ve yeni oyuncuda aynı güncel oyun paketiyle aynı başlangıç sahnesini çizdik. Eski oyuncuda Fizik Atölyesi yok. Atölye satırı ışık, geometri ve kamera içeriğiyle birlikte ayrı bir sahnenin toplam maliyetini gösterir. Harici güç bağlıydı, adaptör gücü ve arka plan yükü sabitlenmedi.

| Sahne | Ortalama ms | p95 ms | FPS |
|---|---:|---:|---:|
| Başlangıç · [önce 1](old1.txt) ve [2](old2.txt) | 9,96 / 9,74 | 11,92 / 11,81 | 100,4 / 102,7 |
| Başlangıç · [sonra 1](new1.txt) ve [2](new2.txt) | 10,03 / 9,96 | 11,92 / 11,90 | 99,8 / 100,4 |
| Atölye · [tur 1](physics1.txt) ve [2](physics2.txt) | 14,02 / 14,13 | 16,46 / 16,47 | 71,3 / 70,8 |

İki turdan kalıcı hız farkı çıkarmıyoruz. [M1 ve UE5](../../../ROADMAP.md) doğrulamaları bekliyor. Metal videosu kaydedilirken pozlama için 32 kare boyunca fizik saati durdu. Ardından 300 kare gerçek 1/60 saniye adımla kaydedildi. Video bir FPS ölçümü değildir.

[Derleme kimlikleri](build.txt) · [Boyutlar](sizes.tsv). WebAssembly 8.741.713 bayttan 11.095.297 bayta çıktı. gzip -9 ile 6.137.633 → 6.995.533 bayt. Sıkıştırılmış fark 857.900 bayt. Bu, sunucunun sıkıştırma yapılandırmasından bağımsız dosya karşılaştırmasıdır. Lisans dosyası ayrıca dağıtılır.

## Tekrarlama

Apple Silicon Mac, Rust, Node 25, wasm32-unknown-unknown hedefi, wasm-bindgen CLI 0.2.114 ve WebGPU açık Chrome ile depo kökünde çalıştırın. Tanılama özelliği üretim paketlerine girmez. Web oynatıcısı dosyalarını üretim derlemesinden oluşturduktan sonra Node tanılamasını ayrı dizine yazın.

```sh
npm test
npm run check
cargo test --release --locked --lib
cargo test --release --locked --lib -- --ignored --test-threads=1
cargo test --release --locked --features editor
cargo build --release --locked --example distance_check --example timelapse --bin luma-engine
cargo build --release --locked --target wasm32-unknown-unknown --lib
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
node scripts/physics-licenses.mjs --check
dir=".tools/r02/run-$(date +%s)"
node scripts/check-physics-render.mjs "$dir"
cargo build --release --locked --features physics-check --example physics_steps
cargo build --release --locked --features physics-check --target wasm32-unknown-unknown --lib
.tools/wasm-bindgen --target nodejs --out-dir "$dir/probe" --out-name physics target/wasm32-unknown-unknown/release/luma_engine.wasm
printf '{"type":"commonjs"}\n' > "$dir/probe/package.json"
node scripts/check-physics-steps.mjs "$dir" "$dir/probe/physics.js" "$dir/steps.tsv"
target/release/luma-engine --scene physics --bench-frames
target/release/examples/timelapse --physics | ffmpeg -f rawvideo -pixel_format rgba -video_size 1920x1080 -framerate 60 -i pipe:0 -an -c:v libx264 -threads 4 -crf 16 -preset veryfast -pix_fmt yuv420p -movflags +faststart "$dir/physics.mp4"
```
