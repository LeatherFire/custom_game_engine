# N01 · Turna Göleti

15 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · Quality · [Klip ve API kararı](../../roadmap/ANIMATION.md)

[5 saniyelik uçuş kaydı](flight.mp4) · [Luma Editor](editor.png) · [Model](../../assets/animation/README.md) · [TypeScript sahnesi](../../game/flight.ts)

**E** tuşu turnaları açar. İki turna aynı GLB’yi paylaşır. Öndeki `Flight` klibini sıfırdan, diğeri 0,83 saniyeden 0,91 kat hızla oynatır. Oyun döngüsü yalnız iki nesnenin rotasını ve takip kamerasını günceller. Kemik başına oyun çağrısı yoktur. Otomatik takipten çıkmak için kamerayı hareket ettirin. Tekrar **E** ile başlangıca dönün.

| Metal · 0,25 s | WebGPU · 0,25 s |
|---|---|
| [![Metal](metal.png)](metal.png) | [![WebGPU](web.png)](web.png) |

[Kanatlar aşağıda, 1. saniye](down.png). Kareler 100 km koşusundan. Video Metal ile 300 ayrı kare olarak üretildi. 60 kare/sn dosyanın oynatma hızıdır. Canlı çizim hızı aşağıdaki ölçümlerde daha düşük.

## Poz, hareket ve gölge

- [Model denetimi](../../scripts/crane.mjs) Three.js ile iki klibin her birini 97 zamanda örnekler. [Rust testleri](../../src/skin/tests.rs) başlangıç matrislerini, iki anahtar arasındaki sınırları, döngü uçlarını, ara değer yöntemlerini ve hatalı veriyi denetler.
- [Metal testi](../../src/renderer/shadow_test/animation.rs) her malzemenin GPU çıktısını okur. 23.912 köşenin konumunu CPU’da her eklemin etkisini ayrı toplayarak denetler. Tolerans 0,00001 m. Güncel köşeler görünürlük kutularında kaldı. Önceki poz, normal ve teğet uzunlukları da geçti. Bu test model alanını ve gölge derinliğini ölçer. Her olası kamera hareketi için iz bırakmama garantisi vermez.
- Model ve ışık sabitken 0 ile 0,84375 saniye arasında yakın güneş haritasında 129.655 derinlik değeri değişti. 2 saniyede ilk harita birebir geri geldi. Kamera başlangıcı 100 km’de 48 m kaydırılıp geri alındığında poz geçmişi korundu. Aynı kimlikle sahne yeniden kurulduğunda önceki poz kullanılmadı. Silme sonrası iki örneğe özel tampon türü de serbest kaldı.
- [Görüntü farkları](motion.tsv) aynı rotada yalnızca klip hızı sıfırlanan deneyi gösterir. 100 km’de Metal’in ilk karesinde fark sıfır. 60. karede RGB kanallarından en az birinde 10 birimi aşan fark üst bölgede 115.586, su bölgesinde 143.946 pikselde görüldü. Bunlar ekran bölgeleridir. Yalnızca kanat veya yansımaya ait pikselleri ayırmaz.

## Platform ve uzaklık karşılaştırması

[Betik](../../scripts/check-flight.mjs) her koşuda aynı 122 kare paketini verir. 0 ve 100 km, oynayan ve sabit klipler, iki platform için toplam 80 PNG incelendi. Her koşuda 0, 15, 30, 45, 60, 90, 118, 119, 120 ve 121. kareler saklandı. Eşik her karede ortalama mutlak RGB farkı için 0,05, seçili kareler arasındaki değişim farkı için 0,1. Birimler 0–255 aralığındadır. [Özet](summary.tsv) · [Kareler](comparisons.tsv) · [Ölçülen derleme](build.txt)

| Oynayan kliplerin karşılaştırması | Ortalama fark | En yüksek kare ortalaması | En yüksek zamansal ortalama |
|---|---:|---:|---:|
| Metal, merkez ile 100 km | 0,00033 | 0,00076 | 0,00099 |
| WebGPU, merkez ile 100 km | 0,00332 | 0,01397 | 0,01721 |
| Metal ile WebGPU, merkez | 0,03213 | 0,03919 | 0,07285 |
| Metal ile WebGPU, 100 km | 0,03338 | 0,03907 | 0,07258 |

Ortalama eşikler geçti. Tekil kanal farkı platformlar arasında 148’e kadar çıktı. Sonuçlar piksel piksel özdeşliği göstermiyor. Mesafe testinde kamera ve sahne beraber taşındı. 48 m referans geçişi ayrı Metal testindedir.

