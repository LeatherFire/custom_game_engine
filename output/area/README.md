# UI12 · Çerçeveyle seçim ve geçici yalıtma

29 Aralık 2026 · Apple M3 Pro · Metal · 1920 × 1080 görünüm · 2560 × 1708 editör karesi

[Editörde dene](../../GUIDE.tr.md#çerçeveyle-seçim-ve-yalıtma) · [Karar](../../roadmap/UI.md#ui12--çerçeveyle-seçim-ve-geçici-yalıtma) · [Kaynak](../../src/editor/level/tests/area.rs)

## Örtülü küp

Regent LX’in TypeScript projesinde sarı bariyerin arkasına küçük bir küp yerleştirdik. Sağda ikinci bir bariyer var. Merkezdeki araç, damalı zemin ve kamera iki sorguda da aynı kaldı. Eklenen üç nesne geçicidir.

| [B ile sol bariyerin çevresine çizilen çerçeve](frame.png) | [Arkadakiler dahil](through.png) |
| --- | --- |
| ![Yalnız görünür modunda çerçeve](frame.png) | ![Aynı yerde iki sınır kutusu ve ağaçta iki seçim](through.png) |
| Fare bırakılınca yalnız ön bariyer seçildi. | Yerini değiştirmeden arkadaki kutuyu da seçtik. |

Shift ile sağ bariyer eklendi. ⌘ ile sadece sağ bariyer çıkarıldı. Tam görünümde araç ve iki ön bariyer seçildi. Çerçevenin dışına taşan zemin seçilmedi. Sadece araç yalıtıldığında arkadakileri de alan sorgu tek kimlik döndürdü. Oynat sırasında aynı kameradan dört kimlik okundu. Durdurunca ve Stüdyo dönüşünde tekrar tek kimlik kaldı.

## Bir araç ve bir dal

| [Regent LX](isolate.png) | [Sahne Atölyesi](group.png) |
| --- | --- |
| ![Araç, tekerlekler ve panelleriyle tek başına](isolate.png) | ![İngilizce editörde yalıtılan dal ve iki koltuk](group.png) |
| Şasi, paneller ve tekerlekler sahne ağacında tek satır. | Rust projesinde Oturma alanı dalı ve iki alt nesne var. |

Yalıtılan dal çoğaltılınca görünür düğüm sayısı 3’ten 6’ya çıktı. Geri alma 3’e, yineleme 6’ya döndü. Tekrar geri aldık, kaydettik ve sahneyi açtık. Yalıtım kalktı. İki oyunda kaynak kodu, Game.json ve main belgesinin dosya özetleri değişmedi.

## Oyuna dönüş

[Çarpışma deneyini](../assembly/README.md) iki hedefte yeniden çalıştırdık. Sabit küpün önünde duran Regent LX’in son Z konumu hem Metal’de hem WebGPU’da −2,050 m oldu. Çarpışması kapalı küpte iki araç da yoluna devam etti. Test çıktısında `min Z` darbe sırasında ulaşılan en küçük koordinatı, `final Z` son örneği gösterir. İki değerin farklı olması temas sonrasındaki geri hareketi görmeyi sağlar.

## Sınırlar

- Yakalama sırasında editörün kendi araçlarına egui fare olayları gönderildi. Kayıtlar çevrimdışı üretildi. Köşedeki FPS canlı performans ölçümü değildir. Güç ve arka plan yükü sabitlenmedi.
- Görünürlük [U03 CPU yüzeyleriyle](../../src/editor_area.rs) hesaplanır. Camın ön yüzü örtebilir. Doku alfa maskesi ve hareketli köşeler birebir izlenmez. CPU yüzeyi olmayan parçalar bu hesaba girmez. Işıklarda görünen simgenin merkezi kullanılır.
- Yalıtım ışık kaynaklarını açık tutar. Önceden hesaplanmış ışık haritaları değişmez. [Duvar ve küre deneyi](../../src/renderer/shadow_test/cube.rs) yalıtılan sahneyle duvarsız belgenin kamera derinliği, güneş gölgesi, yerel gölge ve yansıma kayıtlarını karşılaştırır. Dört karşılaştırma eşleşti. 1920 × 1080 panel testinde görünümün boyutu korundu. Açık ve kapalı panel arasındaki en büyük kanal farkı 255 üzerinden 1 oldu.
- UI12 native proje editörüne aittir. WebGPU oyununa düzenleme aracı eklenmedi. M1 ve eşlenmiş UE5 görüntüsü beklemede.

## Tekrarlama

macOS’ta motor kökünde sırayla çalıştırın. Görüntüler yeni deney klasörünün `proof` dizinine yazılır. Son komut yalnızca depodaki dört PNG’nin boyutlarını, imzalarını ve birbirinden farklı olduklarını denetler.

```sh
npm run test:area
cargo test --locked --release --features editor --lib editor_pick::area -- --test-threads=1
cargo test --locked --release --features editor --lib editor_isolation -- --include-ignored --test-threads=1
npm run test:selection
npm run test:studio
npm run test:obstacle -- .tools/yeni-carpisma-deneyi
node scripts/scenes/area.mjs --check
```
