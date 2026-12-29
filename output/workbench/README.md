# Native çalışma alanı

29 Aralık 2026 · UI08, UI09, A03 ve U06 · Apple M3 Pro, Metal

## Proje ve sahne

[Ana ekrandaki](welcome-2560.png) **Hazır sahneler** satırında klasör simgeli düğmeleri kullan. Regent LX [dar pencerede](welcome-1280.png) de ilk sıradadır. Üstteki şablon kartları ayrı bir proje başlatır. **Tümünü gör** bütün sahneleri aramana izin verir.

[Hazır sahneler](scenes-1280.png) içinde Regent LX, Sürüş Pisti, Rıhtım 07 ve Sahne Atölyesi düzenlenebilir. İlk açılışta `~/Luma Projects/Samples` altında bağımsız bir TypeScript projesi oluşturulur. Kayıtlı projeyi tekrar açmak yaptığın değişiklikleri korur. Aynı adlı ilgisiz klasörün üzerine yazılmaz. Kendi klasörünü veya Rust’ı seçmek için [Yeni proje](create-1280.png) ekranını kullan. [İngilizce görünüm](create-en-1280.png) aynı şablonları sunar.

- `⌘⇧P` ile merkeze dön. Projede sahne varsa `main` düzenlenebilir. Sadece kodla kurulan projelerde giriş dosyasını **Kod** ile aç. Klasörü proje merkezine de bırakabilirsin.
- Proje açıkken sol üstteki sahne adına tıkla veya **⌘O** ile proje sahnelerini ara. Üstte sahne adı önce görünür. Örneğin `main` içinden `impact` yazıp Enter ile çarpışma alanına geç. Ok tuşları satır seçer, Esc kapatır. Geçişte kaydedilmemiş düzenlemeler korunur. **⌘⇧P** tüm projelere döner.
- Sahne seçimi menüden ve kartlardan yapılır. **Q W E R** seçme, taşıma, döndürme ve ölçekleme araçlarıdır. **F** seçime odaklanır. Yazı alanlarında ve oynatırken oyun girdisini kesmezler.
- **İçerik** panelinden modeli yüzeye sürükle. Sahne ağacında bul, adını veya üst nesnesini değiştir. Büyük ağaçta yalnız görünen satırlar çizilir. **⌘Z** geri alır. **⌘S** diskteki sürümü denetler. Aynı dosyada dışarıdan yapılan bir değişikliği ezmez.
- **Oynat** açık sahnenin oyun önizlemesini başlatır. **Durdur** düzenleme haline döner. Projenin kendi giriş kodunu çalıştırmak için **Kod → Çalıştır** yolunu kullan. Dışarıda çalışan oyunun açılış sahnesi kodda seçilir.

[Küçük pencere](scenes-tr-1280.png) · [Geniş pencere](scenes-tr-2560.png) · [English](scenes-2560.png) · [Yeni proje](create-2560.png) · [Sahne seçici](picker-tr.png) · [Project scenes](picker-en.png)

[15 şablon ve dil birleşimini](templates.json) Git’teki dosyalardan kurulan ayrı bir motor klasöründe sınadık. Git LFS görselleri, hazır oyun çıktıları ve eski derlemeler yoktu. Aynı Mac’in yerel bağımlılık önbelleklerini kullandık. Proje merkezinin oluşturma komutu Türkçe ve boşluk içeren yollarda çalıştı. Her oyunun başlatıcısı, kimliği, varlıkları, sahne listesi ve kaynak dosyaları denetlendi. Sekiz TypeScript projesi tip kontrolünden, yedi Rust projesi macOS ve WASM derleme kontrolünden geçti. Bu deney açılış ve derleme hazırlığını kapsar. Oynatma ve paketleme sonuçları aşağıda ayrı veriliyor.

