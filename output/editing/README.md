# UI03-B · Native sahne düzenleme

20 Aralık 2026 · Apple M3 Pro · macOS · Metal · [Kullanım ve karar](../../roadmap/UI.md#ui03--native-sahne-editörü) · [Mimari](../../ARCHITECTURE.md#native-sahne-paneli) · [Lisanslar](../../roadmap/TECH-WATCH.md#ui03--native-sahne-editörü)

![Küp, dünya eksenleri ve sayısal konum](move.png)

[İngilizce otomobil ve dönüş halkaları](rotate.png) · [Ölçeklenip zemine oturtulan kutu](scale.png) · [İki kutudan yalnızca birinin değişiklik kaydı](twins.json)

## Ne sınandı?

- **Sistem menüsü** · Paketlenmiş Luma Editor’ın macOS erişilebilirlik ağacında Sahne, Düzen, Görünüm, Pencere ve Yardım göründü. Sahne menüsünde değişiklik yokken Kaydet ve düzenleme sırasında Duraklat kapalıydı. Oynat ile pencere önizlemeye geçti. ⌘↩ ile düzenlemeye döndü. EN seçilince aynı menüler Scene, Edit, View, Window ve Help oldu. Bu sayfadaki görüntüler uygulama yüzeyinden alındığı için ekranın üstündeki sistem menüsü kadraja girmez.
- **İki kutu** · [Metal deneyi](../../src/editor/tests.rs) aynı görünen iki kutuyu 640×360 alanda kurar. Sağdaki #03 seçildi. Y konumu 12 güncellemede 1 metreden 1,6 metreye çıktı. Tek geri alma başlangıç değerini ve temiz belgeyi geri getirdi. Yinelemeden sonra dönüş 12°, 25°, −30° ve ölçek 1, 0,8, 1,2 olarak kaydedildi. Yarım kalan sürükleme iptal edildi. Yeni oturum ve yeniden kurulan sahne konumu aynen, dönüşü ve ölçeği 0,0001 tolerans içinde okudu. Soldaki #02 sabit kaldı. İlk kayıt tek nesne içerir.
- **Kayıt güvenliği** · Eski sahne nesli reddedildi. İki değişiklikli belgede ikinci nesnenin kaynak konumu değişince birinci nesneye de yazılmadı. Farklı JS sürümü, dışarıdan değiştirilmiş dosya ve bozuk JSON denendi. Kaynak paket ve dışarıdaki yeni dosya korundu. Boş bir değişiklik listesi yeni paketi kilitlemedi. Deney sırasında özgün TS veya Rust dosyası değiştirilmedi. Kaynak uyuşmazlığı farklı bir sürüm özeti verilerek sınandı.
- **İlk kare ve oynatma** · 22 TS sahnesinin JavaScriptCore başlangıç paketleri sıfır zamanda doğrulandı. Hata atan ve boş ilk paket üreten adaylar reddedildi. Küpün yüksekliğine eklenen 0,625 m, yeni VM’de sekiz oynatma adımı ve yeniden kurulan düzenleme sahnesinde korundu. Fener’de ekranın ortası direkle lamba arasından zemine isabet etti. Direk ve lamba aynı nesneyi verdi.
- **Girdi** · [Sayısal alanlar](../../src/editor/inspect.rs), [tutamaçlar](../../src/editor/gizmo_tests.rs) ve [paneller](../../src/editor/tests.rs) egui işaretçi ve tuş olaylarıyla sınandı. Panel taşındığında izdüşüm, görünüm dışında bırakma, yerel eksenler, açı sürekliliği, uzak konum ve tek işlemde onay kontrol edildi. Fizik küresini Y ve Z eksenlerinden art arda ölçeklerken üç eksen eşit kaldı. Hareketli gövde düzenlemeye kapalıydı.
- **Temas** · [Seçim ve fizik testlerinde](../../src/editor_pick_tests.rs) iki otomobil, örtme, döndürülmüş destek ve 100 km’de sabit gövdenin ilk fizik adımından önceki zemin ve kamera sorguları denetlendi. Dağ Vadisi’nde (X, Z) metre olarak (0, 21.5), (8.52, 22.12) ve (−8.4, 19.4) için merkez temas farkı dokuz ondalıkta sıfırdı. Metal deneyindeki kutunun merkez yüksekliği 1,504518762 m oldu. Bu ölçüm bütün tabanın eğime oturduğunu göstermez.
- **Görüntü** · Üç görüntüde seçim sınırlarını, tutamaçları, alan değerlerini ve sahne ağacını inceledik. [Panel kontrolünde](../../tests/editor.rs) seçim çizimi kapalıyken 1920×1080 sahne ile 2560×1708 yüzey içindeki 1920×1080 sahne karşılaştırıldı. Ortalama kanal farkı altı ondalıkta 0, en büyük fark 1/255. Otomobilin mevcut doku örnekleyici uyarısı sürüyor.

## Oyuncu karşılaştırması

[M3 Pro Metal ile Chrome WebGPU arasındaki 148 kare çifti](platform.tsv) aynı dört sahne ve kamera rotasından geldi. Her sahnede 37 kare var. Ortalama mutlak RGB farkı 0–255 aralığında Küp ve küre için 0,0211, Fener için 0,0175, Orman için 0,0760 ve Atölye için 0,0432 oldu. Dört sahnenin eşleşen kırpımlarını inceledik. Piksel düzeyinde farklar sürüyor. En az bir kanalda 32’yi aşan fark Orman’da toplam 62, Atölye’de 128 pikselde görüldü. Bunlar iki oyuncu arasındaki farklar. Önceki sürümle yapılan hız karşılaştırması aşağıda.

## Kare süreleri

[Ham süreler](frames.tsv) nanosaniye cinsindendir. Önce 7ae03d7, ardından UI03-B ile aynı `main` kamerasında 180’er kare. Quality, DDGI + SSGI, yerel yansıma + SSR. M3 Pro güç adaptöründeydi, pil %41 görünüyordu. Sistem yükü ve güç sınırı sabitlenmedi.

| 1920×1080 sahne | Önce ortalama / p95 | UI03-B ortalama / p95 |
|---|---:|---:|
| Panel kapalı | 9,54 / 11,10 ms | 9,85 / 11,58 ms |
| Panel açık | 9,49 / 11,88 ms | 9,62 / 11,06 ms |

Bunlar aynı kamera ve seçimsiz önizleme için sıralı CPU + GPU ölçümleri. Tek tur, panel maliyetini veya canlı sürükleme hızını ayırmaya yetmez. Ölçümden sonra etkileşimli açılış, Fener tıklaması ve sabit cisim düzenleme düzeltildi. Bu yollar çevrimdışı ölçümde çalışmıyor. M1 ve UE5 eşlemesi ertelendi.

## Tekrarlama

```sh
npm run build
cargo test --release --locked --features editor --lib --bin luma-engine -- --test-threads=1
cargo test --release --locked --features editor --bin luma-engine -- --ignored --nocapture --test-threads=1
cargo test --release --locked --features editor --lib editor_pick -- --include-ignored --nocapture --test-threads=1
cargo test --release --locked --features editor --test editor -- --ignored --nocapture
npm run editor:app
codesign --verify --deep --strict 'output/Luma Editor.app'
app='output/Luma Editor.app/Contents/MacOS/Luma Editor'
"$app" --scene main --bench-frames
"$app" --scene main --bench-frames --panel
npm run test:platform
```

Görüntüleri yeniden üretmek için ikinci Cargo komutundan önce `export LUMA_EDIT_CAPTURE="$PWD/output/editing"` kullan. Etkileşimli denemeyi gerçek kayıtlardan ayırmak için `LUMA_EDITOR_EDITS="$(mktemp -d)" "$app" --scene main` ile aç. Aynı dizini vererek yeniden başlat. Editör kayıtları oyun paketine taşınmaz. WebGPU karşılaştırması oyuncunun korunduğunu denetler. Editör yalnız macOS’ta çalışır.
