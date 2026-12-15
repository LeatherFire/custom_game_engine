# S01 · Turna Göleti’nde konuma bağlı ses

15 Aralık 2026 · [Sesli uçuş · 6 sn](flight.mp4) · [Kıyıdan dinle · 20 sn stereo](shore.wav) · [Oyun kodu](../../game/flight.ts) · [Karar](../../roadmap/SOUND.md) · [Uygulama](../../ARCHITECTURE.md#s01--konuma-bağlı-ses)

**E** sahnesinde öndeki turnayı **←** ile süzdürün. Kanat sesi yumuşakça kaybolur. **→** ile kanat çırpmaya dönün. İkinci kuşun kendi hızı ve başlangıç zamanı vardır. İki ayrı ortam kaydı, kuşlar süzülürken de çalar. Web oyununda önce tıklayın veya bir tuşa basın.

[Üç sesi](../../assets/audio/README.md) bu sahne için sentezledik. En kuvvetli kanat vuruşu 0,656 sn’de, modelin dış kanat uçlarının en hızlı indiği 0,625–0,667 sn aralığında. İki saniyelik kayıt `Flight` klibiyle aynı uzunlukta. Su 9,75 sn, rüzgâr 10,25 sn döngü kullanıyor. Stereo yön ve uzaklık var. Kulak biçimi, duvarların etkisi ve yankı modellenmedi.

## Dinleme ve karşılaştırma

Takip kamerası kuşlarla birlikte döner. Yön ve mesafe değişimini daha rahat duymak için ikinci kayıtta kamera kıyıda sabit durur. Kulaklıkla sol ve sağ kanalı ayrı dinleyebilirsiniz.

| Rota | Süre | Ne sınandı? | En yüksek mutlak örnek |
|---|---:|---|---:|
| Takip | 3 sn | 36, 45, 78 ve 115. karelerde yön değişimi ve yarıda kesilen geçiş | 0,3924 |
| [Kıyı](shore.wav) | 20 sn | İki turna sürekli kanat çırpar. Dinleyici merkezden 25 m uzakta, yaklaşık bir tam tur izler. | 0,2947 |
| [Film](flight.mp4) | 6 sn | Oyunun kendi kamera zamanlaması ve iki bağımsız süzülme geçişi | 0,4061 |

[Çevrimdışı test](../../scripts/check-sound.mjs) her rotayı hem başlangıçta hem 100 km ötede, native Rust ve Chrome WASM üzerinde çalıştırır. Aynı TS komutları, glTF iskeleti ve Kira karıştırıcısı kullanılır. Tablolardaki `metal` native derlemeyi, `web` WASM’ı gösterir. Bu deneyde GPU ve hoparlör kullanılmaz. Kira’ya her 1/60 saniyede 800 stereo örnek ürettirilir.

- [12 kayıtta](levels.tsv) toplam 5.568.000 stereo örnek çifti üretildi. İki kanal da etkin. Hiçbir tepe 1’e ulaşmadı.
- [12 karşılaştırmada](summary.tsv) en yüksek ortalama mutlak örnek farkı 6,56 × 10⁻¹⁰ altında kaldı. Eşik 10⁻⁴. Aynı konumda Mac ve WASM farkı 3,06 × 10⁻¹⁰ altında.
- [Yalıtılmış testte](checks.txt) sağdaki kaynak 6 m’den 30 m’ye uzaklaşınca sağ kanal RMS’i 0,08839’dan 0,02451’e indi. Yaklaşık 11,1 dB azalma. Kamera ters yöne dönünce aynı seviye sol kanala geçti. Kaynak dinleyicinin üzerinde olduğunda iki kanal eşitlendi.
- [Film](streams.txt) 100 km’de Metal ile ayrı ayrı çizilen 360 kare ve aynı zaman damgalarıyla çevrimdışı üretilen 48 kHz stereo sesi birleştirir. Çözülen AAC ile kaynak PCM’in ilk 288.000 örnek çiftinde kaydırmasız korelasyon 0,999891. Videonun 60 kare/sn olması gerçek zamanlı çizim hızını göstermez.

## Canlı çıkış

| Deney | Bulgu |
|---|---|
| [Mac · CoreAudio](checks.txt) | İlk eşzamanlı denemede aygıt açılışı 1,73 sn sürdü. Açılışı arka plana aldık. Son koşuda ilk güncelleme 50 µs sürdü. WAV yükleme dahil dört sesin saati 140,4 ms içinde ilerledi. Soğuk başlangıç koşulları eşlenmedi. |
| [Chrome · WebGPU · 1920 × 1080](live.json) | İlk tıklamadan sonraki ilk sesli örnek yaklaşık 255 ms sonrasına zamanlandı. 48 kHz, 5 sn, 118 × 2048 stereo örnek. Geç, eksik veya tamamen sessiz tampon yoktu. En kısa zamanlama payı 35,1 ms. |
| [Sahne değişimi](../../scripts/check-sound-live.mjs) | Sol ve sağ okla iki klip değişimi görüldü. X ile açılan Fizik Atölyesi’nde geçişten sonra 12 tampon sessizdi. E ile dönüşte yeniden sinyal geldi. |
| [Yenileme testleri](../../src/audio/tests.rs) | Beş yeniden başlatmadan sonra tek döngü kaldı. Eski dosya yanıtı yeni isteği değiştiremedi. Çıkış kilitliyken 90 tek seferlik efekt birikmedi. Duraklatma ve devam sınandı. |

Mac testinde Kira’nın ana çıkışı, Chrome’da test sayfasının son kazancı sessize alındı. Sistem ses düzeyi değiştirilmedi. Testler fiziksel hoparlör veya Bluetooth gecikmesini ölçmez. Uzun bekleme, bağlantı kurtarma ve arka arkaya hatalı sıcak yenileme [S02’de ayrıca sınandı](lifecycle/README.md). Fiziksel kulaklık değişimi henüz doğrulanmadı. Aynı yolu kullanan hazır WAV önbellekte kalır. Dosyanın içeriğini yerinde değiştirmenin sesi yenileyeceği varsayılmamalı.

## Görüntü ve kare süresi

Apple M3 Pro, Metal, panel kapalı, 1920 × 1080, aynı takip kamerası, 180 kare, seri CPU + GPU ölçümü. Önceki oyuncu ve oyun paketi `801671b` sürümünden. Sesli ölçümde CoreAudio çalıştı, ana çıkış sessizdi. Ölçüm en az iki etkin ses denetler. Sıra önce 1, sesli 1, sesli 2, önce 2. Bilgisayar AC gücündeydi, pil %77 civarındaydı. Arka plan yükü sabitlenmedi.

| Sürüm | Ortalama | p95 | FPS |
|---|---:|---:|---:|
| [Önce 1](before1.txt) | 29,81 ms | 32,59 ms | 33,5 |
| [Sesli 1](after1.txt) | 30,25 ms | 33,43 ms | 33,1 |
| [Sesli 2](after2.txt) | 29,93 ms | 32,41 ms | 33,4 |
| [Önce 2](before2.txt) | 30,33 ms | 32,76 ms | 33,0 |

İki turun ortalaması 30,07 ms ve 30,09 ms. Fark turdan tura değişimden küçük. Sesin maliyetini bu örnekle ayırmak mümkün olmadı. 60 FPS hedefine ulaşılmadı. M1 ve UE5 doğrulamaları ertelendi.

[N02 tekrarında](transitions.tsv) Metal ve WebGPU’da iki uzaklık, iki geçiş ve 27 kare ile 216 görüntü karşılaştırıldı. Platformlar arası en yüksek kare MAE değeri 0,03231 altında. [Göl modelinin indirilmesi](loading.tsv) 700 ms geciktirildiğinde 31. karenin Metal referansından ortalama mutlak kanal farkı 0,02618 oldu. Görüntü çekimleri ses aygıtı açmaz.

## Yeniden çalıştırma

Depo kökünden Chrome, Playwright CLI ve projenin wasm-bindgen aracıyla çalıştırın. Kayıtlar için boş bir dizin seçin. Ağır deneyleri sırayla çalıştırın. [Kontrol özeti](checks.txt) ve [lisanslar](../../licenses/audio/THIRD-PARTY.txt) depoda.

```sh
npm test
node scripts/flight-audio.mjs --check
node scripts/audio-licenses.mjs --check
cargo test --locked --release --lib
cargo test --locked --release --lib -- --ignored --test-threads=1
cargo build --locked --release --features audio-check --example sound_check --bin luma-engine
target/release/luma-engine --bench-frames --scene flight
cargo build --locked --release --features audio-check --lib --target wasm32-unknown-unknown
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
node scripts/check-sound.mjs .tools/s01/yeni

# Dağıtım modülünü geri yükle ve gerçek tarayıcı yolunu ölç.
cargo build --locked --release --lib --target wasm32-unknown-unknown
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
cargo build --locked --release --bin luma-engine --example distance_check --example timelapse
node scripts/check-sound-live.mjs .tools/s01/canli
node scripts/check-flight-loading.mjs
node scripts/check-transitions.mjs .tools/s01/gecis
```

Film ve kıyı örneğini aynı zaman çizelgesinden üretmek için FFmpeg kullanın.

```sh
cd .tools/s01/yeni
ffmpeg -f f32le -ar 48000 -ac 2 -i 100000/fixed/metal.f32 -c:a pcm_s16le shore.wav
cd ../../..
target/release/examples/timelapse --flight | ffmpeg -f rawvideo -pixel_format rgba -video_size 1920x1080 -framerate 60 -i pipe:0 -f f32le -ar 48000 -ac 2 -i .tools/s01/yeni/100000/film/metal.f32 -c:v libx264 -threads 4 -crf 16 -preset veryfast -pix_fmt yuv420p -c:a aac -b:a 256k -movflags +faststart .tools/s01/yeni/flight.mp4
```