**Gecikmeli yükleme.** Ön yüklemeli testin dışında, gerçek tarayıcı uygulamasında göl dosyasını 700 ms geciktirdik. İlk denemede turna, diğer modellerin yüklenmesini beklerken ilerledi. 32. görüntünün Metal’den ortalama farkı 5,36 oldu. Çekim modunda bekleyen dosyalar varken kare ilerlemiyor. Son dosya gelince oyun ve gökyüzü birlikte başlıyor. [Önce ve sonra](capture.tsv) içinde `webtest` ilk denemeyi, `webfix` düzeltmeyi gösteriyor. [Kalıcı test](../../scripts/check-flight-loading.mjs) tekrarında farklar [0,03089 ve 0,03099](loading.tsv). Canlı oyunda E → X → E geçişi de çalıştı.

## Süre ve bellek

M3 Pro, prizde, pil göstergesi %76. Adaptör gücü, arka plan yükü ve ısıl koşullar sabitlenmedi. Ağır koşular sırayla yapıldı. Gerçek M1 veya UE5 karşılaştırması yok.

| 100 km takip kamerası | Oynatma ortalaması | p95 | Aynı rotada sabit kanatlar | Fark |
|---|---:|---:|---:|---:|
| Metal | 29,82 ms | 31,20 ms | 29,41 ms | +0,41 ms |
| Chrome WebGPU | 29,48 ms | 31,40 ms | 29,25 ms | +0,23 ms |

[Seri ölçüm](timings.tsv) ilk 32 kareyi dışarıda bırakır ve 90 karede GPU tamamlanmasını bekler. Görüntü kaydetme ve ağ süresi dahil değildir. Her modda bir koşu yapıldı. Küçük farklar gürültü içerebilir. Sabit kanat deneyi tüm nesne ve kamera hareketini korur.

[GPU tamponları](memory.tsv) her iki platformda iki turna için 765.184 bayt ortak eklem indeksi ve ağırlık, 1.792 bayt matris, 2.486.848 bayt poz ve geçmiş içerir. Toplam **3.253.824 bayt, yaklaşık 3,10 MiB**. Taban model, dokular, sürücü ve CPU alanları hariç. GPU’ya değişen karede 28 eklem matrisi yazılır. Beş malzeme ve iki örnek için tek hesaplama geçişinde on iş grubu dizisi gönderilir.

**Ayrı kamera turu.** Panel ve profil kapalı, 180 kare. [İlk](flight1.txt) ve [ikinci](flight2.txt) koşularda 34,5 ve 34,6 FPS ölçüldü. **1080p60 bu sahnede sağlanmadı.** [Profil açık turda](profile.txt) iskelet aşaması 0,856 ms, yerel yansıma yüzey kaydı 12,231 ms, yerel yansımalar 8,176 ms ortalama süre gösterdi. GPU aralıkları örtüşür. Bu sayılar toplanamaz. Statik çevrenin yansıma kaydını hareketli nesnelerden ayırmanın maliyetini ayrıca ölçmek yararlı olur.

Aynı küp ve küre turunda [önce](old1.txt) ve [tekrar](old2.txt) 10,15 ve 9,91 ms, [yeni](new1.txt) ve [tekrar](new2.txt) 9,92 ve 9,96 ms görüldü. Eski oyuncu `c6cb5f9`. Buradan hız kazancı çıkarmıyoruz. [İlk kare kontrolünde](capture.tsv) küp ve küre aynı, Orman Gölü’nde yalnız bir piksel 3 birimi aştı. [Orman Gölü’nün 37 eşlenmiş karesi](lake.tsv) Metal ve WebGPU arasında ortalama 0,03178 fark verdi.

## Yeniden çalıştırma

Ana dizinde macOS, Metal, Chrome WebGPU, FFmpeg, wasm32 hedefi ve projedeki wasm-bindgen aracıyla çalıştırın. [Test özeti](checks.txt) ve [mimari](../../ARCHITECTURE.md#n01--iskelet-animasyonu) ayrıntıları içerir.

```sh
npm test
node scripts/crane.mjs --check
cargo test --locked --release --lib
cargo test --locked --release --lib -- --ignored --test-threads=1
cargo build --locked --release --example distance_check --example timelapse --bin luma-engine
cargo build --locked --release --lib --target wasm32-unknown-unknown
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
node scripts/check-flight.mjs .tools/n01/flight-$(date +%s)
node scripts/check-flight-loading.mjs
target/release/luma-engine --scene flight --bench-frames
target/release/luma-engine --scene flight --bench --profile
target/release/examples/timelapse --flight | ffmpeg -f rawvideo -pixel_format rgba -video_size 1920x1080 -framerate 60 -i pipe:0 -an -c:v libx264 -threads 4 -crf 16 -preset veryfast -pix_fmt yuv420p -movflags +faststart flight.mp4
```
