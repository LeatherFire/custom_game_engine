# U02 · Ortak fare ve klavye girişi

15 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · Metal ve Chrome WebGPU

[3 saniyelik hareket kaydı](controls.mp4) · [Mac oyuncusu](metal.png) · [Tarayıcı](web.png) · [Aynı TypeScript sahnesi](../../game/input.ts)

![Giriş Deneyi ve native sahne paneli](editor.png)

**Q** ile Giriş Deneyi’ni aç. **WASD** küreyi zeminde hareket ettirir. Sol tık zıplatır, sürükleme kamerayı döndürür, tekerlek yakınlaştırır. W ve D birlikte basılıyken hız tek tuşla aynıdır. Dönüşten sonra da yönler zeminin X ve Z eksenlerine bağlı kalır. Küre havadayken yeniden zıplamaz. Bu örnek TypeScript ile yükseklik hesaplar. Parça isabeti U03, çarpışmalı karakter U04 kapsamında.

## Giriş ve eski sahneler

- [Mac](../../src/input.rs) ve [web](../../web/app.js) aynı karedeki basışları biriktirir. İki kare arasında basılıp bırakılan tuş bir güncellemede görünür. Odak kaybolunca giriş temizlenir. Yönler birbirini götürür. [TypeScript testleri](../../ts/engine.test.mjs) 16 tuş birleşimini dener.
- Birincil düğmeyi basış noktasından en fazla 4 mantıksal piksel uzakta bırakmak tıklamadır. Eşik bir kez aşılırsa geri dönmek tıklama üretmez. Editör paneli oyun alanının dışındadır. [Mac testleri](../../src/input.rs) Retina ölçeğini ve oyun alanı sınırını kapsar. Panel görüntüsü çevrimdışı üretilmiştir. Üzerindeki FPS değeri performans ölçümü olarak kullanılmadı.
- İlk güncellemeden itibaren `input.move` okuyan sahne WASD’yi devralır. **Shift+W** rüzgârı, **Shift+A** okyanusu, **Shift+D** koyu kontrol eder. Diğer sahneler W, A ve D kısayollarını korur. [Chrome deneyi](browser.json) 16/16 geçti. Playwright klavye ve fareyi sürer. Kare arasında A, odak kaybı ve iptal olayları ayrıca betikle gönderilir. Boyut değişirken sürükleme iptal edilir.
- [JavaScriptCore deneyi](../../src/script.rs) Q sahnesini gerçek oyun paketinden açar, küreyi hareket ettirir, sıcak yenilemede konumu ve tuşların oyuna bağlı kalmasını denetler. X ve Z kaydedilir. Zıplamanın ortasında yeniden yükleme küreyi zemine indirir. Fiziksel Mac klavyesi ve trackpad ile elle bir tur ayrıca yapılabilir.

## Görüntülerin karşılaştırılması

[Hareket deneyi](../../scripts/input-motion.mjs) aynı oyun paketinden 32 hazırlık karesi ve 180 hareket karesi üretir. WASD yönleri ve iki tıklama sırayla uygulanır. Metal ve WebGPU aynı komutları sabit 1/60 saniye adımla oynatır. [14 eşlenmiş karede](motion.tsv) ortalama mutlak RGB farkı **0,0267–0,0278 / 255**, en yüksek kanal farkı **12 / 255**. Tüm çiftlerde toplam iki pikselde fark 10’u aştı. Zamansal fark ardışık örnekler arasındaki değişimi karşılaştırır. Bu deney işletim sistemi olaylarının gecikmesini ölçmez. MP4 dosyası Metal karelerinden oluşturuldu. Oynatma hızı gerçek zamanlı FPS ölçümü değildir.

[Sabit kareler](parity.tsv) her sahnenin sıfırdan sayılan 31. karesidir. Mac oyuncusu ve komut satırı Q karesinde en büyük kanal farkı 1. Mac oyuncusu ile Chrome arasında ortalama 0,0271 / 255, en büyük fark 5. U02 öncesi ve sonrası Metal’de temel sahne birebir eşleşti, Turna Göleti’nde en büyük fark 1 oldu. Göletin Metal ve WebGPU görüntüleri arasında 4 pikselde 32 üzeri fark var, en yüksek fark 83. Bu durum [önceki turda](../capabilities/frames.tsv) da vardı.

## Hız kontrolü

[Ham süreler](timings.tsv) nanosaniye cinsindendir. Her sürümde aynı kamera rotasında 180 karelik tek koşu alındı. Önceki sürüm `70c6a8c`. Release, Quality, panel ve GPU süre paneli kapalı, CPU ve GPU seri ölçüm. Testler sırayla çalıştı. Cihaz adaptöre bağlıydı. Sıcaklık ve arka plan yükü sabitlenmedi.

| Sahne | Ortalama önce → sonra | p95 önce → sonra | Ortalama FPS önce → sonra |
|---|---:|---:|---:|
| Küp ve küre | 10,20 → 10,02 ms | 12,02 → 12,13 ms | 98,1 → 99,8 |
| Turna Göleti | 30,32 → 30,10 ms | 32,28 → 32,68 ms | 33,0 → 33,2 |

Ortalama süre biraz düştü, yavaş kareleri gösteren p95 biraz yükseldi. Tek koşudan hız kazancı veya gerileme sonucu çıkaramayız. M1 ve UE5 karşılaştırması açık kalıyor.

## Tekrarlama

[Derleme ve araçlar](../../GUIDE.tr.md#doğrulama) hazır olmalı. Video betiği yerel FFmpeg kullanır. Son iki komutta yeni çıktı yolları seç.

```sh
npm test
cargo test --release --locked --lib --bin luma-engine
cargo test --release --locked --lib script:: -- --ignored
cargo test --release --locked --bin luma-engine --features editor
cargo build --release --locked --bin luma-engine --example distance_check
cargo build --release --locked --target wasm32-unknown-unknown --lib
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
target/release/luma-engine --scene main --bench-frames
target/release/luma-engine --scene flight --bench-frames
node scripts/check-input.mjs .tools/input-browser.json
node scripts/input-motion.mjs .tools/input-replay
```
