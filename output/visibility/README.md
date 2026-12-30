# UI13 · Sahne ağacında görünürlük ve seçim kilitleri

30 Aralık 2026 · macOS · M3 Pro · Metal · [Kullanım](../../GUIDE.tr.md#görünürlük-ve-seçim-kilitleri) · [Karar](../../roadmap/UI.md#ui13--görünürlük-ve-seçim-kilitleri)

## Regent LX · TypeScript

Damalı alanda kamerayı sabitledik. Ağacın gerçek düğme konumlarına fare hareketi, basma ve bırakma olayları gönderdik. Aynı noktada önce aracı seçtik, sonra kilitledik ve gizledik. Kayıtlar 2560 × 1708 piksel, içlerindeki oyun görünümü 1920 × 1080 piksel.

| [Seçime kilitli](locked.png) | [Gizli ve kilitli](hidden.png) |
| --- | --- |
| ![Kilitli Regent LX ve damalı zemin](locked.png) | ![Araç gizliyken aynı açıdan damalı zemin](hidden.png) |
| Araca tıklamak seçim döndürmedi. İki çerçeve modu da aracı atladı. Yerleştirme ışını önceki yüzeyde aynı noktaya değdi. | Tıklama ve yerleştirme ışını zemine ulaştı. Aracı tekrar görünür yapınca kişisel kilit korundu. |

Kilit öncesi görüntüye göre aracın bulunduğu 800 × 360 piksellik alanda kanal başına ortalama mutlak fark kilitliyken **0,696**, gizliyken **34,600** oldu. Ölçek 0–255. Ağaç, sayaç ve kenar panelleri ölçüme girmedi. Aynı açıdaki ardışık görüntülerde zamansal örnekleme sürüyor.

**main** tekrar açılınca iki tercih de geri geldi. Aynı projenin **impact** sahnesinde sayaç sıfır kaldı. Tam sahne önizlemesinde kilit korunurken araca yerleştirme yapılabildi. **Oynat** sırasında araç görünür ve erişilebilir oldu. Durdurunca araç yeniden gizlendi. Sütun başlığındaki oklu sayaca tek tıklama hem göz hem kilit ayarını temizledi. Belgeyi yeniden okuyunca iki sayaç da sıfırdı.

## Sahne Atölyesi · Rust

| [Gizli grup](branch.png) | [Geri yüklenen grup](restored.png) |
| --- | --- |
| ![Oturma alanı gizli, iki çocukta miras ve doğu koltuğunda kilit](branch.png) | ![İki koltuk geri geldi, batı koltuğu seçili ve doğu koltuğu kilitli](restored.png) |
| Doğu koltuğunu kilitledik, sonra grubu gizledik. İki çocuk da göz ayarını üstten aldı. | Grubu açtık. Yalıtım içinde kilidi kaldırıp batı koltuğunu gizledik. Çıkışta iki koltuk geri geldi ve doğu koltuğunun ilk kilidi korundu. |

Gizli koltuk odaklama yarıçapına katılmadı. Batı koltuğunu 12 cm taşıma, geri alma, yineleme ve tekrar geri alma işlemlerinde diğer koltuğun kilidi değişmedi. Tercihler kendi başına sahnede değişiklik veya geri alma adımı oluşturmadı. İki Game.json, iki kaynak dosyası ve üç sahnenin SHA-256 özetleri deney öncesi ve sonrasında aynı kaldı.

## Paket ve önceki araçlar

Yerel imzalı Luma Editor uygulamasını aynı geçici Regent LX projesiyle üç ayrı işlemde açtık. Kayıtlı tercihlerle araç gizli ve kilitliydi. Boş ayar klasörüyle göründü. İlk klasöre dönünce tekrar gizli ve kilitliydi. Üç açılışta da sahne ve ilk tercih dosyasının baytları korundu. İkinci bir bilgisayar kullanılmadı.

[Çoklu seçim](../selection/README.md) ve [çerçeve](../area/README.md) deneylerini yeniden çalıştırdık. Editör testinde sahneye tıklama sonrasında gerçek uygulamadaki gibi paneli yeniledik. Böylece üç bariyerin seçimi, hız sayacının hangi karede yenilendiğinden bağımsız doğrulandı. [Engel deneyi](../assembly/README.md) tekrarında Metal ve WebGPU’da Regent LX aynı sabit küpün önünde Z = −2,050 m konumunda durdu. Çarpışma kapalıyken iki hedefte de küpü geçti.

## Kapsam

- Kişisel kayıtlar bu Mac’te `~/Library/Application Support/Luma/Editor/visibility-v1` altında tutulur. Proje klasörü, proje kimliği veya sahne adı değişirse ayrı ayar kullanılır. Kayıtlı sahnede bulunmayan yeni bir nesnenin tercihi ancak sahne kaydedilince kalıcı hale gelir.
- Seçim kilidi doğrudan seçimi engeller. Üst grubu taşımak veya silmek çocuklarını da etkiler. Işık işaretini gizlemek ışığın katkısını kapatmaz. [Çerçeve seçiminin](../area/README.md#sınırlar) geometri sınırları geçerlidir.
- Deney, native editördeki iki proje türünü kapsar. MCP ve PCG için kullanılan tam görünüm geçişini doğrudan sınadık. Bu deneyde dışarıdan bir MCP istemcisi bağlanmadı. Ekrandaki sayaçlar çevrimdışı çekime aittir. Canlı hız, M1 ve UE5 yakınlığı bu görüntülerle ölçülmedi.

## Tekrarlama

macOS’ta yeni, boş bir hedef kullan. Deney kendi projelerini ve kişisel ayar klasörünü oluşturur. [Betik](../../scripts/scenes/visibility.mjs) ve [Metal testi](../../src/editor/level/tests/visibility.rs) dört görüntüyü ve kaynak dosyalarını denetler.

```sh
npm run test:visibility -- .tools/yeni-ui13
cargo test --release --locked --features editor --lib editor_isolation -- --include-ignored --test-threads=1
npm run test:area
npm run test:selection
npm run test:studio
```

`node scripts/scenes/visibility.mjs --check` yalnız kayıtlı dört PNG’nin imzasını, boyutlarını ve birbirinden farklı olduğunu doğrular.
