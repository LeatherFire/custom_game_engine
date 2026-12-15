# U04 · Çam Geçidi

15 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · [Yürüyüş videosu](walk.mp4) · [Sütun çevresinde kamera](orbit.mp4) · [Editör](editor.png)

**Boşluk** ile aç. **W** ile dört basamak çıkıp kaideye kadar ilerle. W basılıyken karakterin durduğunu kontrol et. **D** ekleyince yanından yürüyerek geç. Bakış için sürükle veya okları kullan. Tekerlek takip mesafesini değiştirir. Editörde **K** kamerayı bulunduğun konumda sıfırlar.

![Çam Geçidi, Metal](metal.png)

[Aynı anın WebGPU karesi](web.png) · [Sahne](../../game/walk.ts) · [Özgün model ve klipler](../../assets/animation/walker.md) · [A1 kararı](../../roadmap/PARITY.md)

## Tek çağrıyla dene

```ts
scene.character({ position: [0, 0, 0] })
```

[Boş sahnede](empty.png) aynı çağrı için konum da atlanabilir. Başka geometri eklenmemişse başlangıç noktasında sabit bir zemin oluşur. Kendi sahneni kurarken `scene.ground({ body: 'fixed' })` kullan. Çağrı kurulum sırasında bir kez yapılır. Kamera oyuncuya aittir. Aynı sahnede ayrıca kamera tanımlamak, ikinci karakter eklemek veya geçersiz konum kullanmak açıklayıcı hata üretir.

[Üç ek kare çifti](empty.tsv) yalnız `scene.character()` kullanan oyundan. Başlangıç, yürüyüş ve duruştaki en büyük ortalama kanal farkı 0,0265’in altında. Çam Geçidi’nde A1 çağrısına geçtikten sonra yürüyüşte 547 ve kamera dönüşünde 265 karenin komut paketleri kayıtlarla bayt bayt karşılaştırıldı. [Paketler eşleşti](checks.txt).

## Hareket nasıl çalışıyor?

Yerleşik karakter, 100 km ötede başlar. Kinematik kapsül önce teması çözer. Karakter ve kamera sonuca göre hareket eder. Adımlar gerçek yatay mesafeye bağlıdır. Duruşta nefes animasyonu sürer. Gövde ile kamera basamakları ayrı hızlarda izler. Her ayağın topuk, burun ve destek noktası yakındaki zeminle sınanır. Dizler ayak bileklerinin düzeltilmiş konumuna göre bükülür.

- [Fizik deneyi](../../src/physics/character.rs) merkez ve 100 km’de, 30/60/120 Hz ile beş saniye ileri ve beş saniye geri yürüttü. Dört 14 cm basamak çıkıldı. Altı koşuda kaidede ayak noktası başlangıçtan 6,698 m ileride ve 0,56 m yüksekte durdu. Kapsül merkez ekseninden duvara 32,2 cm kaldı. Bunun 32 cm’si yarıçap ve 2 mm’si temas payı. 300 ortak örnekte konum farkı 0,001 mm’den küçüktü. Bu karşılaştırma yerel fizik testiyle yapıldı.
- İlk denemede aşağı doğru sürekli kuvvet uygulamak düz zeminde duraksamaya yol açtı. Şimdi destek varken Rapier zemine oturtuyor. 39 metreden uzun yürüyüşte yerel çizim merkezi 48 m kaydı. [Sahne testi](../../src/scene.rs) aynı rotada kamera ve karakteri başlangıç noktasından bağımsız doğrular.
- [Kamera testi](../../src/follow.rs) sabit açısal hızla sütunun yanından geçti. Yalnız o anki boş mesafenin ilk değişimi 1,202 m idi. Dönüş yönünde 240 ms öngörüyle 60 Hz’de bir karedeki en büyük takip mesafesi değişimi 0,210 m oldu. Yaklaşma 20 kareye yayıldı. Kamera yaklaşık 2,43 m’ye kadar yaklaşıp 4,2 m’ye döndü. Video ayrı, yumuşak başlayan bir sürükleme kaydıdır.
- [Tarayıcıda gerçek giriş](input.json) ve [JavaScriptCore deneyi](../../src/script.rs) ilk paket, basılı tutma ve bırakmayı sınar. Yön değişince tek 16 sayılık komut gider. İskeleti ve kamerayı Rust günceller. Sıcak yenileme oyuncuyu başlangıç yerine taşır.

