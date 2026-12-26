# UI04 · Luma Editor

20 Aralık 2026 · Apple M3 Pro · macOS · Metal · Quality · [Kullanım](../../GUIDE.tr.md#luma-editor) · [Teknik karar](../../roadmap/UI.md) · [Mimari](../../ARCHITECTURE.md#native-sahne-paneli)

Bu kayıt UI04 sürümüne aittir. [UI03-B’de](../editing/README.md) ana menüler macOS’a taşındı ve nesne düzenleme eklendi.

![Küp ve küre, Türkçe çalışma alanı](tr.png)

## Çalışan araçlar

Üstten sahneyi aç, duraklat, sürdür veya yeniden başlat. Kamera ve atmosfer düğmeleri motorun mevcut denetimlerini kullanır. **TR** ve **EN** seçenekleri çalışma sırasında değişir. **⌘F** etkin içerik klasöründe arar. **U** ile panelleri gizleyip geri getir.

- Sahne ağacından kamera, güneş, nesne ya da ses seç. Ayrıntılar canlı sahneyi okur. Aynı ada sahip nesneler kimlikleriyle ayırt edilir. Dünya sekmesinde on görüntü ayarı var.
- İçerikte 22 TS sahnesi ve ayrı Fener görünümü var. Türkçe veya İngilizce sahne adlarını ara. Örneğin `cam gecidi` ve `Pine Pass` aynı sonucu verir. Bu paketteki 20 GLB modeli ve 3 WAV sesi türe ve dosya yoluna göre filtrele. Dosya seçimi içeriği değiştirmez.
- Çıktı günlüğü son 200 editör olayını tutar. Sahne, ayar ve betik hatalarını gösterir. Performans sekmesi canlı kare sürelerini izler. AI02 komut satırı tanıları ayrı kalır.
- Sekmeyi solda, sağda, sağ alt grupta veya altta mavi hedefe bırak. Ayırıcı bırakılınca boyut uygulanır. Pencere menüsü kapatılan sekmeleri açar. Düzeni sıfırlamak dili değiştirmez.

| Görüntü | Gözlem |
|---|---|
| [İngilizce otomobil](en.png) | Seçili `concept` modeli, dosya yolu, malzeme çarpanları ve kimlik görünüyor. Altta etkin sahne vurgulanıyor. |
| [Kaydı yeniden yükleme](restored.png) | Sahne ağacı solda ve Dünya sağda. 1384×1080 sahne, yüzeyde (536, 156) noktasında başlıyor. |
| [Dar pencere](compact.png) | 640×380 mantıksal birimde içerik listeye geçiyor. Klasörler simgeye, uzun adlar üç noktaya kısalıyor. Diğer satırlara kaydırarak ulaşılıyor. |

## Doğrulama

Yerel imzalı uygulama paketini açıp Otomobil ve Orman Gölü sahnelerini canlı pencerede gözlemledik. Bu sayfadaki PNG’ler gerçek Metal çiziminden çevrimdışı alındı. PNG’deki anlık FPS, ekranın canlı yenileme hızını ölçmez. Sekme taşıma, dil geçişi ve menü denetimleri egui’ye işaretçi ve klavye olayları vererek sınandı. Kayıt deneyi geçici bir dosyayı yeni bir çalışma alanında açtı. Bozuk kayıtta varsayılan düzene dönüş ayrıca sınandı.

- [Editör testleri](../../src/editor/tests.rs) ve [yerleşim testleri](../../src/editor/dock_tests.rs) 1×, 1,5× ve 2× ölçekleri kapsıyor. 16 editör ve 239 kütüphane testi, ayrıca iki açıkça seçilen Metal testi geçti. Diğer 36 özel Rust deneyi çalıştırılmadı. Node tarafında 124 test geçti.
- [Sahne testi](../../tests/editor.rs) aynı 1920×1080 sahneyi tek başına ve 2560×1708 editörün (0, 156) noktasında karşılaştırdı. RGBA kanal farkı 0–255 aralığında ortalama 0,000000’a yuvarlandı, en fazla 1 oldu.
- [Metal ve WebGPU karşılaştırması](platform.tsv) editörsüz, 1920×1080 çözünürlükte 4 × 37 kareyi kapsıyor. Ortalama RGB farkı küp ve kürede 0,0211, Fener’de 0,0175, ormanda 0,0758 ve Cam Atölyesi’nde 0,0413 oldu. Orman en yüksek ortalamaya sahip. Model yüklemede otomobilin doku örneklemesi ve bitki dosya adlarıyla ilgili eski uyarılar sürüyor.
- `cargo fmt --all --check` geçti. Clippy, değişmeyen `assets.rs`, `ui/input.rs`, `renderer/surface_list.rs` ve `scene.rs` dosyalarında beş uyarı verdi. Uyarıları hata sayan koşu geçmedi.

## Kare süreleri

[Ham süreler](frames.tsv) nanosaniye cinsinden. Önceki sürüm `6175ebd` ile UI04’te aynı `main` kamerası, 32 ısınma karesi ve ikişer 180 karelik tur kullanıldı. İkinci turda koşu sırası ters çevrildi. Sahne her koşuda 1920×1080. Editör açıkken önceki toplam yüzey 2432×1080, yenisi 2560×1708. Her satırda 360 örneğin ortalaması ve en yakın sıra yöntemiyle 95. yüzdelik gösteriliyor.

| Ölçüm | Önceki ortalama | UI04 ortalama | Önceki p95 | UI04 p95 |
|---|---:|---:|---:|---:|
| Paneller kapalı | 9,36 ms | 9,82 ms | 11,56 ms | 12,15 ms |
| Paneller açık | 9,29 ms | 9,47 ms | 11,01 ms | 11,79 ms |

Bu örnekte önceki sürüme göre iki ortalama da arttı. Panel açıkkenki fark yaklaşık 0,18 ms. Kapalıyken de 0,46 ms artış görüldüğü için farkın tamamını arayüze bağlayamayız. Ölçüm çevrimdışı, CPU ve GPU sıralı, adaptör bağlı ve pil %48’de şarj oluyordu. Arka plan yükü ve güç bütçesi sabitlenmedi.

[Ayrı profil turunda](profile.txt) 180 örnekte editör geçişi CPU ortalama 0,524 ms, GPU ortalama 0,114 ms sürdü. Bu tur sayaç okuma için bekler. İlk tablodaki sürelere eklenmez. Bu kayıt M1 veya UE5 doğrulaması sağlamaz.

## Tekrar çalıştırma

Depo kökünde, Apple Silicon Mac üzerinde aşağıdaki komutları sırayla çalıştır. Çıktılar geçici dizine yazılır.

```sh
npm run editor:app
app="output/Luma Editor.app/Contents/MacOS/Luma Editor"
codesign --verify --deep --strict "output/Luma Editor.app"
out="$(mktemp -d)"
"$app" --panel --scene main --capture "$out/tr.png"
LUMA_EDITOR_LANG=en "$app" --panel --scene car --capture "$out/en.png"
cargo test --release --locked --features editor --lib --bin luma-engine -- --test-threads=1
LUMA_WORKSPACE_CAPTURE="$out" cargo test --release --locked --features editor --bin luma-engine metal_workspace -- --ignored
cargo test --release --locked --features editor --test editor -- --ignored --nocapture
"$app" --scene main --bench-frames
"$app" --scene main --bench-frames --panel
"$app" --scene main --bench --panel --profile
npm run test:platform
npm test
npm run check
```

## Sınırlar

Bu pencere örnek sahneleri çalıştırıyor. Sekmeler tek macOS penceresi içinde taşınabiliyor. Bağımsız kayan pencereler yok. Dosya listesi açılışta taranır. Oyun içeriği, hata iletileri ve dosya adları otomatik çevrilmez. UI04’te **Ayrıntılar** salt okunurdu. [UI03-B](../editing/README.md) daha sonra 3B seçim, dönüşüm, geri alma ve kalıcı değişiklik kaydı ekledi. [J06](../../roadmap/PROJECTS.md) gelecekteki bağımsız proje yöneticisi. Mevcut paket yerel imzalı, Apple noter onayı ve ayrı temiz Mac doğrulaması yok.