[Merkezden çalıştırma kaydı](review.json) Kuzey Işığı ve Bakır Ada deneme projelerini içerir. Aynı proje CLI ve merkezden paketlendi. İki dilde kaynaklar korundu, iki hedefte paketler eşleşti. Mac'te her dil için 24 gerçek güncelleme vardı. Ek MetalFX denemesinde aynı 24 güncelleme ve 21 ara kare sunuldu. Tarayıcıda [TS başlangıç](ts-start.png), [TS hareket](ts-move.png), [Rust başlangıç](rust-start.png) ve [Rust hareket](rust-move.png) kareleri kaydedildi. AI02, TS için iki gerçek görüntü ve Rust için iki derleme sonucu verdi. Sıfırdan oluşturma, iptal ve tekrar açma koşulları [merkez deneyinde](../../scripts/projects/verify-hub.mjs).

## Kod yazma

![TypeScript tamamlama](ts-completion.png)

Üst çubuktaki **Kod** ile kaynaklara git. Proje listesinde de aynı düğme bulunur. TS girişi `src/main.ts`, Rust girişi `src/lib.rs`. Sol taraftaki **+** ile kaynak dosyası ekle. Sekmelerin her birinin düzenleme geçmişi ve kaydedilmemiş durumu ayrı tutulur. Yeni dosyayı girişten içe aktar veya Rust modülü olarak tanıt. [Motorun hazır örnek kodları](example.png) ve SDK salt okunurdur. Bilinmeyen bir projenin dosyalarını incelemek otomatik olarak kod çalıştırma yetkisi vermez.

| İşlem | Kısayol ve kayıt |
| --- | --- |
| Dosyada ara, sıradaki sonucu bul | ⌘F, ardından Enter |
| Tamamlamayı aç, öneriyi seç | ⌘J veya Ctrl+Boşluk, oklar, Enter veya Tab · [TS](ts-completion.png) · [Rust](rs-completion.png) |
| Sembolün tanımına git | F12 veya Tanım · [TS](ts-definition.png) · [Rust](rs-definition.png) |
| Kaydet | ⌘S · diskte değişen kaynak için önce yeni sürümü incele |
| Hata konumunu bul | Tanı çalıştır, Sorunlar satırını aç |

Servisler güvenilen projede yerel alt süreçler olarak çalışır. [Köprü](../../scripts/projects/language.mjs) TypeScript 5.9.3 ile açık tamponları okur. Rust için `rustup component add rust-analyzer rust-src` gerekir. `rust-analyzer` standart kütüphane, oyun ve motor kaynaklarını tanımlayan yerel bir çalışma alanı kullanır. Cargo ağ erişimi kapalıdır. Build script, prosedürel makro ve projeye özel harici bağımlılıkların tümünü dizinlemez. Tam derleme sonucunu **Tanı** ile doğrula. Servis kurulu değilse metin düzenleme çalışır. Kod paneli, dil servisleri ve kullanıcı ayarları oyun paketine girmez.

## Tuşları ve kumandayı değiştirme

![Girdi eşlemeleri](bindings-tr-2560.png)

