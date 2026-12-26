# Luma Engine · Geliştirici önizlemesi 1

[Başlangıç ve tuşlar](../../scripts/preview/files/README.md) · [S1 kararı](../../roadmap/PROJECTS.md#j07--geliştirici-önizlemesi) · [Makine kaydı](review.json) · [Görüntü özetleri](screens.json)

**0.1.0-preview.1** sürümünde Luma Editor ve üç oyun ayrı Mac uygulamaları olarak açılır. Kıyı Nöbeti, First Light TS ve First Light Rust aynı zamanda WebGPU üzerinde oynanabilir. Düzenlenebilir proje klasörleri, motorun kaynak kodu ve sürüm bilgisi arşivde gelir. Hazır sahneleri düzenlemek için native editörü, bağımsız oyun geliştirmek için komut satırını kullan.

[![Türkçe oyun seçimi](gallery-tr-1440.png)](gallery-tr-1440.png)

## Denenen arşiv

26 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome/159.0.0.0 · Node 25.9.0 · Rust 1.93.1 · wasm-bindgen 0.2.114

| Kayıt | Sonuç |
|---|---|
| Kaynak | [79412f5](https://github.com/LeatherFire/custom_game_engine/tree/79412f548a7e776c497af9d2bb847d2e65e15408) |
| ZIP | `Luma-0.1.0-preview.1-macos-arm64.zip` · 414,93 MiB |
| SHA-256 | `d40c0e8f340792e381c6524d240499073f68be23432c7930a34f572429455d2a` |
| İçerik | 2.097 dosya özeti · dört arm64 uygulamanın yerel imzası |
| Kurulum | Boşluk ve Türkçe harf içeren yeni klasör · `npm ci` öncesi üç web oyunu · ardından npm ve Cargo ile geliştirme |
| Bozuk dosya | Ayrı kopyadaki stil dosyasının tek baytı değişince denetim dosyayı adıyla bildirdi. Geri yüklenince geçti. |

Özet bu yerel arşivi tanımlar. Yeniden derlerken imzalar ve arşiv zamanları değişebilir. İkili ZIP Git deposuna eklenmedi. [Paketleyici](../../scripts/preview/build.mjs) kaynakları Git kaydından okur. Tam Git LFS kanıt galerisi pakette yer tutucularla temsil edilir. Oyunların varlıkları tamdır. Motorun ve varlıkların [lisanslarını](../../roadmap/PROJECTS.md#motoru-oyunla-dağıtmak) birlikte incele.

## Mac ve WebGPU sonuçları

| Proje | Mac dosyası | Web dosyası | Ortak girdi | Mac açılışı | Chrome’da giriş |
|---|---:|---:|---:|---|---|
| Kıyı Nöbeti | 30 | 28 | 22 | 24 kare | [Yola çık](shore-start.png) · [Yürüyüş](shore-move.png) |
| First Light TS | 14 | 12 | 6 | 24 kare | [Başlangıç](ts-start.png) · [Hareket](ts-move.png) |
| First Light Rust | 9 | 9 | 4 | 24 kare | [Başlangıç](rust-start.png) · [Hareket](rust-move.png) |

[Ortak denetim](../../scripts/preview/payload.mjs) ana varlıkları, yan dosyaları ve ortak bildirimleri kaynaklarla karşılaştırdı. TypeScript oyun paketi Mac ve web’de aynı. Her oyunda Metal için 154, WebGPU için 118 normal Cargo bağımlılığının bildirimi var. Editörde 156. Üç WASM dosyasında tanı, ses veya fizik deneyi için dışa aktarılan işlev bulunmadı. Editör uygulaması oyuncu paketlerinin dışında kaldı.

- **Mac.** [Deney](../../scripts/preview/accept.mjs) üç uygulamayı boş çalışma dizini ve geçici HOME ile başlattı. Kıyı Nöbeti ayrıca LaunchServices ile arka planda 24 kare sundu. Her projenin düzenlenebilir kopyası da `node luma.mjs run --smoke` ile 24 Metal karesi sundu. Bunlar oynanış hızı ölçümü değildir.
- **Editör.** Paketli uygulama otomobil sahnesini [Türkçe](editor-tr.png) ve [İngilizce](editor-en.png) panelle çizdi. Görüntüler 2560 × 1708, iç sahne 1920 × 1080. `--panel --capture` kullanıldı. Görsel incelemede sahne ağacı, ayrıntılar ve içerik alanını kontrol ettik. [LaunchServices ile ayrı açılışta](../../scripts/preview/launch.swift) editörün yeni bir örneği normal başlatmayı tamamladı. Dört saniye sonra o örnek kapatıldı. Bu sırada menüler elle kullanılmadı. Modelin örnekleme ayarı için mevcut `SAMPLER_OVERRIDE` uyarısı sürüyor. Canlı seçim, kaydetme ve geri alma deneyi [UI03 kaydında](../editing/README.md).
- **Web.** [Chrome deneyi](../../scripts/preview/browser.mjs) üç gerçek dağıtımı 1120 × 700 pencerede açtı, GPU kuyruğunu bekledi ve klavyeyle hareket ettirdi. Galeri [İngilizce masaüstü](gallery-en-1440.png), 900 piksel, [Türkçe 390](gallery-tr-390.png) ve [İngilizce 320](gallery-en-320.png) düzenlerinde de taşmadı. Dil yenileme sonrasında korundu. [WebGPU API’si kapatıldığında](no-gpu.png) üç bağlantı devre dışı kaldı. Bu bir fiziksel telefon deneyi değildir.
- **AI02.** Kıyı Nöbeti’nde [Metal](diagnose-shore-metal.png) ve [WebGPU](diagnose-shore-web.png) tanıları 831 nesne ve dört `WIND_NAME_DEPENDENT` uyarısı verdi. Kayıt erişimi tanı sırasında kapalıdır. First Light TS [Metal](diagnose-ts-metal.png) ve [WebGPU](diagnose-ts-web.png) tanılarında beş nesne, sıfır uyarı. Rust iki hedefte `cargo check` ile denetlendi. Rust çalışırken alınan görüntüler gerçek web oyunundandır.

[![Luma Editor Türkçe paneli](editor-tr.png)](editor-tr.png)

Editör görüntüsündeki [uyarlanmış Car Concept](../../assets/car/LICENSE.md) modeli Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Kıyı Nöbeti için [varlık bildirimleri](../../scripts/trail/NOTICE.md) ve [oynanış deneyi](../trail/README.md) ayrı tutulur.

## Arşivden bir tam tur

Aynı ZIP yeniden çıkarıldı. [Metal](route/metal.json) deneyi paketteki oyun dosyalarını, ayrı kayıt dizini ve otomatik girdilerle, ekran dışı çizen [test oynatıcısında](../../examples/trail_check.rs) kullandı. [WebGPU](route/web.json) deneyi [Chrome üzerinden](../../scripts/trail/browser.mjs) arşivdeki dağıtımı açtı. İkisinde de Çam levhasından sonra oyun tekrar yüklendi. Dalga ve Güneş levhaları, nöbetçinin selamı, bitiş ve yeniden başlama kontrol edildi. Her iki hedefte de yüklemeden sonra yaklaşık 39,1 m yürüyüş ve 48 adım olayı kaydedildi. Adım sayısı duyulan sesin ölçümü değildir.

Bozuk JSON ile ilk işarete kadar gidildiğinde dosyanın içeriği korundu. Son işarette Mac’te geçici dosya oluşturma, tarayıcıda depolama kotası hatası denendi. İki işaretlik eski kayıt değişmedi. Metal’de bu iki hata kontrolü oynatıcı içinde yapılır, tarayıcıda JSON kaydına da yazılır. Bu kısa tur [U05’in iki ayrı 10 dakikalık deneyine](../trail/README.md) dahil edilmedi.

Açılmış önizlemeyle yeniden denemek için Git kopyasının kökünde çalıştır. `kit` için kendi arşivinin tam yolunu kullan.

```sh
kit="/path/to/Luma-0.1.0-preview.1-macos-arm64"
out=$(mktemp -d)
out=$(cd "$out" && pwd -P)
runner="$PWD/target/release/examples/trail_check"
cargo build --locked --release --features diagnostics,audio-check --example trail_check
(cd "$kit/Mac/Kıyı Nöbeti.app/Contents/Resources" && "$runner" "$out" 0)
node scripts/trail/browser.mjs "$kit/Web/shore" "$out"
node scripts/trail/report.mjs --quick "$out"
```

Depodaki kayıtları tekrar doğrulamak için `node scripts/trail/report.mjs --quick output/preview/route` yeterli.

## İlk denemeler ve sınırlar

[Bağımsız TS ve Rust deneyi](../projects/README.md#j07-ile-ikinci-cihaz-hazırlığı) ayrıca kaynak klasörlerini kaldırdıktan sonra dört dağıtımı yeniden çalıştırdı. Dağıtım ikililerinde kullanıcı dizini yolları için [ortak denetim](../../scripts/projects/distribution.mjs) var.

İlk yerel sunucu stil dosyasını yanlış MIME türüyle gönderdi. Tarayıcı iki dili aynı anda gösterdi. Sunucu düzeltildi ve kaynak türleri için test eklendi. İlk otomatik web deneyi, tarayıcının yerel TypeScript oyunu için ürettiği `blob:` adresini dış istek olarak bildirdi. Denetim artık yalnız aynı sunucuya ait bu bellek içi modülleri tanır. Yabancı adresler ve başarısız yanıtlar hata olarak kalır.

Bu sürüm aynı M3 Pro’da sınandı. Adaptör bağlıydı. Güç tüketimi ve arka plan yükü sabitlenmedi. Ekranda görünen sayaçlardan performans karşılaştırması yapılmadı. Uygulamalar ad hoc imzalı. Developer ID ve Apple noter onayı yok. [J01 için temiz ikinci Mac ve Finder açılışı](../projects/README.md#tekrarlama-ve-temiz-cihaz) bekleniyor. UE5 eşlemesi ve gerçek M1 MacBook ölçümü ertelendi. Native proje yöneticisi [J06](../../roadmap/PROJECTS.md#j06--c-seçeneği-native-proje-yöneticisi) ileride görüşülecek.

## Tekrarlama

Güvendiğin Git kopyasında çalıştır. Yeni arşiv için boş bir hedef kullan. Başka birinin arşivindeki programları doğrulanmadan çalıştırma.

```sh
npm run preview:doctor
npm run preview -- "../Luma Releases"
npm run test:preview -- "../Luma Releases/Luma-0.1.0-preview.1-macos-arm64.zip"
node scripts/preview/report.mjs
```

Son komut depodaki kanıtı çevrimdışı denetler. Yeni deneyi arşive almak için önce yazılan dizindeki görüntüleri ve raporu incele. Ardından `node scripts/preview/report.mjs --reviewed /path/to/review` kullan.
