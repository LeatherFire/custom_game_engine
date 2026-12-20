# J05-B · İki dilde Kehribar

20 Aralık 2026 · Apple M3 Pro · [Oyun ve çalıştırma](../../games/amber/README.md) · [Mimari karar](../../roadmap/RUST-GAME.md) · [Oyun kodu](../../games/amber/src/lib.rs) · [TS karşılığı](../../games/amber/verify/reference.ts)

**Bağımsız Rust oyun projesi çalışıyor.** Oyun motoru Cargo ile alır. Oyun durumunu kendi yönetir ve her karede yalnız değişiklikleri gönderir. Mac uygulaması Metal, tarayıcı sürümü WebGPU kullanır. Mac uygulamasında TypeScript çalıştırıcısı gerekmez. Tarayıcıda oyun ve motor ortak WASM modülüne derlenir. Editör ve oyun kodu ayrı kalır.

![Chrome’da Kehribar, ilk taş toplandıktan sonra](web-play.png)

## Ne sınandı?

| Deney | Sonuç |
|---|---|
| Aynı giriş | İki dil × iki hedef × iki konum × 32 adım. Her adımda D basılı, süre 1/60 saniye. Top başlangıca göre 1,6 m ilerledi. 0 tabanlı 12. adımda ilk taş kaldırıldı. Nesne sayısı 25’ten 24’e indi, tek bir ses komutu verildi. |
| Uzaklık | Merkez ve [60.000, 0, −80.000] metre. Her platformda tüm nesne kimlik ve konumları iki dil arasında kontrol edildi. 256 satırda topun hesaplanan konumu ile beklenen arasındaki fark bileşen başına 0,000001 m altında. [Metal](native.tsv) · [WebGPU](web.tsv) |
| Görüntü | 640 × 360, 0, 15 ve 31. kare. [24 karşılaştırmada](pixels.tsv) aynı platformda diller arası en büyük kanal farkı Metal’de 1/255, Chrome’da sıfır. Metal ile Chrome arasında en çok 3/255. [İlk kare](0-rust-0.png) · [Son kare](0-rust-31.png) · [100 km Metal](100000-rust-15.png) · [100 km Chrome](web-100000-rust-15.png) |
| Paket | Geçici imzalı macOS uygulaması 24 kare çalışıp normal kapandı. Chrome’da paket bir alt dizinden açıldı. Gerçek klavye olayıyla D basılı tutuldu, 57.644 baytlık WAV yanıtı geldi. Doğrulama sırasında tarayıcı hatası alınmadı. |
| Hata ve yaşam döngüsü | [Rust testleri](../../src/game/tests.rs) bozuk dönüşüm, renk ve fizik, aynı kimliğin iki kez oluşturulması, silme, ses bağı, toplu sorgu ve bin nesneyi kapsar. [İlk dünya ve girişler](../../src/play.rs) denetlenir. Tarayıcıda bağlı Rust oyununa ikinci bir TS paketi kabul edilmez. |

Sabit adımda ses aygıtı açılmıyor. Kilitli aygıtta kısa efektler hemen temizlendiği için komut sayacını okuyoruz. Paket deneyi dosyanın geldiğini doğrular. Bu sonuç sesin hoparlörden nasıl duyulduğunu ölçmez. Görüntü karşılaştırması sabit adımları kapsar. TS karşılığı deneye özel bir pakettir. Bu çalışma genel bir TS proje oluşturucusu sunmuyor.

## Süreler

Yalıtılmış ve başlangıçta boş oyun derleme dizininde Cargo, Mac için yaklaşık 60 saniye, web için 46,64 saniye bildirdi. Bağımlılıklar yerel önbellekteydi. Kod imzası ve JS bağlama işlemleri bu sürelere dahil değil. İlk denemede motor ve oyun aynı çıktı dizinini paylaşınca bir sonraki motor derlemesinde aynı sürümde iki farklı wgpu türü görüldü. [Paketleyici](../../scripts/package-rust.mjs) artık oyunun kendi target dizinini kullanıyor. Oyun derlemesinden hemen sonra motorun platform deneyi yeniden derlenebildi.