**Proje → Girdiler** veya sahnede **İçerik → Girdiler** aç. Eylemi, fiziksel tuşu, işareti ve ölü bölgeyi belirle. Kaydettiğinde sadece `Game.json` içindeki `input` bölümü değişir. **Oynat** veya **Stüdyo** yeniden açılırken yeni kaynakları okur. [Küçük pencere](bindings-tr-1280.png) · [English](bindings-2560.png) · [TS ve Rust kullanımı](../../roadmap/PARITY.md#u06--adlandırılmış-eylemler)

**+ Sürüş** yalnız eksik eylemleri ekler. Var olan tuşları ve bilerek boş bıraktığın eylemleri korur. [Küçük pencere](driving-1280.png) ve [geniş pencere](driving-2560.png) aynı dokuz eylemi gösteriyor. Bu denemede önceden atanmış J ve L yön tuşları yerinde kaldı. Eklenen eylemleri gözden geçirip kaydet. `input` içinden çıkardığın bir eylemin eski tuşu kendiliğinden geri gelmez.

Aynı giriş dosyasını iki kez paketledik. İkinci turda yalnız eşlemeyi değiştirdik. Chrome, WebGPU ve 1152 × 720 görünümde aşağıdaki hızlar gazı ve yönü birlikte tuttuğumuz 180 karenin son 40'ındaki en düşük değerlerdir. Birim km/sa. Farklı kare süreleriyle tam aynı tur süresi beklenmez.

| Dil ve düzen | Sol | Sağ | Sıfırla · fren | Geri bildirim |
|---|---:|---:|---|---|
| TS · WASD | [20,7](input/ts-wasd-a.png) | [20,7](input/ts-wasd-d.png) | R · ← | [Kayıt](input/ts-wasd.json) |
| TS · IJKL | [20,7](input/ts-ijkl-j.png) | [25,2](input/ts-ijkl-l.png) | U · ↓ | [Kayıt](input/ts-ijkl.json) |
| Rust · WASD | [20,7](input/rust-wasd-a.png) | [20,7](input/rust-wasd-d.png) | R · ← | [Kayıt](input/rust-wasd.json) |
| Rust · IJKL | [25,2](input/rust-ijkl-j.png) | [25,2](input/rust-ijkl-l.png) | U · ↓ | [Kayıt](input/rust-ijkl.json) |

**Tuş ata** ile dinlemeyi başlatıp yeni tuşa bas. Esc vazgeçer. Aynı yönde bir tuşu iki kere eklediğinde düzenleyici uyarır. `input.bindings('steer')` kullanarak oyunun da gerçek tuşları göstermesini sağlayabilirsin. [TS](../../scripts/vehicles/hints.ts) ve [Rust](../../scripts/vehicles/hints.rs) sürüş ekranları, ilk güncellemede adları okur. [Sıcak yenilemede](input/hot.png) I ile gaz verme ve güncel tuş bilgisinin [korunduğu](input/hot.json) denetlendi.

İkinci düzende W ve D aracı hareket ettirmedi. Dört koşuda da sanal kumandanın %7 çubuk sapması ölü bölgede kaldı. Sağ tetik hızlandırdı. %82 sapma direksiyon hareketi verdi. Klavyeden gaz verirken kumanda çıkarıldı ve teker yönü düzeldi. Son fren hızı 0,15 m/s altına indirdi. [Mac testi](../../src/actions/controller.rs) Apple'ın bağlantısız yazılım nesnesini kullanır. Fiziksel kumanda ile USB veya Bluetooth takıp çıkarma doğrulanmadı.

### Fare ve kamera

[Editörde üç açıdan bakışı izle](../handling/drag/orbit.mp4) · [Metal ölçümü](../handling/README.md#fareyle-bakış)

Her iki dilde paketlenmiş oyunda ilk çekimi ve takip kamerasını sınadık. Oyun açılışında henüz sürmeden fareye basıldığında kadraj korunur. İlk sürükleme sahnenin kendi kamerasını döndürür. Sürüşte bu görevi araca bağlı kamera devralır.

| Paket | Açılış | Tuşa basma | 240 piksel sürükle | Ters yönde dön | Sürüş kamerası |
|---|---|---|---|---|---|
| ts-wasd | [İlk](input/ts-wasd-park-start.png) | [Basılı](input/ts-wasd-park-down.png) | [Bak](input/ts-wasd-park-look.png) | [Geri](input/ts-wasd-park-return.png) | [İlk](input/ts-wasd-view-start.png) · [Bak](input/ts-wasd-view-look.png) · [Geri](input/ts-wasd-view-return.png) |
| ts-ijkl | [İlk](input/ts-ijkl-park-start.png) | [Basılı](input/ts-ijkl-park-down.png) | [Bak](input/ts-ijkl-park-look.png) | [Geri](input/ts-ijkl-park-return.png) | [İlk](input/ts-ijkl-view-start.png) · [Bak](input/ts-ijkl-view-look.png) · [Geri](input/ts-ijkl-view-return.png) |
| rust-wasd | [İlk](input/rust-wasd-park-start.png) | [Basılı](input/rust-wasd-park-down.png) | [Bak](input/rust-wasd-park-look.png) | [Geri](input/rust-wasd-park-return.png) | [İlk](input/rust-wasd-view-start.png) · [Bak](input/rust-wasd-view-look.png) · [Geri](input/rust-wasd-view-return.png) |
| rust-ijkl | [İlk](input/rust-ijkl-park-start.png) | [Basılı](input/rust-ijkl-park-down.png) | [Bak](input/rust-ijkl-park-look.png) | [Geri](input/rust-ijkl-park-return.png) | [İlk](input/rust-ijkl-view-start.png) · [Bak](input/rust-ijkl-view-look.png) · [Geri](input/rust-ijkl-view-return.png) |

`node scripts/vehicles/input-report.mjs --pixels` 8 bit renk kanallarının ortalama mutlak farkını yeniden hesaplar. Park hâlinde ilk basışın farkı 0,35–0,45, hareketin farkı 25,32–25,84 ve geri dönüşün farkı 0,50–0,88. Gökyüzü ve zamansal örnekleme hareket etmeyi sürdürür.

## Kuraldan harita nesneleri üretme

![Düzenlenebilir dağıtım önizlemesi](pcg-tr.png)

1. Bir proje sahnesinde **İçerik → Dağıtım · PCG** aç. Alan için karşılıklı iki köşeyi, çizgi için başlangıç ve bitişi seç.
2. Yüzey seçersen araç yüksekliği ve eğimi oradan alır. Boş bırakırsan başlangıç yüksekliğinde düz yerleşim yapar. Tohum, aralık, sapma, yön ve ölçeği ayarla. Model havuzuna ağırlık ver. En az mesafe, eğim, mevcut nesnelerin sınırları ve dairesel engellerle alanı daralt.
3. **Önizle** ile sonucu say ve incele. **Vazgeç** belgeyi ve geri alma sırasını korur. **Uygula** bütün grubu tek adımda ekler. Sonucu kaydet.
4. Grubu seç, **Kuralı düzenle** ile değiştir ve **Yeniden üret**. Kalan adayların kimlikleri korunur. Elle değiştirilmiş çocukları yeniden üretmek engellenir. **Tek tek düzenle** kuralı kaldırır ve nesneleri sahnede bırakır.

[Kayıtlı deney](pcg-en.png) iki GLB arasından 12 adayın 11’ini yerleştirdi. Bir aday engel bölgesindeydi. Geri alma, yineleme, kaydetme, yeniden açma ve değiştirilmiş bir çocuğun korunması [Metal testinde](../../src/editor/level/scatter/tests.rs) denetleniyor. Aynı tohum ve girdiler aynı adayları verir. Konumlar 64 bit ile hesaplanır. Kural başına 4.096 aday, 16 çeşit ve 64 engel alanı sınırı var. D1 belgesinin toplam nesne sınırı da geçerlidir. Geometrik engeller yukarıdan izdüşen sınır kutularını kullanır. Bu nedenle içi boş veya üst üste yapıların arasında el düzeltmesi gerekebilir. Oyun sonucu normal D1 düğümleri olarak yükler. Çalışırken kuralı yeniden üretmez.

## Tekrar

Aşağıdaki denetimler geçici projeler oluşturur. Metal karelerini art arda kaydet. Kod için resmî Rust bileşenlerini kurduktan sonra `LUMA_TEST_ANALYZER=1 npm test` çalıştır.

```sh
npm run build
npm run test:hub
work=$(mktemp -d)
npm run test:templates -- "$work/templates"
npm run test:controls -- "$work/input"
export LUMA_HUB_CAPTURE="$work/hub" LUMA_CODE_CAPTURE="$work/code" LUMA_PCG_CAPTURE="$work/pcg"
cargo test --locked --release --features editor,diagnostics,audio-check --bin luma-engine -- --test-threads=1
for name in project_center_reacts editor::projects::source:: scatter
do
  cargo test --locked --release --features editor,diagnostics,audio-check --bin luma-engine "$name" -- --include-ignored --test-threads=1
done
```

[Editör kararları](../../roadmap/UI.md) · [Proje kuralları](../../roadmap/PROJECTS.md) · [Yerleşim kodu](../../src/editor/level/scatter/mod.rs) · [Giriş kodu](../../src/actions.rs)

Buradaki Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma logoları kaldırdı, boyayı, malzemeleri ve çamurlukları değiştirdi, hareketli yürüyen aksamı, lambaları ve aerodinamik parçaları ekledi. [Değişiklikler ve atıf](../../assets/vehicles/LICENSE.md).
