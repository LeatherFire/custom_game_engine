# UI02-C · Fener Rotası

20 Aralık 2026 · [T1 ve P1 kararı](../../roadmap/UI.md#ui02--oyun-içi-menü-ve-göstergeler) · [TS](../../scripts/ui/demo.ts) · [Rust](../../scripts/ui/demo.rs) · [Bağımsız projeler](../../roadmap/PROJECTS.md)

İki bağımsız oyun aynı menüyü, ayarları ve ilerleme çubuğunu kullanıyor. Örnek sahne listesi değişmedi. Motor dizininden başla. İkinci bir oyun için yeni klasör ve `--lang rust` seç.

```sh
npm run ui:demo -- "../Fener Rotası" --lang ts
cd "../Fener Rotası"
node luma.mjs run
```

Tab ve Shift+Tab ile gezin, Enter veya Boşluk ile seç. Açık temayı ve hızı değiştir. Listeden bir rota seç. WASD ile bakır küreyi sürüp üç altın küpü topla. Escape ile ayarlardan dön veya duraklat. Web için `node luma.mjs run --platform web`, dağıtım için `node luma.mjs package` kullan.

![Chrome’da bir küp toplandıktan sonra sayaç ve ilerleme çubuğu](ts-web-play.png)

## Aynı oyunda iki dil ve iki hedef

| Oyuncu | Başlangıç | Tema ve hız | Oyun | Yerleşim | Kayıt |
|---|---|---|---|---|---|
| TypeScript · Metal | [Menü](ts-metal-menu.png) | [Ayarlar](ts-metal-options.png) | [Puan](ts-metal-play.png) | [1,5×](ts-metal-zoom150.png) · [2×](ts-metal-zoom200.png) | [Komutlar](ts-metal.json) |
| Rust · Metal | [Menü](rust-metal-menu.png) | [Ayarlar](rust-metal-options.png) | [Puan](rust-metal-play.png) | [1,5×](rust-metal-zoom150.png) · [2×](rust-metal-zoom200.png) | [Durum](rust-metal.json) |
| TypeScript · WebGPU | [Menü](ts-web-menu.png) | [Ayarlar](ts-web-options.png) · [Liste sonu](ts-web-list.png) | [Puan](ts-web-play.png) | [320 × 580](ts-web-narrow.png) | [Giriş](ts-web.json) |
| Rust · WebGPU | [Menü](rust-web-menu.png) | [Ayarlar](rust-web-options.png) · [Liste sonu](rust-web-list.png) | [Puan](rust-web-play.png) | [320 × 580](rust-web-narrow.png) | [Giriş](rust-web.json) |

- M3 Pro, macOS 26.6, Chrome 159, Quality. [İki Mac uygulaması](mac.tsv) kaynak klasöründen ayrı bir çalışma dizininde yerel imza denetiminden geçti ve 24’er kare çizdi. [Metal deneyi](../../examples/ui_check.rs) JavaScriptCore ve Rust oyunlarına aynı girdileri iletti. 960 × 600 GPU hedefinden okunan beşer görüntüde bileşenlerin envanteri iki dilde aynıydı. Fiziksel tuş ve Finder deneyi yapılmadı.
- [Chrome deneyi](../../scripts/ui/browser.mjs) dağıtılan oyunculara gerçek tarayıcı olayları gönderdi. İki dilde de mola sırası açık → kapalı → açık → kapalı → açık. Menüden sahneye tıklama geçmedi. Açılır pencere açıkken arkasındaki Başla düğmesine basmak oyunu başlatmadı. Kaydırma sonunda Yıldız göründü. Ayarlar kapanınca Metal’de odak Ayarlar düğmesine döndü. Daraltılan pencerede iki sütun tek sütuna indi.
- [Birleşik Metal ve CoreAudio deneyinde](../../src/play/paused.rs) hareket eden gövde, iskelet klibi, kamera, saat ve oyun güncellemeleri 12 adım boyunca durdu. Ses çıkışı sessizdi. [Etkin kaynaklar](pause.txt) 2 → 0 → 0 → 2 oldu. Pencere görünürlüğünü geri getirmek menüyü geçersiz kılmadı. Devamda saat tek adım ilerledi. [Web görünürlük testleri](../../scripts/projects/web.test.mjs) sekme olaylarını ve WASM çağrılarını taklit ediyor. Tarayıcıdan fiziksel ses ölçülmedi.
- [Sıcak yenilemede](../../scripts/projects/hot.mjs) tür hatası ve menüyü kaldırıp hata veren aday reddedildi. Chrome’da önceki düğme Enter ile çalıştı. Sonraki başarılı aday bu düğmenin yazdığı durumu okudu. [İki oyuncunun günlüğü](hot.json). Tek karede aynı katmana gelen ardışık basışlar sırayla işlenir. Üst pencere değişirse eski katmandaki bekleyen eylemler atılır.
- [Metal tanısı](diagnostics/metal/attempt-1.json) ve [web tanısı](diagnostics/web/attempt-1.json) açılışta 7 görünür öğe ve `play` odağı kaydetti. [Metal PNG](diagnostics/metal/frame-1.png) ve [WebGPU PNG](diagnostics/web/frame-1.png) o denemeye bağlı. TS tanısı rol, değer, kırpılmış sınır, tema, ölçek ve duraklama durumunu verir. Rust proje tanısı derleme düzeyinde kalır.

## Saydam kenarlar

Aynı 960 × 600 ayarlar ekranını inceledik. [Önceki WebGPU karışımında](before-srgb.png) pencerelerin arkasındaki iskele ve yazılar [Metal’e](ts-metal-options.png) göre belirgin koyulaşıyordu. [Düzeltilmiş WebGPU karesi](ts-web-options.png) sRGB görünümü kullanır. Bütün RGB kanallarındaki mutlak farkların ortalaması 0–255 ölçeğinde 22,680’den 0,332’ye indi. Her iki karşılaştırmada da referans aynı Metal PNG. Tarayıcıdaki çizim sayısı ve 3B zamansal geçmiş tam eşlenmedi. Uzak turkuaz zeminde taneciklenme görülebiliyor. 2× göstergesi 960 × 600 fiziksel pikselde oyun alanının önemli bölümünü kaplıyor. Arayüz 3B hedeflerin konumunu kendiliğinden hesaba katmıyor.

## Süreler

Aynı kamera, zemin, küp ve küre. 960 × 600, editör kapalı, adaptör bağlı. Güç ve arka plan yükü sabitlenmedi. Her satırda 8 ısınma sonrası 24 örneğin ortancası. 100 kutulu liste, değişen satırda sayaç güncellemesi ve kaydırma var. Birimler ms.

| Ekran | Metal UI CPU | Metal UI GPU | Metal kare ve bekleme | Web kare CPU | Web UI zaman damgası aralığı | Web kare ve bekleme | TS bayt/kare |
|---|---:|---:|---:|---:|---:|---:|---:|
| Arayüzsüz | 0,0003 | — | 5,10 | 0,30 | — | 8,70 | 0 |
| Gizli | 0,0005 | — | 5,10 | 0,70 | — | 8,20 | 0 |
| Sabit | 0,106 | 0,019 | 5,17 | 0,75 | 4,260 | 7,25 | 0 |
| Değişen | 1,833 | 0,021 | 7,42 | 1,25 | 3,965 | 6,60 | 284 |

[Metal](cost.tsv) için [ölçüm](../../src/ui/measure.rs) önce 3B kareyi bekler, ardından yalnız UI geçişini ölçer. CPU süresine UI komutu üretimi girmez. Aynı renk dokusunda gizli arayüz 0 piksel değiştirdi. Sabit panel 199.486 piksel değiştirdi. [WebGPU](web-cost.tsv) için [sınama sayfası](../../scripts/ui/cost.mjs) tam karedeki UI geçişine zaman damgası ekler. Tarayıcı kuyruğundaki diğer işlerin etkisi ayrıştırılmadı. Web CPU değeri bütün kareyi kapsar. İki hedefin sayaçları doğrudan kıyaslanamaz. Bu örneklerden FPS veya hız kazancı çıkarmıyoruz.

TS’de Fener Rotası’nın ilk sahne ve ekran paketi 8.892 bayt. Duraklatılmış sonraki 12 kare boş. Web’de 100 kutulu liste kurulduktan sonra sabit karelerde 0 bayt, yalnız sayaç metni değiştiğinde 284 bayt gitti. Kaydırma oyuncuda işlenir. Rust’ta TS aktarımı yok.

### UI02 öncesi ve sonrası

[Önce](baseline/before-1.png) ve [sonra](baseline/after-1.png) aynı sahne, arayüzsüz, aynı 40 adım. [Dört koşunun](baseline/frames.tsv) son 24 kare ortancaları sırasıyla 9,46 / 7,93 / 5,11 / 11,29 ms. [Tam RGB eşitliği](baseline/rgb.tsv) sağlanmadı. İlk `fc68b3a` koşusuna göre iki yeni koşuda da 576.000 pikselden birinde bir kanalda bir basamak fark var. Eski sürümün tekrarında 88 piksel, en fazla bir basamak fark var. [Betik](../../scripts/ui/baseline.sh) tam eşitlik dışındaki durumda 1 döner. İlk ve son koşu farkı nedeniyle hızlanma iddiası yok.

### Paket maliyeti

[J01 sürümünde](../projects/packages.json) ve [yeni motorla](j01-packages.json) aynı iki örneğin tüm dosya boyutlarının toplamı. [Ham baytlar](package-size.tsv) sıkıştırılmamış dosyalara ait.

| Arayüz kullanmayan oyun | Mac artışı | Web artışı |
|---|---:|---:|
| Işık İskelesi · TS | 2.688.870 bayt | 2.571.384 bayt |
| Gümüş Ada · Rust | 2.581.856 bayt | 2.565.744 bayt |

[Fener Rotası ikilileri](packages.json) yeni bağımlılıklar ve [yazı tipi bildirimleriyle](../../licenses/ui/THIRD-PARTY.txt) paketlendi. Editör, tanı ve ölçüm özellikleri dağıtıma eklenmedi. [Fener](../../assets/LICENSE.md#lantern) Microsoft ve sbtron, CC0. VoiceOver, kumanda, gerçek M1 ve eşlenmiş UE5 karşılaştırması bu deneyde yok. J01’in temiz Mac koşulu açık.

26 Aralık 2026 · N03-B ve U05-B ile TypeScript kataloğu değişti. Fener Rotası’nın kayıtlı proje kimliğiyle Metal ve WebGPU tanılarını yeniden aldık. İki hedefte de menüde 7 öğe var ve odak Başla düğmesinde. Yukarıdaki görüntüler, paket boyutları ve süreler ilk deneyden.

27 Aralık 2026 · L09’daki isteğe bağlı gölge alanıyla aynı oyun kimliğini yeniden denedik. `npm run test:ui -- --diagnostics-only` iki hedef için geçici bir klasörde yeni tanı ve görüntü üretiyor. Ekranlarda Başla seçili. İlk dağıtım ve maliyet arşivi korundu.

### U05 ile yeniden deneme

[Mac açılışları](u05/mac.tsv) · [İkili dosyalar](u05/packages.json) · [Metal süreleri](u05/cost.tsv) · [WebGPU süreleri](u05/web-cost.tsv)

İlk açılışta TS test penceresi örtüldü. Metal başladıktan sonra uygulama olay bekledi ve 120 saniye içinde 24 kareyi tamamlayamadı. Bu deneme başarısız sayıldı. [Oyuncu](../../src/game_native.rs) yalnızca `--smoke` ile başlatıldığında ve yüzey boyutları pozitifse örtülü pencereye de gerçek kare gönderir. Normal oyunda örtülü pencere hâlâ duraklar. Yeniden derlenen TS ve Rust paketleri 24’er kareyi tamamladı. Dört dağıtım, yirmi ekran, iki AI02 kaydı, 192 süre örneği ve duraklatma sırasında ses durumu sınandı.

[Arka planda başlatma deneyi](../../scripts/projects/background.mjs) aynı uygulamaları macOS LaunchServices ile gizli açmayı ister. Yalnız kendi oluşturduğun paketlerde `node scripts/projects/background.mjs "Fener Rotası.app"` çalıştır. [Çıktı](u05/background.json) yalnız Metal ve tamamlanan sunum sayısını doğrular. Bu yöntem Finder veya temiz cihaz testi değildir.

## Tekrarlama

```sh
npm test
npm run test:diagnostics
npm run test:projects
npm run test:ui
node scripts/ui/report.mjs
/bin/bash scripts/ui/baseline.sh .tools/yeni-ui02-karsilastirma
```

[UI deneyi](../../scripts/ui/verify.mjs) geçici iki bağımsız oyun üretir. GPU ve derleme işleri sırayla çalışır. Sonuçlar otomatik olarak depoya kopyalanmaz. [Arşiv denetimi](../../scripts/ui/report.mjs) SHA-256 özetlerini, odağı, puanı, UI sınırlarını ve ölçüm sayısını donanım açmadan doğrular. Önceki sürüm, renk karşılaştırması, ses günlüğü ve J01 paketleri ayrı kayıtlardır.