[JavaScriptCore ölçümü](jsc.tsv) iki ayrı başlangıç için TS paketlerini üretti ve Metal deneyine giren kayıtlarla 64 adımda bayt bayt eşledi. Başlıklar hariç 32 karede merkezde toplam 4.056, 100 km’de 4.752 bayt aktarıldı. İlk kurulum dahil JS çalıştırma ve paket okuma ortalamaları sırasıyla 41,25 ve 20,89 µs. Bunlar iki kısa tur. Mesafeyle hızlanma veya dil karşılaştırması için yeterli değiller.

[Metal zamanları](native-timing.tsv) ve [Chrome zamanları](web-timing.tsv) sabit adımlı 640 × 360 GPU kayıtları. Rust’ta merkezde ortalama komut hazırlama 2,76 µs ve sahneye uygulama 3,84 µs. 100 km’de 2,93 ve 2,54 µs. İlk kurulum dahildir. Rust tarafında sayısal TS paketine dönüştürme yok. TS için Metal deneyinde önceden oluşturulan paketler kullanıldığı için bu sütunlar boş. GPU, Metal’de her koşulda 32, Chrome’da hazır olan 30 zaman örneğini raporladı. GPU kuyruğu adımlar arasında beklendi. Buradan canlı FPS veya bir dilin daha hızlı olduğu sonucu çıkmaz.

1440 × 900 canlı denemelerde 30 ısınma aralığından sonra 120 aralık ölçüldü. [Mac ilk turda](native-live.tsv) oyun güncellemeleri arasında p95 24,35 ms. Bir aralık **14.147,60 ms**, bir başkası 255,80 ms sürdü. Bu kayıtta pencere görünürlüğü ve sunum saati olmadığı için neden kesin değil. [Web paketinde](web-live.tsv) Chrome rAF p95 16,8 ms. Mac’te güncelleme başlangıcı ile tarayıcıda rAF farklı saatlerdir. İkisi de fiziksel sunum ölçümü sağlamaz. Ağır orman sahnesinin [1080p sunum deneyi](../reflection-contribution/README.md) ayrıdır.

[İkinci](native-live-2.tsv) ve [üçüncü](native-live-3.tsv) Mac turlarında p95 sırasıyla 8,79 ve 8,75 ms, en uzun aralık 8,96 ve 17,12 ms. [Chrome tekrarında](web-live-2.tsv) rAF p95 16,7 ms. 14 saniyelik kesinti tekrarlanmadı. İlk kayıt silinmedi. Kesintinin çözüldüğünü söylemek için veri yok. Tekrarlanırsa pencerenin örtülmesi, odak değişimi, yüzey bekleme ve sunum saatlerini aynı kayda al.

## Yeniden üretme

Depo kökünde Node, Rust, macOS, Chrome, wasm32-unknown-unknown hedefi ve Cargo.lock ile eşleşen wasm-bindgen CLI gerekir. Chrome deneyi Playwright CLI kullanır. Test derlemesi dağıtımın dışında tutulur. Aşağıdaki komutları sırayla çalıştır.

```sh
d="$PWD/.tools/amber-verify"
node games/amber/verify/packets.mjs "$d"
node scripts/package-rust.mjs games/amber
games/amber/dist/Kehribar.app/Contents/MacOS/amber --smoke
(
  cd games/amber || exit 1
  cargo run --locked --release --example jsc -- "$d" >"$d/jsc.tsv"
  cargo run --locked --release --example check -- "$d"
  cargo run --locked --release --example live >"$d/native-live.tsv"
  cargo build --locked --release --target wasm32-unknown-unknown --lib --features verify
  ../../.tools/wasm-bindgen --target web --out-name amber --out-dir "$d" target/wasm32-unknown-unknown/release/amber.wasm
)
node games/amber/verify/browser.mjs "$d"
node games/amber/verify/report.mjs "$d"
```

Kayıtları yeniden çizmeden kontrol etmek için `node games/amber/verify/report.mjs` yeterli. [J01-B deneyi](../projects/README.md) bağımsız projelerde AI02, dağıtım ve kaynak olmadan açılışı kapsıyor. Temiz Mac kabulü açık.