## İki hedefte görüntü ve süre

| Rota | Kare çifti | Ortalama RGB farkı / 255 | Metal ortalama · p95 | Chrome WebGPU ortalama · p95 |
|---|---:|---:|---:|---:|
| [Yürüyüş](motion.tsv) | 15 | 0,0308 | 25,37 · 27,54 ms | 26,34 · 28,80 ms |
| [Sütun](orbit.tsv) | 13 | 0,0263 | 25,99 · 27,74 ms | 26,61 · 28,60 ms |

[Özet](timings.tsv) · [Yürüyüş süreleri](walk-frames.tsv) · [Kamera süreleri](orbit-frames.tsv) · [Test ve yapı kaydı](checks.txt)

İlk 32 kare dışarıda. Panel kapalı, her karede GPU’nun bitmesi bekleniyor. Yürüyüşte 515 kare Metal’de 39,4 FPS, Chrome’da 38,0 FPS eşdeğeri verdi. Kamera için 233 karede sırasıyla 38,5 ve 37,6 FPS. Dosya yazımı ölçüm dışında. Oyun paketi önceden üretildiği için bu karşılaştırma canlı klavye gecikmesini, TypeScript süresini ve ekran sunumunu kapsamaz. Videolar sabit 1/60 saniye adımla kare kare kaydedildi. Cihazda 60 FPS ölçülmedi.

28 çiftte en büyük tek kanal farkı 78. Toplam sekiz pikselde bir kanalın farkı 32’yi aştı. Bu seçili kareler, tüm ara karelerin eşit olduğunu veya her dönüşte ayak kaymasının sıfırlandığını kanıtlamaz.

Önceki sürüm `d399f3b` ile aynı kamerada, 180 karelik ayrı Metal deneyinde Fizik Atölyesi 17,68 → 13,89 ms, Turna Göleti 33,26 → 29,42 ms ölçüldü. Aynı sahnelerin karşılaştırma karelerinde en büyük kanal farkı sırasıyla 1 ve 3. Tek tur, adaptör bağlıyken şarj durumu ve arka plan yükü değişebildi. Bu süre farkını karakter sistemine bağlı bir hız kazanımı saymıyoruz. M1 ve UE5 değerlendirmesi ertelendi.

## Sınırlar

- [Kinematik A](../../roadmap/PHYSICS.md) tek yerel karakter içindir. Fizik gövdesi verilmiş engelleri kullanır. Dekoratif glTF yüzeyleri kendiliğinden engel olmaz. Kapsül kutuları itmez. Darbe, koşma, zıplama ve adım sesleri bu çalışmaya dahil değil.
- Kamera normalde arkasından başlar. Dönüşte kullanıcının seçtiği bakış açısı korunur. Karakter duvarla çok alçak bir tavan arasına sıkışırsa kamera önce yükselmeyi dener, yer kalmazsa model yalnız ana görüntüden geçici olarak çıkar.
- Ayak uyarlaması bu iskelete özeldir. Büyük kot farkları ve ani dönüşlerde her taban bütün yüzeye oturmayabilir. [Örnek](../../game/walk.ts) doğrudan A1 çağrısını kullanır. Dinamik seçenek U08, genel animasyon durum makinesi N03.

## Tekrarlama

```sh
npm test
node scripts/walker.mjs --check
cargo test --locked --release --lib --bin luma-engine
cargo test --locked --release --lib script:: -- --ignored
cargo test --locked --release --lib -- orbit_anticipates pine_pass_treads --nocapture --test-threads 1
cargo test --locked --release --bin luma-engine --features editor
cargo build --release --locked --example distance_check
cargo build --release --locked --target wasm32-unknown-unknown --lib
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
work=$(mktemp -d)
node scripts/check-input.mjs "$work/input.json"
node scripts/walk-motion.mjs "$work/walk"
node scripts/walk-motion.mjs "$work/orbit" --orbit
```

[Kaydedici](../../scripts/walk-motion.mjs) her çalıştırmada yeni klasör ister. Tam kayıt için Chrome ve ffmpeg gerekir. Yalnız seçili Metal kareleri için `--preview` ekle. [Metal okuyucu](../../examples/distance_check.rs) ve [WebGPU okuyucu](../../scripts/distance-web.mjs) aynı paketleri ve varsa `view.bin` içindeki kare başına dört kamera girdisini okur.
