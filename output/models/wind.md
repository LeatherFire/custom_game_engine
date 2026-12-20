# Q03-B · Eğrelti otunun yalnız dosya adı değişince

20 Aralık 2026 · [Deney koşulları](../../roadmap/MODEL-CHECK.md) · [Rüzgâr sözleşmesi](../../ARCHITECTURE.md#bitkilerin-rüzgâra-tepkisi)

**Bulgu** — İçerik değişmeden `fern.glb` yerine `specimen.glb` adı verildiğinde esinti ve bitki ayrıntı düzeyleri kayboluyor. Uzakta aynı model gereksiz üçgen de çizdirebilir. Q03-B bu bağımlılığı ölçüyor. Dosyaya veya sınıflandırıcıya otomatik müdahale etmiyor.

## Tek dosya, iki ad

[Depodaki eğrelti otu](../../assets/nature/fern.glb) Poly Haven’ın Fern 02 çalışmasından Luma için uyarlanmıştır. [Kaynak ve lisans](../../assets/nature/LICENSE.md) Rob Tuytel ve Rico Cilliers, CC0 1.0. Bu bir **ek kontrol**, 12 yeni modelin dışında. Deneyde 1.762.540 baytlık tek veri kullanıldı. SHA-256 özeti `407ce3bc7cb8f195c613fd888852bbb8b60702686ae0c5843b606f5fb7d7bdb5`.

İki düğümde toplam 2.225 köşe ve 3.200 üçgen var. En yüksek yerel Y koordinatı 0,397184 m. `fern_02` malzemesi çift yüzlü, 0,41 eşikli alfa maskesi kullanıyor. Metal, vernik ve geçirgenlik katsayıları sıfır. Model iskeletsiz.

| Ölçüt | fern.glb | specimen.glb |
|---|---:|---:|
| Adın seçtiği rüzgâr | Frond | Kapalı |
| En büyük ana eğilme katsayısı | 0,132854 | 0 |
| İlk ayrıntı düzeyi, üçgen | 3.200 | 3.200 |
| Bitki yolu, dört ek düzey | 3.128 → 2.969 → 2.652 → 2.276 | Üretilmiyor |
| En uzak düzey, üçgen | 2.276 | 3.200 |

[CPU deneyi](../../src/wind.rs) dosyayı bir kez çözer, aynı geometriye iki dosya adının seçtiği tepkiyi uygular. Kök dünya merkezinde, dönüş ve ölçek birim. 0’dan başlayarak 1/60 saniye arayla 180 örnekte esintinin X ve Z bileşenlerinin vektör uzunluğu ölçülür. Bu katsayı, [köşe programındaki](../../src/shaders/geometry.wgsl) yükseklik, dal ve yaprak hareketinden önce gelir. Santimetre, ekran farkı veya FPS ölçümü değildir.

## Neden?

1. [Yükleyici](../../src/assets.rs) yaprak önkoşullarını denetlerken [dosya adının ilk sözcüğüne](../../src/wind.rs) göre bir tepki arar. İçteki `fern_02` adı tek başına rüzgârı açmaz. Bir çit de aynı alfa maskesini kullanabilir.
2. Bitki seçilmişse [çizici](../../src/renderer.rs) ana kamera ve güneş gölgelerine ortak eğilme verisi sağlar. [Bitki LOD](../../src/lod.rs) değişmeyen köşeler üzerinde farklı üçgen dizileri üretir. Önceki [ayrıntı deneyi](../lod.txt) aynı sayıları verir.
3. Tür bulunmazsa [sabit geometri LOD](../../src/lod/rigid.rs) denenir. Bu eğrelti otunda opak malzeme olmadığından yöntem uygulanamaz. Uzak düzeydeki 924 üçgen farkı, diğer ayıklamalardan önceki model başına potansiyel farktır. Ağaçlarla sınırlı uzak görüntü kartı bu örnekte kullanılmaz.

## Tekrarlama

```sh
shasum -a 256 assets/nature/fern.glb
cargo test --release --locked --offline --lib q03_fern_name -- --nocapture
```

## Sonraki seçenekler

Bugün bu içerikte rüzgâr isteniyorsa `fern` ön ekini korumak yeterli. C seçeneği görüşülürken tercihim, özgün dosyayı değiştirmeden kaynak özetiyle eşlenmiş ve kullanıcı tarafından doğrulanmış bir bitki türü, kök ve yükseklik kaydı. Malzeme adı bir öneri sağlayabilir. Yanlış bir tahmin harekete ek olarak gölgeleri, ayrıntı ve seçim davranışını da etkiler. Belirsiz modellerde otomatik hareket açılmamalı. Geçiş deneyi mevcut projelerin seçimini korumalı, açık tür kaydı olan modelde iki ad aynı sonucu vermeli ve çift yüzlü maskeli bir çit sabit kalmalı.
