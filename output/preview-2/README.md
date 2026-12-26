# Luma · Geliştirici Önizlemesi 2

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · [Paketi hazırlama](../../roadmap/PROJECTS.md#sürümü-yerelde-hazırlama) · [Kullanım](../../scripts/preview/files/README.md) · [Önizleme 1](../preview/README.md)

[Proje merkezi](../project-center/README.md) ile aynı pencerede yeni oyun oluşturabilir, bir oyunu başlatabilir, tanı alabilir veya iki hedef için paketleyebilirsin. Aşağıda ZIP’ten çıkarılan editörün ilk açılışı var. Son projeler listesi henüz yoksa paket üç oyunu gösterir. Daha önce oluşturulmuş listene oyun eklemek için **Proje aç** ile `Games` içindeki klasörü seç.

[![Luma Editor ve üç oyun](projects-tr.png)](projects-tr.png)

[English](projects-en.png) · [Türkçe sahne paneli](editor-tr.png) · [English scene panel](editor-en.png) · [Şablonlar ve araçlar](../../GUIDE.tr.md#proje-merkezi)

## Denenen paket

| Alan | Değer |
| --- | --- |
| Sürüm | `Luma-0.1.0-preview.2-macos-arm64` |
| Kaynak | [`126333f549d31a21bef7837b2bf84c18a4d5dcb4`](https://github.com/LeatherFire/custom_game_engine/commit/126333f549d31a21bef7837b2bf84c18a4d5dcb4) |
| ZIP | 438.605.758 bayt |
| SHA-256 | `058072f6790f72f37d73bc9ee231ca7ae64a09130f4795cfcf9c5b3ee72e960c` |
| Denetim | 2234 dosya ve dört Mac uygulamasının imzası |
| Araçlar | Node 25.9.0, Rust 1.93.1, wasm-bindgen 0.2.114 |

[Denetim kaydı](review.json) bu bilgisayarda üretilen arşive ait. [Görüntü listesi](screens.json) 19 PNG’nin özetini içerir. Kaynakları Git’ten yeniden derleyebilirsin. Yerel imza ve arşiv zamanları nedeniyle başka bir derlemenin ZIP özeti değişebilir.

[Kabul deneyi](../../scripts/preview/accept.mjs) arşivi boşluk ve Türkçe karakter içeren bir yola çıkardı. Geçici kopyada stil dosyasının tek baytını değiştirince doğrulama o dosyayı bildirdi. Özgün içerik tekrar yerleştirilince ilk ve son denetimler eşleşti. Uygulamalar yerel olarak imzalandı. Developer ID ve Apple noter onayı yok.

## Mac ve WebGPU

LaunchServices editörün yeni bir örneğini açtı ve hazır olduktan sonra kapattı. Kıyı Nöbeti arka planda başlatıldığında da 24 kare tamamladı. Her oyunu ayrıca üç şekilde başlattık. Paketli uygulama önce varsayılan ayarlarda, ardından `--frame-gen` ile açıldı. Üçüncü deneme her oyunun kendi kaynaklarından `node luma.mjs run --smoke` ile yapıldı.

| Oyun | Varsayılan gerçek | MetalFX gerçek + ara | Toplam sunum isteği | Kaynaktan gerçek |
| --- | ---: | ---: | ---: | ---: |
| Kıyı Nöbeti | 24 | 24 + 21 | 45 | 24 |
| First Light TS | 24 | 24 + 21 | 45 | 24 |
| First Light Rust | 24 | 24 + 21 | 45 | 24 |

Kısa deneme oyun adımını ve sunum isteklerini sayar. [H14’teki ayrı ölçüm](../metalfx/README.md) Metal’in ekranda gösterim zamanlarını kullanır. Kare üretimi yalnız destekleyen Mac’lerde isteğe bağlı. WebGPU oyunları kendi gerçek karelerini çizer.

[Web menüsü](gallery-tr-1440.png) ve [İngilizcesi](gallery-en-1440.png) Chrome’da yerel sunucudan açıldı. 1440, 900, [390](gallery-tr-390.png) ve [320](gallery-en-320.png) piksel genişlikte bağlantılar taşmadı. [WebGPU kapalı](no-gpu.png) iken üç oyunun bağlantıları devre dışı kaldı. Dar görünüm testleri masaüstü tarayıcısında yapıldı.

| WebGPU | Açılış | Hareket |
| --- | --- | --- |
| Kıyı Nöbeti | ![Başlangıç](shore-start.png) | ![İskele](shore-move.png) |
| First Light TS | ![TS](ts-start.png) | ![TS hareket](ts-move.png) |
| First Light Rust | ![Rust](rust-start.png) | ![Rust hareket](rust-move.png) |

## Kendi oyununu oluşturma

Paketin motoruyla dışarıda beş proje oluşturuldu. **İlk Işık** ve **Fener Rotası** için TypeScript ile Rust, **Kıyı Nöbeti** için TypeScript denendi. Oyun kimlikleri, giriş dosyaları, varlıkları ve bildirimleri denetlendi. [J06 deneyinde](../project-center/README.md#iki-oyun-aynı-araçlar) editör ve komut satırı ile iki dilde üretilen paketleri dosya dosya karşılaştırdık.

| AI02 tanısı | Metal | WebGPU |
| --- | --- | --- |
| Kıyı Nöbeti | [831 nesne, dört rüzgâr uyarısı](diagnose-shore-metal.png) | [831 nesne, dört rüzgâr uyarısı](diagnose-shore-web.png) |
| First Light TS | [5 nesne, uyarı yok](diagnose-ts-metal.png) | [5 nesne, uyarı yok](diagnose-ts-web.png) |
| First Light Rust | Cargo derleme denetimi geçti | WASM derleme denetimi geçti |

`WIND_NAME_DEPENDENT` bitkide rüzgârın dosya adına bağlı olduğu durumları gösterir. Rust için yukarıdaki görüntüler Chrome’da çalışan oyundan alındı. AI02 Rust denetimi yalnız derlemeyi sınar.

## Kıyı Nöbeti’ni bitirme

[Metal kaydı](route/metal.json) paketlenmiş oyunun kaynaklarını ve ayrı kayıt alanını kullanan [ekran dışı deneye](../../examples/trail_check.rs) ait. [WebGPU kaydı](route/web.json) paketteki oyunun [Chrome’da](../../scripts/trail/browser.mjs) çalışmasını gösteriyor. Otomatik girdilerle Çam levhasından sonra yeniden yükleme, Dalga, Güneş, bitiş ve sıfırlamayı denedik. Bozuk kayıt ve yazma hatasında eski içeriğin korunmasını sınadık.

| Yüklemeden sonra | Mesafe | Adım olayı |
| --- | ---: | ---: |
| Metal | 39,10 m | 48 |
| Chrome WebGPU | 39,15 m | 48 |

Adım olayları hoparlör çıkışını ölçmez. Bu kısa tur, [U05’in on dakikalık oturumlarından](../trail/README.md) ayrı tutuldu. Fiziksel ikinci Mac, M1 ölçümü ve eşlenmiş UE5 görüntüsü ertelendi. Güç tüketimi ile arka plan yükü sabitlenmedi. Bu kabul deneyi hız karşılaştırması yapmıyor.

## Tekrarlama

```sh
npm run test:preview -- "../Luma Releases/Luma-0.1.0-preview.2-macos-arm64.zip"
node scripts/preview/report.mjs --preview-2
node scripts/trail/report.mjs --quick output/preview-2/route
```

İlk komutu yalnız güvendiğin yerel ZIP üzerinde çalıştır. Diğer ikisi depodaki sonuçları denetler. [Kısa turu](../preview/README.md#arşivden-bir-tam-tur) yeniden çalıştırırken `kit` değişkenine Önizleme 2 dizinini ver.

[Car Concept](../../assets/car/LICENSE.md) · Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH. Luma’da renk, UV, malzeme ve dokular uyarlandı, logolar kaldırıldı. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [Kıyı Nöbeti varlık bildirimleri](../../scripts/trail/NOTICE.md) · [Ortamlar ve sahne modelleri](../../assets/LICENSE.md)
