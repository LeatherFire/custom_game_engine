# H14 · MetalFX ile ara kare

27 Aralık 2026 · M3 Pro · macOS 26.6 · [Kullanım](../../GUIDE.tr.md#metalfx-ara-kareleri) · [Çizim yolu](../../ARCHITECTURE.md#h14--metalfx-kare-üretimi) · [Kaynaklar ve lisanslar](../../roadmap/TECH-WATCH.md#h14--metalfx-ara-kareleri)

Uyumlu Mac’lerde `node luma.mjs run --frame-gen` ile deneyin. [Proje merkezinde](../project-center/README.md) Mac hedefini açıp **MetalFX ara kareleri** seçeneğini işaretleyebilirsiniz. Oyun her normal açılışta kendi gerçek karelerini çizer. WebGPU aynı oyun içeriğini çalıştırır. Ara kare yalnız macOS’ta, aygıt ve sistem desteklediğinde eklenir.

Luma sistemdeki [Apple MetalFX](https://developer.apple.com/documentation/metalfx/interpolating-frames-with-metalfx) ile iki tam çözünürlüklü 3B kare arasına bir görüntü hesaplar. AMD FSR veya çözünürlük yükseltme kullanılmıyor. Hareket vektörleri, ters Z derinliği ve önceki renk Luma’dan gelir. Arayüzü en son çizeriz.

[Daha düşük yükte ikinci ölçüm](repeat/README.md) · Koru’da ekrana ulaşan görüntü sayısı yaklaşık 60’tan 80’e çıkarken oyun adımları saniyede yaklaşık 60’tan 40’a indi. Küre’de iki modda da saniyede 120 görüntü gördük. Bu sayfa ilk, değişken yükteki ölçümü de saklıyor.

## Oyun ve ekran ayrı sayılır

| İşlem | Yeni oyun adımı | Yeni 3B çizim | Pencereye gönderilen |
| --- | --- | --- | --- |
| D | 1 | 1 | Doğrudan gerçek kare |
| I | 1 | 1 | Önceki ve güncel kare arasındaki görüntü |
| R | 0 | 0 | I aşamasında çizilen gerçek kare |

İlk iki adımda ve geçmişi geçersiz kılan kamera kesmesinden sonra D kullanılır. Isınma sırasında ilk hesaplanan ara görüntünün güncel kareyi tekrarlayabildiğini gördük. Bu görüntüyü ayrı bir sunum olarak göndermiyoruz. I ve R boyunca oyun adımı bir kez çalışır. Düzenli dizide **D + I** gerçek çizim, **I** üretim ve **D + I + R** sunum isteği sayısıdır. Bu yüzden editörün yeşil noktaları I üzerindedir. Bir pencere boyutu değiştiğinde bekleyen görüntü düşebilir. Sınırlı deneme fazladan oyun adımı çalıştırmaz.

[İki bağımsız oyunun](../project-center/review.json) paketlerinde ve geliştirme komutunda bu sayaçları sınadık. Mac oyunlarını kapalı ve açık çalıştırdık. WebGPU paketlerinin dışa açılan işlevlerine MetalFX eklenmedi.

## Doğrudan ekrana gönderilen karelerin zamanları

[Oyuncu deneyi](../../src/frame_pairs.rs) 1440 × 900 pencere kullanır. [Ölçüm derlemesi](../../scripts/live/build-metal.mjs) yalnız geçici wgpu-hal kopyasında Metal’in [presentedTime](https://developer.apple.com/documentation/metal/mtldrawable/presentedtime) değerini sunum sırasıyla eşleştirir. Sıfır zaman veya eksik geri çağrı görüntülenmiş kare sayılmaz. Ölçüm derlemesi dağıtılmaz.

Her turda 150 oyun adımı var. Kapalı, açık, açık, kapalı sırasıyla denendi. Küre deneyinde sabit kamerada hareket eden bir küre var. Koru deneyinde kamera ve küre her turda aynı adım dizisini izliyor. Koru 96 çam, 96 eğrelti otu, bir nokta ışığı ve bir spot içeriyor.

| Deney | Mod | Gerçek görülen | Ara görülen | Zamanı 0 / eksik | Gösterim/sn | 3B adım/sn¹ | Oyun süresi / geçen süre | P95 ms² | Gizlenme adımı |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [Küre](present.json) 1 | Kapalı | 148 | 0 | 2 / 0 | 30,83 | 30,84 | 1,000 | 58,33 | — |
| Küre 2 | Açık | 142 | 140 | 13 / 0 | 70,62 | 38,42 | 0,934 | 58,33 | 27 |
| Küre 3 | Açık | 148 | 144 | 4 / 0 | 117,65 | 58,82 | 1,000 | 8,33 | 4 |
| Küre 4 | Kapalı | 149 | 0 | 1 / 0 | 95,85 | 96,26 | 0,996 | 16,67 | 110 |
| [Koru](grove.json) 1 | Kapalı | 148 | 0 | 2 / 0 | 19,65 | 19,73 | 0,996 | 87,50 | 34 |
| Koru 2 | Açık | 147 | 146 | 3 / 0 | 50,85 | 25,23 | 1,008 | 75,00 | 18 |
| Koru 3 | Açık | 149 | 145 | 1 / 0 | 30,12 | 15,39 | 0,986 | 83,33 | 67 |
| Koru 4 | Kapalı | 148 | 0 | 2 / 0 | 34,64 | 33,65 | 1,029 | 83,33 | 38 |

¹ Gösterim ve adım hızlarında ilk 24 güncellemeyi ısınma için ayırdık. Adım hızı oyunun kendi zamanındadır. Oran 1’e yakınsa oyun saati ölçülen ekran süresine yakın ilerlemiştir.

² Kare sayıları ve gösterimler arası 95. yüzdelik tüm turu içerir. Ekran zamanları sıfırdan büyük ve artan olmalıdır. Görünürlük değişimini ve eksik zamanları kayıtta tuttuk. İki zamanın sırası bozulan bir deneme bu denetimden geçmedi.

Bu tur sırasında başka uygulamalar işlemci ve GPU kullanıyordu. Bazı pencereler kısa süreliğine örtüldü. Aynı küre sahnesinin iki kapalı turu 30,83 ve 95,85 görüntü/sn verdi. Koru turunda ara kare sunulurken gerçek adım hızı da değişti. Bu kayıtların gösterdiği sonuç, ara karelerin gerçekten ekrana ulaştığıdır. Sabit bir hız çarpanı veya girdi gecikmesi sonucu çıkarılamaz. Adaptör bağlı, şarj %80. Güç tüketimi ölçülmedi.

## Görsel karşılaştırma

[15 görüntünün özetleri ve ölçülen farklar](motion.json) her satırda sırasıyla önceki ile ara, ara ile güncel, önceki ile güncel kareyi karşılaştırır. `hud` alanı yalnız panelin içini ölçer.

| İçerik | Önceki gerçek | MetalFX | Sonraki gerçek |
| --- | --- | --- | --- |
| Hazır orman | ![Önceki orman](forest-previous.png) | ![Ara orman](forest-between.png) | ![Güncel orman](forest-current.png) |
| Göl ve sis | ![Önceki göl](lake-previous.png) | ![Ara göl](lake-between.png) | ![Güncel göl](lake-current.png) |
| Yerel ışıklı koru | ![Önceki koru](grove-previous.png) | ![Ara koru](grove-between.png) | ![Güncel koru](grove-current.png) |
| Oyun içi arayüz | ![Sayaç 5](hud-previous.png) | ![Ara karede sayaç 6](hud-between.png) | ![Gerçek karede sayaç 6](hud-current.png) |
| Küp ve küre | ![Önceki şekiller](previous.png) | ![Ara şekiller](between.png) | ![Güncel şekiller](current.png) |

- [Hareket testi](../../tests/metalfx.rs) aynı hareketi 960 × 540’ta Metal API doğrulamasıyla iki kez çalıştırır. Her sahnede 9 gerçek kareyi doğrudan çizimle karşılaştırdık. Gerçek karelerde en büyük ortalama mutlak 8 bit RGBA farkı ormanda 0,009550, gölde 0,006210 ve koruda 0,012761 oldu. Her sahnedeki sekiz ara karenin iki komşusundan da farklı olduğunu kontrol ettik. Bu, ara karenin optik doğruluğuna ilişkin bir puan vermez.
- Ara görüntülerde ince yapraklar, ağaç kenarları ve küre üzerindeki yansıma yumuşayabiliyor. Kısa örnekler hızlı dönüş, parçacık, saydamlık ve her açığa çıkan yüzey için yeterli kanıt sağlamaz.
- Sayaç değişirken opak panelin 208 × 52 piksellik iç alanını karşılaştırdık. Altı çiftte de I ve R arasındaki fark sıfır çıktı. Önceki sayının pikselleri farklıydı. En alttaki 320 × 180 testinde [açma, kapatma, kesme ve editörün alt görünüm sınırları](../../src/metalfx.rs) ayrıca denendi.

## Varsayılan kaliteyi önceki sürümle karşılaştırma

A, [fb3f882](https://github.com/LeatherFire/custom_game_engine/commit/fb3f88212434e9bed2f9231a9c4901643ef7c61b) sürümü. B, proje merkeziyle gelen motor. Oyun içeriği, kamera, 1920 × 1080 çözünürlük, DDGI + SSGI ve yerel yansıma + SSR korundu. Panel, GPU profili ve kare üretimi kapalı. Her hedefte dört sahne, her sahnede ABBA veya BAAB sırasıyla dört tam tur var. Tablodaki süreler sürüm başına 2 × 180 örneğin ortalaması. Son iki sütun 32. sabit karedeki mutlak RGBA farkını 0–255 ölçeğinde gösteriyor.

| İçerik | Metal A → B (ms) | WebGPU A → B (ms) | Metal ort. / en çok | WebGPU ort. / en çok |
| --- | --- | --- | --- | --- |
| Şekiller | 21,36 → 17,72 | 24,07 → 24,16 | 0,000000 / 0 | 0,000000 / 0 |
| Orman | 34,46 → 35,21 | 36,52 → 41,82 | 0,001890 / 6 | 0,000264 / 2 |
| Göl | 42,37 → 42,55 | 39,09 → 45,49 | 0,001817 / 9 | 0,000009 / 1 |
| Çam Geçidi | 46,16 → 57,50 | 42,55 → 53,92 | 0,000073 / 1 | 0,000020 / 2 |

[Metal](quality.json) işlemci ve GPU’nun ardışık süresidir. [Chrome WebGPU](quality-web.json) bir animasyon çağrısı ve GPU kuyruğunun tamamlanması dahil adım süresidir. Bu iki zamanın ölçüm biçimi farklı. Sahneler arası veya platformlar arası hız sıralaması yapılmadı.

Her iki hedefte de ilk sahne birebir aynı çıktı. Orman, göl ve Çam Geçidi’nde bakılan eşlerde gözle seçilebilir içerik kaybı görülmedi. Çam Geçidi ölçümleri iki hedefte de daha uzun. Aynı sürüm aynı göl sahnesinde Chrome’da 24,75 ve 53,43 ms verdi. Başka uygulamaların değişken yükü nedeniyle süre farkının kaynağı bu deneyle ayrıştırılamıyor. M1 ve UE5 doğrulamaları açık.

## Tekrarlama

```sh
npm run build
mkdir -p .tools/h14
export LUMA_FG_CAPTURE="$PWD/.tools/h14"
MTL_DEBUG_LAYER=1 cargo test --locked --release --features editor --lib metalfx -- --nocapture --test-threads=1
MTL_DEBUG_LAYER=1 cargo test --locked --release --features editor --test metalfx -- --ignored --nocapture --test-threads=1
node scripts/live/motion.mjs --reviewed .tools/h14
node scripts/live/motion.mjs --check
npm run test:frame-gen -- .tools/h14
npm run test:frame-gen -- .tools/h14 --grove
node scripts/live/pairs.mjs --check
node scripts/live/pairs.mjs --check --grove
```

Önceki sürüm için `git worktree add --detach ../onceki fb3f882` ile ayrı bir dizin oluşturun. Web testi Chrome, Playwright CLI ve WebGPU ister. Karşılaştırmalar ffmpeg ile RGBA okur. İki dizinde de motorun işaret ettiği wasm-bindgen sürümünü kullanarak şu derlemeyi yapın.

```sh
npm ci
npm run build
cargo build --locked --release --bin luma-engine
cargo build --locked --release --target wasm32-unknown-unknown --lib
wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
```

Aşağıdaki denetimleri güncel motorun kökünden sırayla çalıştırın. İlk ikisi `.tools` içinde yeni birer sonuç dizini açar. `--check` arşivi denetler.

```sh
node scripts/live/quality.mjs ../onceki
node scripts/live/quality-web.mjs ../onceki
node scripts/live/quality.mjs --check
node scripts/live/quality-web.mjs --check
```

[Bitkiler ve ortam](../../assets/LICENSE.md) · [Sahne kaynakları](../../game) · [Luma MPL 2.0](../../LICENSE)
