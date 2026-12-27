# İki Oda · TypeScript ve Rust

27 Aralık 2026 · İki bağımsız J01 projesi · M3 Pro, macOS 26.6 ve Chrome WebGPU

Bu kayıt, [örnek sahnelerin](../../interiors/README.md) yerleşimini kullanan [oyun şablonunu](../../../scripts/interiors/README.md) sınar. İki oyunu da **Projeler → Yeni proje → İki Oda** içinden oluşturabilirsin. Editördeki hazır sahneler ile yeni oyunların ayrı dosyaları var.

| Canlı WebGPU | TypeScript | Rust |
|---|---|---|
| Bahçe Salonu | [![Gün ışığı ve Türkçe menü](first.png)](first.png) | [![Rust açılışı](rust/first.png)](rust/first.png) |
| Plak Odası | [![Sıcak ışık, İngilizce menü](shadows.png)](shadows.png) | [![Rust Plak Odası](rust/shadows.png)](rust/shadows.png) |
| Pikap | [![Menü gizli](clean.png)](clean.png) | [![Rust pikap ayrıntısı](rust/clean.png)](rust/clean.png) |

### Küçük pencerede proje oluşturma

[Proje merkezinde](../../../src/editor/projects/view.rs) kart sayısı dörde çıktı. 2× ölçek ve 640 × 380 mantıksal pikselde dört kart, dil seçimi, oyun adı, hedef yol ve oluşturma düğmesi kaydırmadan görünüyor. [Metal deneyi](../../../src/editor/projects/tests.rs) hem 1280 × 760 hem 2560 × 1600 çıktıda son kartı işaretçiyle seçti. Dar pencerede TypeScript ve Rust arasında geçti. Boş adla oluşturma girişiminde bir işlem başlamadı.

| [Türkçe](create-1280.png) | [English](create-en-1280.png) |
|---|---|
| ![Küçük proje penceresi](create-1280.png) | ![İngilizce proje penceresi](create-en-1280.png) |

[Geniş pencere](create-2560.png) · [Boş ad uyarısı](empty-name-1280.png)

## Aynı adımda Metal karşılaştırması

[Denetim programı](../../../scripts/interiors/metal.rs) tek kullanımlık bir Cargo projesidir. TypeScript’te paketlenen `game.js` ile JavaScriptCore oyuncusunu, Rust’ta oluşturulan oyunun `Island` türünü yükler. Kaynak dosyaları değişmez. Ortak Metal hedefi, 768 × 512, 1/60 saniye adım. İşaretçi olayları arayüzün gerçek düğme alanlarına verilir. 12 durumda ilk ve 32. adımı denetledik. [Durumlar](metal-pairs/states.json) iki dilde de aynıydı.

| 32. adım | TypeScript | Rust |
|---|---|---|
| Gölge kapalı | [![Gölgesiz TS](metal-pairs/ts-plain.png)](metal-pairs/ts-plain.png) | [![Gölgesiz Rust](metal-pairs/rust-plain.png)](metal-pairs/rust-plain.png) |
| Gölge açık | [![Gölgeli TS](metal-pairs/ts-shadows.png)](metal-pairs/ts-shadows.png) | [![Gölgeli Rust](metal-pairs/rust-shadows.png)](metal-pairs/rust-shadows.png) |

- [12 görüntü çiftinde](metal-pairs/difference.json) 8 bit RGB kanallarının en büyük ortalama mutlak farkı 0,001005, en büyük tek kanal farkı 3 oldu. Beş çiftin PNG dosyaları bire bir eşleşti. Bunlar aynı Metal aygıtında iki dilin sonuçlarıdır.
- Plak Odası’nda 18 etkin ışık vardı. Gölgesiz durumda 0, açıkken 6 kaynak toplam 16 yüz aldı. Odaya ilk girişte, gölgeler geri açılınca ve ışıklar yeniden yanınca ilk adımda 16 yüz güncellendi. 32. adımda güncellenen yüz sayısı 0’dı. Yalnız kamera açısını değiştirmek gölgeleri yenilemedi.
- 12 hızlı geçişte her iki oyuncuda da gündüz 40 nesne ve 0 lamba, akşam 24 nesne ve 18 lamba vardı. Karanlıkta gölge düğmesi kilitlendi. Yeniden aydınlatıldığında gölge tercihi geri geldi.
- Metal karşılaştırması için çıktı okunabilen bir GPU hedefi kullanıldı. Gerçek Mac uygulamalarının açılışı ayrı denetlendi. Bu yöntem kare hızı, ekran gecikmesi veya fiziksel fare ölçümü yapmaz.

## WebGPU oyunu ve paketler

- [Oluşturucu](../../../scripts/interiors/create.mjs) her dile aynı 29 model girdisini, 33 PNG haritayı ve ilişkili dosyaları seçti. Modellerin özetleri eşleşti. Mac ve web dağıtımlarında seçilen 68 dosyanın içerikleri proje kaynaklarıyla eşleşti. Her iki Mac uygulamasının imzası doğrulandı ve her biri 24 gerçek kare çalıştı.
- [TypeScript](../../../scripts/interiors/demo.ts) için AI02’nin 32. adımındaki [Metal](metal.png) ve [WebGPU](web.png) karelerini AI03 ile okuduk. İki hedefte de 40 nesne, 16 model, 10 arayüz öğesi vardı. Çam ağacında dosya adına bağlı rüzgâr uyarısı sürüyor. [Rust](../../../scripts/interiors/demo.rs) için iki hedefte de Cargo denetimi geçti. Rust tanısı görüntü üretmiyor.
- [Deney](../../../scripts/interiors/verify.mjs), TypeScript tanısındaki düğme konumlarını okuyup tarayıcıda iki ayrı oyunu aynı tıklamalarla kontrol etti. MCP yalnızca okudu. Her oyundan 13 canlı görüntü, ayrıca TypeScript’ten iki tanı karesi var.
- [Kayıt](test.json) her 768 × 512 görüntünün özetini içerir. Arayüzün sağında kalan 447 × 512 alanda, 8 bit RGB kanal ortalaması aşağıda. Bunlar pozlama ve hareket denetimidir. Aynı karede platform karşılaştırması için [L09 deneyine](../../local-shadows/README.md) bakın.

| İşlem | TypeScript | Rust |
|---|---:|---:|
| [Gün ışığı](first.png) → [güneşi çevir](turned.png) | 103,94 → 81,00 | [103,42](rust/first.png) → [81,15](rust/turned.png) |
| [Gölgeler kapalı](plain.png) → [açık](shadows.png) | 49,45 → 47,13 | [49,41](rust/plain.png) → [47,00](rust/shadows.png) |
| [Pikap](detail.png) → [ışıklar kapalı](dark.png) | 43,92 → 0,22 | [43,90](rust/detail.png) → [0,29](rust/dark.png) |
| [İlk bakış](wide.png) → [güneşi kıs](dim.png) | 103,35 → 29,02 | [103,30](rust/wide.png) → [31,66](rust/dim.png) |

İngilizceye geçişi, ışıklar kapalıyken gölge düğmesinin kilitlenmesini, Esc ile menüyü gizlemeyi, tıklamayla geri getirmeyi ve ilk odaya dönüşü de inceledik. Kamera, güneş gücü ve lambalar oyun açıkken değişir. Pikap yalnız görsel bir nesnedir.

```sh
npm run test:room -- --both
node scripts/interiors/verify.mjs --check output/preview-3/rooms --both
```
