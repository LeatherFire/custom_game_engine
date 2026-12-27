# Luma · Geliştirici Önizlemesi 3

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome 159 · [Kurulum ve kullanım](../../scripts/preview/files/README.md) · [İki Oda](rooms/README.md) · [Önizleme 2](../preview-2/README.md)

**[Güncel paket · 3.1](update/README.md)** ile F2, gölgeli ışıkları süzme ve iki boş odanın içeriden önizlemesi geldi. Aşağıdaki ölçümler üçüncü önizlemenin ilk arşivini anlatır.

[![Klasörler ve dört şablonla açılan proje merkezi](projects-tr.png)](projects-tr.png)

**İki Oda TS** veya **İki Oda Rust** ile başla. Güneşi döndür, odayı değiştir, gölgeleri kapatıp aç. **Esc** arayüzü gizler, tıklamak geri getirir. Kendi kopyan için **Yeni proje → İki Oda** ile dil seç. Hazır sahnelerdeki editör değişiklikleri bağımsız oyuna yazılmaz. [Ayrıntılı karşılaştırma](rooms/README.md) iki oyunu aynı benzetim adımında sınar.

[Proje merkezi · English](projects-en.png) · [Editörde Bahçe Salonu](editor-tr.png) · [Listening Room in the editor](editor-en.png) · [Işık karşılaştırması](../local-shadows/README.md) · [Yeni sahne düzeni seçenekleri](../../roadmap/UI.md#ui07--bağımsız-oyunun-sahnesini-düzenleme)

## İlk arşiv

| Alan | Değer |
|---|---|
| Yerel Apple Silicon paketi | `Luma-0.1.0-preview.3-macos-arm64` |
| Kaynak | [`66a25837478b08383dc7b5dbf4b041e8002ce244`](https://github.com/LeatherFire/custom_game_engine/commit/66a25837478b08383dc7b5dbf4b041e8002ce244) |
| ZIP | 642.347.596 bayt |
| SHA-256 | `fb68bc4e1d42b9e972ac852b187ecc0983f3e3887cbeafb2a8619594b5ff4b3d` |
| Denetim | 3.122 dosya ve altı Mac uygulamasının imzası |
| Araçlar | Node 25.9.0, npm 11.12.1, Rust 1.93.1, wasm-bindgen 0.2.114 |

[Kabul deneyi](../../scripts/preview/accept.mjs) yeni ZIP’i Türkçe karakter ve boşluk içeren ayrı bir klasöre açtı. Geçici kopyada `Web/gallery.css` içindeki bir bayt değiştiğinde denetleyici doğru dosyayı gösterdi. Özgün içeriği geri koyunca ve tüm örneklerden sonra arşiv tekrar doğrulandı. [Denetim kaydı](review.json) ve [26 PNG’nin özeti](screens.json) bu derlemeye ait. Zaman damgaları ve imzalar nedeniyle yerel derlemelerin ZIP özetleri farklı olabilir. Uygulamalar yerel olarak imzalandı. Developer ID ve Apple noter onayı yok.

## Metal ve oyun paketleri

Editörü macOS LaunchServices ile ayrı bir işlemde başlattık. Hazır olduktan sonra yalnız bu örneği kapattık. Kıyı Nöbeti de arka plandan çağrıldığında 24 gerçek kareyi tamamladı. Aşağıda doğrudan uygulama açılışları ve `Games` içinden yapılan `node luma.mjs run --smoke` denemeleri var.

| Oyun | Eşleşen ortak dosya | Mac / web dosya sayısı | Varsayılan gerçek | MetalFX gerçek + ara | Sunum isteği | Kaynaktan gerçek |
|---|---:|---:|---:|---:|---:|---:|
| Kıyı Nöbeti | 22 | 30 / 28 | 24 | 24 + 21 | 45 | 24 |
| İki Oda TS | 68 | 76 / 74 | 24 | 24 + 21 | 45 | 24 |
| İki Oda Rust | 68 | 73 / 73 | 24 | 24 + 21 | 45 | 24 |
| First Light TS | 6 | 14 / 12 | 24 | 24 + 22 | 46 | 24 |
| First Light Rust | 4 | 9 / 9 | 24 | 24 + 22 | 46 | 24 |

[İçerik denetimi](../../scripts/preview/payload.mjs) seçilen ortak dosyaların özetini oyun kaynağı, Mac kaynakları ve web dizini arasında karşılaştırdı. Her pakette çalışma zamanı bildirimleri mevcut. Bildirimdeki Cargo bağımlılığı sayısı Mac’te 154, web’de 118. Oyunlara editör ve MCP eklenmedi. WASM dışa aktarımlarında tanı ve deney işlevleri görülmedi.

[MetalFX](../metalfx/README.md) destekleyen aygıtlarda `--frame-gen` ile açılır. Varsayılan kapalıdır. Tablo oyun adımıyla sunum isteğini ayrı sayar. Ekranda görülen karelerin zamanları bu deneye dahil değildir.

## WebGPU ve iki dilde oyunlar

[Web menüsü](gallery-tr-1440.png) ve [İngilizce sürümü](gallery-en-1440.png) npm kurulumundan önce yerel sunucudan açıldı. [900](gallery-en-900.png), [390](gallery-tr-390.png) ve [320](gallery-en-320.png) piksel genişlikte de bağlantılar taşmadı. [WebGPU kapalıyken](no-gpu.png) beş bağlantı kapandı ve gerekçe göründü. Dar ekranları masaüstü tarayıcısında denedik.

| Chrome WebGPU | Başlangıç | İkinci görünüm |
|---|---|---|
| İki Oda TS | ![Bahçe Salonu](rooms-start.png) | ![Plak Odası](rooms-move.png) |
| İki Oda Rust | ![Bahçe Salonu](roomsRust-start.png) | ![Plak Odası](roomsRust-move.png) |
| Kıyı Nöbeti | ![Menü](shore-start.png) | ![İskele](shore-move.png) |
| First Light TS | ![TS başlangıç](ts-start.png) | ![TS hareket](ts-move.png) |
| First Light Rust | ![Rust başlangıç](rust-start.png) | ![Rust hareket](rust-move.png) |

## Yedi proje ve on tanı

Arşivdeki motorla yedi dış proje oluşturduk. İlk Işık, Fener Rotası ve İki Oda iki dilde de çalışmaya hazırlandı. Kıyı Nöbeti TypeScript kullanıyor. Kaynak girişleri, kimlikler ve varlıklar karşılaştırıldı. İki Oda’nın iki sürümü de 29 model aldı.

Arşivdeki beş oyunda AI02 çalıştırıldı. Her birini ayrıca [salt okunur MCP](../../scripts/mcp/README.md) ile **tek proje** olarak inceledik. TypeScript’in altı PNG’sinde gelen baytların özeti ve nesne sayıları AI02 ile eşleşti. Rust’ın dört raporu kare alanını boş bıraktı. Yukarıdaki Rust görüntüleri çalışan web oyunundan. [Ayrı bir deney](../mcp/README.md) editörden izin verilen canlı oturumu ve iznin geri alınmasını sınar.

| AI02 ve AI03 | Metal | WebGPU |
|---|---|---|
| Kıyı Nöbeti | [831 nesne, dört uyarı](diagnose-shore-metal.png) | [831 nesne, dört uyarı](diagnose-shore-web.png) |
| İki Oda TS | [40 nesne, bir uyarı](diagnose-rooms-metal.png) | [40 nesne, bir uyarı](diagnose-rooms-web.png) |
| First Light TS | [5 nesne](diagnose-ts-metal.png) | [5 nesne](diagnose-ts-web.png) |
| İki Oda Rust, First Light Rust | İki Cargo denetimi geçti | İki WASM derleme denetimi geçti |

Bütün uyarılar `WIND_NAME_DEPENDENT`. Bitki modeli yeniden adlandırılırsa rüzgâr hareketi değişebilir. Çift yüzlü, maskeli malzeme tek başına bitkiyi tanımlamıyor.

## Bir kısa tur

Kıyı Nöbeti’nde Çam levhasından sonra kayda döndük. Dalga ve Güneş levhalarına ulaştık, selamı, bitişi ve sıfırlamayı denedik. Bozuk kayıt ve yazma hatasında eski dosya korundu. Bu deneyde etkin süre ve mesafe **yeniden yüklemeden sonraki** bölümü gösterir.

| Hedef | Tur | Etkin süre | Mesafe | Adım olayı |
|---|---:|---:|---:|---:|
| [Metal](route/metal.json) | 1 | 28,80 s | 39,15 m | 48 |
| [WebGPU](route/web.json) | 1 | 32,70 s | 39,16 m | 48 |

[Metal deneyi](../../examples/trail_check.rs) uygulama kaynaklarını ayrı bir ekran dışı oyuncuda çalıştırdı. [Web deneyi](../../scripts/trail/browser.mjs) arşivdeki `Web/shore` oyununu ayrı Chrome oturumunda oynattı. 33 geçici oyun görüntüsü incelendi. Adım sayısı hoparlör çıkışını ölçmüyor. [U05’in on dakikalık doğrulaması](../trail/README.md) ayrı. Arka plan yükü ve güç tüketimi sabitlenmedi. Bu turdan FPS sonucu çıkarmıyoruz. Temiz ikinci Mac ve Finder, M1 ve eşlenmiş UE5 doğrulamaları ertelendi.

## Tekrarlama

```sh
npm run test:preview -- "../Luma Releases/Luma-0.1.0-preview.3-macos-arm64.zip"
node scripts/preview/report.mjs --preview-3
node scripts/trail/report.mjs --quick output/preview-3/route
```

İlk komut yalnızca kendin hazırladığın, güvendiğin yerel arşivle çalıştırılmalı. Sonraki ikisi depodaki kanıtı denetler. [Paketi kendin hazırla](../../roadmap/PROJECTS.md#sürümü-yerelde-hazırlama)

[Özgün modeller ve baskılar](../../assets/interiors/LICENSE.md) · [Kıyı Nöbeti bildirimleri](../../scripts/trail/NOTICE.md) · [Ortamlar ve modeller](../../assets/LICENSE.md) · [Car Concept](../../assets/car/LICENSE.md), Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH. Luma için renk, UV, malzeme ve dokular uyarlandı, logolar kaldırıldı. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
