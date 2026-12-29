# UI11 · Birden çok nesneyi düzenleme

29 Aralık 2026 · Apple M3 Pro · Metal · [Kullanım](../../GUIDE.tr.md#birden-çok-nesneyi-düzenleme) · [Editör deneyi](../../src/editor/level/tests/selection.rs)

## Üç bariyer, tek hareket

![Regent LX önünde seçili üç bariyer, ortak taşıma aracı ve farklı çarpışma değerleri](barriers.png)

**Bariyer 01** sarı köşeleriyle birincil nesne. Mavi köşeler diğer iki nesneyi gösteriyor. Üçünün yüksekliği ve derinliği aynı. X konumu, çarpışma ve renk farklı. Bu yüzden ilgili alanlarda çizgi var. Ortadaki bariyerin çarpışması özellikle kapalı. Aracın duvarda durduğu deney [UI10’da](../assembly/README.md).

3B görünümde izdüşürülen nesnelere yapılan seçimler, ⌘ ile çıkarıp ekleme ve Shift ile ekleme sonrasında sıra **02, 03, 01** oldu. Editör tutamacına basma, hareket ve bırakma olayları aynı X farkını üçüne de uyguladı. Tek geri alma başlangıç belgesini geri getirdi. Altı ara değerle 30° dönüş, tek eksenden 1,2 kat grup ölçeği, çoğaltma, silme ve geri alma ayrıca sınandı. Oynat ve Stüdyo dönüşünde aynı üçlü ve kaydedilmemiş düzenleme korundu. Regent dosyasının baytları değişmedi.

## İki koltuk ve üst nesne

![İngilizce Ayrıntılar panelinde iki koltuğun ortak ölçeği ve farklı yerel konumları](chairs.png)

Sahne Atölyesi’nin TypeScript ve Rust kopyalarında ilk 4 cm’lik hareket iptal edildi. Sonra **Oturma alanı**, **chair-west** ve **chair-east** birlikte seçildi. 12 ara değer sonunda üçünün de dünya konumu X yönünde 12 cm değişti. Yalnızca üst nesnenin yerel dönüşümü yazıldı. Geri al, yinele, oynat, başka bir nesne seç, durdur, kaydet ve yeniden aç sırası doğrulandı. Görüntüde yalnız iki koltuk seçili.

İki dilde çıkan sahne dosyasının SHA-256 özeti aynıydı. Oyun kaynakları değişmedi.

```text
d3045cc440bcde49fe85a67c61bee18e64e6db309f899ff23e68984f8c5b2b70
```

## Tekrarlama

1. macOS’ta depo kökünde `npm run test:selection` çalıştır. [Betik](../../scripts/scenes/selection.mjs) üç yeni proje ve ayrı bir editör ortamı oluşturur. Yeni klasördeki `proof` görüntülerini incele.
2. `cargo test --release --locked --features editor --bin luma-engine -- --test-threads=1` ile [ağaç](../../src/editor/level/view/tree/tests.rs), [ortak alan](../../src/editor/level/view/multiple.rs), [dönüşüm](../../src/editor/level/multi.rs) ve [dal](../../src/editor/level/batch.rs) kontrollerini çalıştır. Dar Türkçe ve geniş İngilizce panelde tıklama, yazma ve Enter olayları sınanır.
3. `npm run test:studio` ile diğer editör araçlarını ayrı çalıştır. `node scripts/scenes/selection.mjs --check` yalnız depodaki iki görüntüyü denetler.

Kareler gerçek Metal çizimidir. Giriş olayları programla verildi. Sahne alanı 1920 × 1080, editör karesi 2560 × 1708. Çevrimdışı sayaç canlı hız ölçümü sağlamaz. Bu deneyde bağımsız web oyuncusu, gerçek M1 ve eşlenmiş Unreal görüntüsü sınanmadı. Çoklu seçim sürümlü proje sahnelerine aittir. Eski örneklerin kişisel düzenleme kayıtları tekli kalır.
