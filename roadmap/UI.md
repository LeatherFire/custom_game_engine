# Luma arayüzleri

[UI02 · Oyuncu arayüzü](#ui02--oyun-içi-menü-ve-göstergeler) · [UI01 · Native masaüstü editörü](#ui01--native-masaüstü-editörü)

## UI01 · Native masaüstü editörü

**14 Aralık 2026 · UI01 · egui onaylandı ve ilk Mac paneli teslim edildi**

[Çalışan panel ve ölçümler](../output/editor.md) · [İş ağacı](index.html#UI01) · [Kabul ölçütleri](../ROADMAP.md) · [Bağımlılık sonuçları](ui-native.tsv)

Editör yalnızca masaüstünde çalışacak. İlk hedef macOS ve Metal. WebGPU ve WASM ile aynı TypeScript oyununu tarayıcıda çalıştırma hedefi sürüyor. Web sürümüne veya oyuncuya dağıtılan Mac oyununa editör araçları eklenmeyecek. Oyun içi menüler ve göstergeler ayrı bir tasarım kararı.

**Karar A, egui.** Kamera, rüzgâr, sis, bulutlar ve FPS denetimleri Luma’nın mevcut Metal penceresine Rust ile çiziliyor. WebView gerekmiyor. Düğmeleri egui çizer. Apple’ın standart denetimlerini kullanmak istersek B daha uygun.

## Üç seçenek

| Seçenek | İlk panelde kazancımız | Tam editörde dikkat edeceğimiz konu |
|---|---|---|
| **A · Rust ve [egui](https://docs.rs/egui/0.32.3/egui/)** | Mevcut pencere, olay döngüsü ve GPU aygıtı korunur. Renkleri, yazı düzenini ve kontrolleri Luma’ya göre tasarlayabiliriz. | Sürüklenebilir sekmeler için [egui_dock](https://docs.rs/egui_dock/0.17.0/egui_dock/) gibi bir çözüm ayrıca değerlendirilebilir. Birden çok gerçek işletim sistemi penceresi, metin girişi ve erişilebilirlik ayrı testler ister. |
| **B · Apple [AppKit](https://developer.apple.com/documentation/appkit/nspanel)** | Mac’in kendi kontrollerini [objc2](https://docs.rs/objc2-app-kit/latest/objc2_app_kit/) ile Rust’tan çağırabiliriz. İlk panel için ayrı bir araç penceresi mümkün. | Ana iş parçacığı, pencere ömrü ve olay iletimi bize ait. [SwiftUI](https://developer.apple.com/documentation/swiftui/appkit-integration) eklenirse Rust ile Swift arasında bir bağlantı gerekir. Başka bir masaüstü sistemine geçişte arayüz ayrıca ele alınır. |
| **C · [Qt Widgets](https://doc.qt.io/qt-6/qdockwidget.html)** | Panelleri kenara sabitleme, ayırma ve taşıma hazır. | Tam editörün ilk aşamadan çok sayıda ayrılabilir pencereye ihtiyacı olursa güçlü aday. Qt ve Rust bağlantısı, Metal görünümünün pencereye yerleştirilmesi, paketleme ve [modül lisansları](https://doc.qt.io/qt-6/licensing.html) için ek çalışma gerekir. |

[GPUI](https://www.gpui.rs/) kendi pencere ve GPU çizim sistemini sunuyor. Luma’nın mevcut 3B görünümünü ona bağlamak için ek bir entegrasyon denemesi gerekir. [Iced 0.14’ün wgpu çizicisi](https://docs.rs/crate/iced_wgpu/0.14.0) wgpu 27 istiyor. Sıfırdan arayüz sistemi yazmak metin yerleşimi, odak, klavye, ölçekleme ve erişilebilirlik işlerini de üstlenmek anlamına gelir. İlk panel için bunları önermiyorum.

## Neden bu egui sürümü?

[egui 0.32.3](https://docs.rs/egui/0.32.3/egui/) ve [egui-winit 0.32.3](https://docs.rs/crate/egui-winit/0.32.3/source/Cargo.toml) ile [egui_wgpu_backend 0.35.0](https://docs.rs/crate/egui_wgpu_backend/0.35.0) mevcut winit 0.30.13 ve wgpu 26.0.1 ile eşleşiyor. Resmî [egui-wgpu 0.32.3](https://raw.githubusercontent.com/emilk/egui/0.32.3/Cargo.toml) wgpu 25, [0.33.3](https://docs.rs/crate/egui-wgpu/0.33.3) wgpu 27 istiyor. Farklı sürümlerin GPU aygıtı ve doku türleri doğrudan paylaşılamıyor.

Seçimin en önemli riski, eski bir egui sürümüne ve [topluluk çizicisine](https://github.com/hasenbanck/egui_wgpu_backend) bağımlılık. Çiziciye özgü kodu küçük bir modülde tutalım. Çekirdeğin wgpu sürümü ileride değişirse resmî bağlantıyı tekrar değerlendirelim. Bu karar yeni bir wgpu sürümüne geçişi kapsamıyor.

## Onay öncesindeki uyumluluk deneyi

Rust 1.93.1 ile Apple Silicon’da `32093af` kaynaklarını ayrı klasörlere kopyaladım. Her adayın bağımlılıklarını yalnızca macOS hedefinde, varsayılan olarak kapalı bir `editor` özelliğine bağladım. [Sonuç dosyası](ui-native.tsv) her hedefte eklenen paket ve sürümleri, özelliği değişen paketleri ve wgpu sürümlerini gösteriyor.

| Deneme | Mac editörü | Mac oyunu | WASM oyunu | Mac editöründe wgpu |
|---|---:|---:|---:|---|
| Mevcut proje | — | 113 | 84 | — |
| A · egui ve topluluk çizicisi | 127 | 113 | 84 | 26.0.1 |
| B · AppKit bağları | 113 | 113 | 84 | 26.0.1 |
| Resmî egui-wgpu 0.33.3 | 137 | 113 | 84 | 26.0.1 ve 27.0.1 |

Her sütunda Luma hariç benzersiz paket ve sürüm çiftleri sayıldı. `cargo tree --offline --edges normal,build --prefix none --format '{p}|{f}'` her iki hedefte normal ve `--features editor` seçeneğiyle çalıştırıldı. Mac oyununda ve web’de mevcut bağımlılıklar ile etkin özellikler aynı kaldı. Web’de özellik yanlışlıkla açılsa bile hiçbir editör paketi görünmedi. Bu sayılar FPS veya uygulama boyutunu ölçmez.

- A ve resmî çizici denemelerinde egui-winit varsayılan özellikleri kapalıydı. Gerçek sistem panosu ve VoiceOver desteği ayrıca sınanmalı. [AccessKit](https://docs.rs/egui/0.32.3/egui/#feature-flags) için entegrasyon gerekiyor. Editör paketinde [egui ve yazı tipi lisanslarını](https://github.com/emilk/egui/blob/0.32.3/crates/epaint_default_fonts/Cargo.toml) ve çizicinin lisans bildirimlerini [birlikte taşıyoruz](../scripts/mac/Editor-Licenses.txt).
- B denemesinde winit üzerinden zaten gelen objc2 0.5.3, objc2-app-kit ve objc2-foundation 0.2.2 kullanıldı. Panel, düğme, kaydırıcı, menü, metin alanı ve yerleşim özellikleri açıldı. İki paketin etkin özellikleri değişti. SwiftUI denenmedi.
- A ve B için `cargo check --locked --offline --release --bin luma-engine --features editor` geçti. Var olan motor ve aday bağımlılıklar kontrol edildi. Bu ön deneme yalnızca bağımlılık uyumunu kapsıyordu. Qt için belge incelemesi yapıldı.

[Önceki ortak UI deneyi](ui-dependencies.tsv) geçmiş karşılaştırma verisidir. Oradaki web paket sayıları eski varsayıma aittir.

## UI01 sırasındaki plan · 14 Aralık 2026

1. **UI01** · [Sahne paneli](../src/editor/panel.rs) ve [ölçümleri](../output/editor.md) hazır. `npm run editor:app` komutu masaüstü paketini oluşturur.
2. **W01 → W02** · Göl ve kıyı için yansıma, kırılma, sığlık ve dalga seçeneklerini birlikte seç. Ardından nehir, deniz ve okyanus aşamaları var.
3. **UI02 ve UI03** · Oyun içi menüler ilk oynanabilir örnekten önce ele alınacak. Native editörde nesne seçme, taşıma, geri alma ve kaydetme arazi aşamasında planlanacak.

## UI02 · Oyun içi menü ve göstergeler

20 Aralık 2026 · **C kapsamı onaylandı.** Yerleşim teknolojisi ve oyun API’si için karar bekleniyor. [J01-B](PROJECTS.md) · [Plan](../ROADMAP.md)

U05 gezintisinde oyuncunun oyuna başlaması, duraklatması ve etkileşim ipucunu okuyabilmesi gerekecek. UI01 editör arayüzü masaüstünde kalır. Bu karar yalnız oyuncunun gördüğü arayüzle ilgilidir.

| Seçim | İlk kapsam | Bedeli |
|---|---|---|
| A · Sabit göstergeler | Başlık, sayı, kısa görev metni ve nişangâh | Menü, klavye odağı ve düğmeler ayrıca gerekir. |
| B · Küçük ortak oyun arayüzü | Aynı sahnede başlat, duraklat, devam et düğmeleri ile metin ve sayaç. TS ve Rust oyunları Metal ve WebGPU’da aynı davranışı alır. | Metin yerleşimi, giriş odağı ve oyun koduyla bağlantı çözülmeli. |
| **C · Genel arayüz sistemi** | Esnek yerleşim, tema, liste, denetim takımı, genişletilebilir bileşenler | İlk gezinti öncesi kapsam ve doğrulama maliyeti büyür. |

**Kullanıcı C’yi seçti.** Bir geliştirici oyun klasöründe bir ayar satırı tanımlayabilmeli, bunu kaydırılabilen farklı listelerde kullanabilmeli ve tüm menünün temasını tek yerden değiştirebilmeli. Aynı araçlarla başlatma, duraklatma, devam etme, açılır pencere, sayaç ve durum çubuğu oluşturulabilmeli. [J06](PROJECTS.md) masaüstü proje yöneticisi olarak ayrı kalıyor.

### Yerleşim ve çizim kararı

| Seçim | Nasıl çalışır? | Bedeli |
|---|---|---|
| **T1 · Taffy ve egui** | Taffy 0.12.2 satır, sütun, sarma ve ızgaranın sınırlarını hesaplar. egui 0.32.3 ölçülen alanda metin ve denetimleri hazırlar. Mevcut egui_wgpu_backend 0.35.0 çizer. | Yeni bir yerleşim bağımlılığı gelir. Metnin ölçümü, satır kırılması ve kırpma iki aşamada uyuşmalı. |
| T2 · Yalnız egui ve mevcut çizicisi | egui yerleşimini, ızgarasını ve kaydırma alanlarını kullan. Karmaşık düzen kurallarını Luma’da tamamla. | Daha az bağımlılık. İç içe göreli boyutlar, sarma ve farklı enlerde hizalama için daha çok özel kod. |

**T1 önerisi.** Esnek ekranları oyuna özel koordinatlarla kurma ihtiyacını azaltır. Her iki seçenekte de mevcut wgpu 26 korunur. Tam çözünürlükteki son 3B renk üzerine, pozlama ve zamansal işlemlerden sonra çiz. Ortak oyun kodunda ayrı bir arayüz bağlamı kullan. UI01 panelini, önizlemelerini veya editör özelliğini oyuncuya ekleme. İlk Türkçe deney için Ubuntu Light ve sayısal alanlarda Hack öneriliyor. [Sürüm, lisans ve başlangıç ölçümleri](TECH-WATCH.md#ui02--oyuncu-arayüzü).

### Oyun API’si kararı

| Seçim | Oyun kodu | Bedeli |
|---|---|---|
| **P1 · Kalıcı bileşenler** | TS için `scene.ui`, Rust için `Commands::ui` ile sabit kimlikli bir ekran tanımla. Sayaç değişince yalnız değerini ilet. Düğme ve seçim eylemlerini kimlikleriyle topluca al. | Kimlik çakışması, silme, sıralama ve sıcak yenilemede odak kurallarını açıkça tanımlamak gerekir. |
| P2 · Her karede tanımlama | O an görülen menüyü oyun işlevi her karede tekrar tarif eder. | Küçük ekranlar kısa yazılır. Büyük listelerde tekrar hazırlanan veri ve dil geçişi maliyeti ölçülmeli. |

**P1 önerisi.** Ortak denetimleri birleştirerek oyun içinde yeni bileşenler üret. Oyun kodu egui veya Taffy türlerine bağlı kalmasın. [Tek TS paketinde](../src/game/wire.rs) yalnız değişiklikleri taşı. [Girdi](../src/input.rs) içinde arayüz eylemlerini oyun güncellemesinden önce işle. Duraklatılmış oyunda menü çalışmaya devam etsin. Bu adlar API taslağıdır. Uygulama için T ve P kararları bekleniyor.

### Kabul deneyi

1. [J01](../output/projects/README.md) ile motor dışında TS ve Rust oyunları oluştur. Aynı oyun bileşenini iki ekranda kullan. Tema, kaydırılabilir liste, düğme, seçim kutusu ve kaydırıcıyı değiştir. Başlık, sayaç ve durum çubuğunu oyun verisine bağla. Motorun örnek listesine dokunma.
2. Metal ve WebGPU’da dar, geniş ve yeniden boyutlandırılan pencereleri, 1×, 1,5× ve 2× ölçeği karşılaştır. Türkçe metin, saydam kenarlar, kırpma ve tıklama alanlarını gerçek yüzeyde incele. Klavye ile gezinme ve görünür odak sınansın. Ekran okuyucu desteği ancak ayrıca doğrulanırsa raporlansın.
3. Menü tıklamasının [nesne seçimine](../output/picking/README.md) gitmediğini göster. Açılır pencerede odağı içeride tut, kapanınca önceki öğeye döndür. Escape, sürükleme, tekerlek, basılı WASD ve pencere odağı kaybını [eski giriş deneyleriyle](../output/input/README.md) birlikte sına.
4. Duraklatmada oyun güncellemesi, saat, fizik, animasyon ve kamera ilerlemesin. Sesin duraklatma ve sekme görünürlüğü kurallarını birlikte dene. Devam ederken basılı tuş veya birikmiş zaman sıçraması olmasın.
5. [AI02](DIAGNOSTICS.md) TS tanısında görünür öğe kimliğini, rolünü, sınırlarını ve odağı doğru kareye bağla. Hatalı sıcak yenilemede son sağlam arayüz korunsun. Rust tanısının mevcut derleme sınırını ayrıca belirt.
6. Aynı kamera ve kalitede arayüzsüz sürümü, gizli, sabit ve değişen ekranları karşılaştır. Görüntü, CPU/GPU süresi, kare başına iletilen baytlar ve dağıtım boyutunu hedef başına kaydet. [Paketleyicide](../scripts/projects/build.mjs) sadece onaylanan oyuncu bağımlılıklarını ve [lisanslarını](../scripts/projects/notices.mjs) taşı. Editör ve tanı özelliklerini dağıtımdan ayrı tut.
