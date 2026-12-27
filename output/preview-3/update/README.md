# Luma · Geliştirici önizlemesi 3.1

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome 159 · [Önizleme 3](../README.md) · [Kurulum](../../../roadmap/PROJECTS.md#sürümü-yerelde-hazırlama) · [Kullanım ve tuşlar](../../../scripts/preview/files/README.md)

**Plak Odası’nda 18 lambayı ayırt etmek için** sahne ağacına `#L14` yaz. Lambaderi seçip **F2** ile ad ver. Aramayı temizle, **Işık → Gölgeli** ile iki nokta ışığını ve dört spotu bul. Ayrıntılar’da **Gölge üret** anahtarını kapatıp koltuğun altını izle. Değişikliği **⌘Z** ile geri al. [Adlandırma ve yer bekleyen ışıklar](../../studio/outliner/README.md) · [Önce ve sonra](../../local-shadows/index.html)

[![Plak Odası’nda seçili lambader ve ayrılan gölge yüzleri](../../studio/outliner/casting.png)](../../studio/outliner/casting.png)

[Proje merkezi](projects-tr.png) · [Projects](projects-en.png) · [Bahçe Salonu](editor-tr.png) · [Listening Room](editor-en.png)

**What changed in 3.1** · Rename a sample object or light with **F2**. Its original ID and type remain searchable. Choose **Outliner → Lights → Casting** to see the allocated faces. **Waiting** shows active lights that requested more space than the atlas had left. The two room shells now have interior previews. Sample edits stay in a separate file. The read-only MCP tools keep the original IDs. To change the game itself, edit a copy in `Games` or create your own [Two Rooms project](../rooms/README.md).

## Arşiv

| Denetim | Sonuç |
|---|---|
| Yerel paket | `Luma-0.1.0-preview.3.1-macos-arm64` |
| Kaynak | [`e08a68d57765c594687c0b8e8009b2a9bb4799f1`](https://github.com/LeatherFire/custom_game_engine/commit/e08a68d57765c594687c0b8e8009b2a9bb4799f1) |
| ZIP | 642.539.212 bayt |
| SHA-256 | `dd285c0bd1022736ec630c69551e82a5fe243336aff0fa65ac36f7f9f430eea5` |
| İçerik | 3.165 dosya, altı yerel Mac imzası, beş WebGPU oyunu, 40 model önizlemesi |
| Araçlar | Rust 1.93.1, Node 25.9.0, npm 11.12.1, wasm-bindgen 0.2.114 |

[Kabul kaydı](review.json) · [26 görüntünün özeti](screens.json) · [Arşivleri karşılaştır](compare.json)

[Deney](../../../scripts/preview/accept.mjs) ZIP’i boşluk ve Türkçe karakter içeren yeni bir dizine açtı. Geçici kopyada değiştirdiğimiz dosya saptandı. Düzeltip tekrar doğruladık. Editörü LaunchServices üzerinden ayrı bir işlemde başlattık, hazır olduktan sonra yalnız o işlemi kapattık. Editörü ve beş oyunu `codesign` ile denetledik. Altı uygulamanın her birinde `otool -L` ile görünen 17 sistem bağımlılığı önceki sürümle aynı. Yerel imzalar ad hoc. Developer ID ve Apple noter onayı yok.

## Oyun kaynakları ve çıktılar

İki ZIP’in SHA-256 değerlerini yanlarındaki kayıtlarla doğruladık. [Karşılaştırma](../../../scripts/preview/compare.mjs) arşivlerdeki `SHA256SUMS` kayıtlarını aynı göreli yollar üzerinden eşleştirir. Tablo dört dosya grubunu kapsar. `Engine` dizini ile kökteki sürüm ve kılavuz dosyaları ayrı.

| İçerik | Birebir aynı | Değişen | Eklenen veya kaldırılan |
|---|---:|---:|---:|
| Games | 191 | 0 | 0 |
| Mac oyuncuları | 200 | 2 | 0 |
| Web | 201 | 3 | 0 |
| Mac editörü | 170 | 1 | 0 |

- İlk Işık ve İki Oda’nın Rust sürümlerinde iki Mac çalıştırılabilir dosyası ve iki WASM modülünün baytları farklı. Her WASM’ın 341 içe ve 79 dışa aktarımının adı, türü ve sırası önceki karşılığıyla eşleşiyor. Bu ölçüm işlev gövdelerini karşılaştırmaz. Tekrarlanabilir ikili derleme sonucu çıkarmıyoruz.
- `Web/index.html` sürüm etiketini ve kaynak bağlantılarını değiştirdi. Editörün çalıştırılabilir dosyası yeni arayüzü ve model kartlarını içeriyor. TS oyunlarının JS ve WASM dosyaları eşleşti.

## İki hedefte beş oyun

| WebGPU | Başlangıç | İkinci görünüm | Mac gerçek | MetalFX gerçek + ara | Sunum isteği | Kaynaktan gerçek |
|---|---|---|---:|---:|---:|---:|
| Kıyı Nöbeti | [Başlangıç](shore-start.png) | [İskele](shore-move.png) | 24 | 24 + 21 | 45 | 24 |
| İki Oda TS | [Başlangıç](rooms-start.png) | [Plak Odası](rooms-move.png) | 24 | 24 + 21 | 45 | 24 |
| İki Oda Rust | [Başlangıç](roomsRust-start.png) | [Plak Odası](roomsRust-move.png) | 24 | 24 + 21 | 45 | 24 |
| First Light TS | [Başlangıç](ts-start.png) | [Küre](ts-move.png) | 24 | 24 + 22 | 46 | 24 |
| First Light Rust | [Başlangıç](rust-start.png) | [Küre](rust-move.png) | 24 | 24 + 22 | 46 | 24 |

Her satırdaki MetalFX denemesi ayrı bir çalıştırmadır. Üretilen ara kareler oyun saatini ilerletmez. Sunum isteği sayısı gerçek ekranda ölçülen FPS’i vermez. Kıyı Nöbeti arka plandan açıldığında da 24 kare tamamladı. [H14 ekran ölçümü](../../metalfx/README.md)

[Web menüsü · Türkçe](gallery-tr-1440.png) · [English](gallery-en-1440.png) · [900](gallery-en-900.png), [390](gallery-tr-390.png) ve [320](gallery-en-320.png) piksel · [WebGPU eksikken](no-gpu.png) beş oyun düğmesi kapalı.

### İki Oda’da pencere boyutu değişirken

| Sıra | TypeScript | Rust |
|---|---|---|
| 320 × 640, altı düğme tek sütun | [Türkçe](resize/rooms-column.png) | [Türkçe](resize/roomsRust-column.png) |
| 390 × 844, iki sütuna geçip odayı değiştir | [İngilizce](resize/rooms-portrait.png) | [İngilizce](resize/roomsRust-portrait.png) |
| 844 × 390, gölgeyi değiştir | [Açık](resize/rooms-shadows.png) · [Kapalı](resize/rooms-plain.png) | [Açık](resize/roomsRust-shadows.png) · [Kapalı](resize/roomsRust-plain.png) |
| 640 × 360, Esc ve fare | [Gizli](resize/rooms-hidden.png) · [Geri geldi](resize/rooms-restored.png) | [Gizli](resize/roomsRust-hidden.png) · [Geri geldi](resize/roomsRust-restored.png) |
| 320 × 640, aynı düğmeyle salona dön | [Dönüş](resize/rooms-return.png) | [Dönüş](resize/roomsRust-return.png) |

[Deney](../../../scripts/preview/resize.mjs) iki oyunu da sayfayı yenilemeden dört boyuttan geçirdi. [14 görüntüde](resize/resize.json) çizim yüzeyi pencere boyutuyla eşleşti. Sayfa taşmadı. 844 × 390 görüntüde menünün sağında, x ≥ 330 bölgesindeki ortalama RGB değeri gölgeyi kapatınca TS’de 42,772’den 45,110’a, Rust’ta 42,832’den 45,189’a çıktı. Bunlar canlı Chrome kareleri. Masaüstünde fare ve klavye kullandık. Telefon donanımı ve dokunma denenmedi.

## Proje tanıları

[Proje merkezi](../../project-center/README.md) ile aynı araçları kullanarak yedi dış proje oluşturduk. İlk Işık, Fener Rotası ve İki Oda için TS ve Rust, Kıyı Nöbeti için TS. İki Oda’nın her ikisinde de 29 model var. [AI03](../../../scripts/mcp/README.md) arşivdeki beş oyunun on AI02 raporunu ayrı ayrı okudu.

| Tanı | Metal | WebGPU |
|---|---|---|
| İki Oda TS | [40 nesne, 1 uyarı](diagnose-rooms-metal.png) | [40 nesne, 1 uyarı](diagnose-rooms-web.png) |
| Kıyı Nöbeti | [831 nesne, 4 uyarı](diagnose-shore-metal.png) | [831 nesne, 4 uyarı](diagnose-shore-web.png) |
| First Light TS | [5 nesne](diagnose-ts-metal.png) | [5 nesne](diagnose-ts-web.png) |
| İki Oda Rust ve First Light Rust | İki Cargo denetimi | İki WASM derleme denetimi |

Altı TS karesinde nesne sayısı ve PNG özeti AI02 ile MCP arasında aynı. Rust’ın dört tanısı yalnız derlemeyi sınadı. Rust görüntüleri çalışan oyunlardan geldi. Uyarıların tümü `WIND_NAME_DEPENDENT`. Bitkinin rüzgâra verdiği tepki dosya adından etkilenebilir. Editörde **F2** ile ad vermek dosyayı yeniden adlandırmaz.

### Aynı adımdaki görüntüler

[RGB ölçümü](rgb.json) için [karşılaştırma betiği](../../../scripts/preview/frames.mjs) 768 × 512 pikseldeki üç renk kanalının mutlak farkını alır. İlk iki sütun aynı hedefte 3 ile 3.1’i, son sütun yalnız 3.1’in iki hedefini karşılaştırır. Her hücrede **ortalama / en yüksek kanal farkı** var. Ölçek 0–255. Canlı hareket görüntüleri farklı anlarda alındığından bu kıyasın dışındadır.

| TS oyunu | Metal sürümleri | WebGPU sürümleri | Metal ile WebGPU |
|---|---:|---:|---:|
| İki Oda | 0,007502 / 15 | 0,001537 / 7 | 0,025460 / 7 |
| Kıyı Nöbeti | 0,000001 / 1 | 0,000008 / 1 | 0,016026 / 3 |
| First Light | 0 / 0 | 0 / 0 | 0,017348 / 2 |

İki Oda’da Metal sürümleri karşılaştırıldığında en az bir kanalda 3’ü aşan 134 piksel vardı. Aynı oyun kaynaklarıyla alınan bu iki karede küçük farklar var. [Gölgeleri ayrı incele](../../local-shadows/README.md) · [Aynı adımda Rust ve TypeScript](../rooms/README.md)

## Kıyı Nöbeti

Çam işaretinde kayıt aldıktan sonra oyunu yeniden yükledik. Dalga ve Güneş işaretlerine, ardından nöbetçiye ulaştık. Bitiş ve sıfırlama denendi. Bozuk kayıt ve yazma hatasında önceki verinin korunduğunu denetledik. İki turdan 33 geçici oyun görüntüsünü inceledik. Bu tablodaki süre, yol ve adımlar yükleme sonrasındaki bölüme aittir.

| Hedef | Etkin süre | Mesafe | Adım olayı | Kare |
|---|---:|---:|---:|---:|
| [Metal](route/metal.json) | 27,91 s | 39,08 m | 48 | 1086 |
| [WebGPU](route/web.json) | 31,12 s | 39,05 m | 48 | 1507 |

Mac deneyi uygulama kaynaklarını ayrı Metal oyuncusunda, WebGPU deneyi arşivdeki dağıtımı ayrı bir Chrome oturumunda çalıştırır. Bu bir kısa tur. [On dakikalık U05 testi](../../trail/README.md) ayrı. Ses olayları fiziksel hoparlör çıkışını ölçmez. Yük değişkendi. Temiz ikinci Mac ve Finder, M1 MacBook ve eşlenmiş UE5 karesi hâlâ ertelendi.

## Tekrarlama

Motor deposunun kökünde, yalnız güvendiğin yerel arşivlerle çalıştır. İlk komut yeni bir geçici klasör kullanır. İkincisi iki ZIP’i çalıştırmadan karşılaştırır. Üçüncüsü açılmış paketin web oyunlarını ayrı Chrome oturumunda sınar. Sonuncusu iki sürümün tanı karelerini karşılaştırır. Yeni ölçüm için Chrome, Playwright CLI ve FFmpeg gerekir.

```sh
base="../Luma Releases/Luma-0.1.0-preview.3"
app="${base}.1-macos-arm64"
npm run test:preview -- "$app.zip"
node scripts/preview/compare.mjs "${base}-macos-arm64.zip" "$app.zip"
node scripts/preview/resize.mjs "$app"
node scripts/preview/frames.mjs output/preview-3 output/preview-3/update
```

Kayıtlı kanıtı denetlemek için Git LFS görüntüleriyle birlikte şunları çalıştır.

```sh
node scripts/preview/report.mjs --preview-3-1
node scripts/trail/report.mjs --quick output/preview-3/update/route
node scripts/preview/compare.mjs --check
node scripts/preview/resize.mjs --check
```

[İç mekânlar ve baskılar](../../../assets/interiors/LICENSE.md) · [Örnek varlıklar](../../../assets/LICENSE.md) · [Kıyı Nöbeti](../../../scripts/trail/NOTICE.md) · [Car Concept](../../../assets/car/LICENSE.md), Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH. Renk, UV, malzeme ve doku düzenlendi, logolar kaldırıldı. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
