# Ormanda görüntü ve kare maliyeti

14 Aralık 2026 · P09 · Apple M3 Pro · macOS 26.6 · 1920 × 1080 · Metal · Quality

**Yoğun ormanda altışar turun ortalaması 46,0 FPS’ten 48,6 FPS’e çıktı.** Kamera turunda ekran dışında kalan 40.397.853 bitki üçgeni daha erken elendi. 60 FPS için hâlâ yaklaşık 3,91 ms kazanmak gerekiyor.

[Metal karesi](nature.png) · [WebGPU karesi](playwright/nature.png) · [30 turun ham süreleri](forest-timing.tsv) · [Kare başına renk ve hareket farkları](forest-frames.tsv)

![Rüzgârlı çam ormanında sabit kamera, Metal](nature.png)

## Ne değişti?

- [Gölge filtresi](../src/shaders/lighting.wgsl) bağımsız doku okumalarını dört tanesi arka arkaya gelecek şekilde düzenliyor. Engelleyici aramasında 12, gölgenin yumuşaklığına göre 8 veya 20 karşılaştırma korunuyor. Konumlar, eğim düzeltmesi, toplama sırası ve kademeler aynı.
- [Ağaç parçaları](../src/renderer/tree_ranges.rs) yüklemede sekiz ardışık üçgen grubuna ayrılıyor. Kamera için yalnızca son görünür gruba kadar çiziyoruz. Her grubun sınırına rüzgâr payı ekleniyor. Hareket gölgeleri, dolaylı ışık ve yansımalar bütün geometriyi kendi kurallarıyla işlemeye devam ediyor.
- Daha az sayıda ışık örneği, daha küçük gölge haritası veya daha düşük çözünürlük kullanılmadı. Gölge kameralarında da grup eleme, ekran ışığı okumalarını dörtlü gruplama ve sıfır ağırlıklı sondaları koşulla atlama denemeleri düzensiz veya çok küçük sonuçlar verdi. Bu üç deney sürüme alınmadı.

## Hız testi

A sürümü `8955efc`. B yalnızca gölge filtresinin işlem sırasını değiştiren ara deneme. Z iki değişikliğin birlikte çalıştığı sürüm. Her tur ayrı süreçte 32 ısınma ve 180 zamanlanmış kareden oluştu. Aynı TS paketi, kamera yolu ve sabit zaman adımı kullanıldı. Her kare sonunda CPU, GPU’yu bekledi. İlk yükleme ve pencere sunumu hariç. Adaptör bağlı, pil %40–42, sistemin bir dakikalık yük ortalaması 3,37–5,19. Diğer işlemler sabitlenmedi.

| Sahne | Sürüm başına kare | Ortalama ms A → Z | p95 ms A → Z | FPS A → Z |
|---|---:|---:|---:|---:|
| Orman | 1.080 | 21,73 → 20,58 | 28,94 → 24,22 | 46,0 → 48,6 |
| Çam sırtı | 360 | 19,49 → 19,06 | 24,15 → 22,88 | 51,3 → 52,5 |
| Küp ve küre | 360 | 10,55 → 10,40 | 13,05 → 13,06 | 94,8 → 96,2 |
| Cam atölyesi | 360 | 15,46 → 14,76 | 20,86 → 18,78 | 64,7 → 67,8 |

FPS, kare sayısının toplam saniyeye bölümüdür. p95 tüm karelerin sıralı sürelerinden en yakın üst sıra ile hesaplandı. Ortalama orman kare süresi %5,29 kısaldı. İlk A turu 24,60 ms ile yavaştı. Bu tur dahil altışar tur ortalamasının ortancası 21,21 → 20,52 ms, düşüş %3,25. En yavaş kare ormanda 42,94 → 47,65 ms, çam sırtında 39,50 → 69,24 ms. Tekil gecikmeler sürüyor. Ormanda 16,67 ms sınırını 1.069 → 1.050 kare aştı. Önceki paketin 41,8 FPS ölçümü farklı koşullarda alındı ve bu hesaba dahil edilmedi.

- `off` · Ayrıntılı GPU zamanlaması kapalı. Orman sırası A Z Z A Z A A Z. Çam sırtı ve atölye Z A A Z, temel sahne A Z Z A.
- `verify` · Ayrı orman tekrarı Z B A A B Z, GPU zamanlaması kapalı. A 21,18 ms, B 20,60 ms, Z 20,52 ms. Üstteki orman satırı `off` ve `verify` içindeki A ve Z turlarının tamamını kapsıyor.
- `prof` · A Z Z A sırasıyla iki tur. Zamanlama açıkken aydınlatma 4,43 → 3,65 ms, geometri 4,58 → 4,61 ms. Geçişler örtüşür. Bu süreler toplanmaz ve tablodaki FPS’e dahil edilmez. Gönderilen kamera üçgenleri tur başına 243.932.416 → 203.534.563 (%16,56 azalma). Güneş için her iki sürümde 436.663.459. Daha az üçgenin tek başına kare süresine katkısı küçük. En net fark aydınlatmada.

## Görüntü testi

[Metal derinlik testi](../src/renderer/shadow_test.rs) rüzgâr, kamera ve TAA örnekleri değişirken 16 karede ağaç elemesini açıp kapattı. 640 × 360 kamera derinliğinin ve üç güneş haritasının tüm baytları eşleşti. 4.261.824 kamera üçgeni atlandı. Bu sınama yalnızca geometri elemesini ayırır.

İki değişiklik birlikteyken 32. karede ormanda ortalama mutlak RGB farkı 255 üzerinden 0,00102, en büyük tek kanal farkı 7. [Hareketli ışık testinde](../examples/light_motion.rs) 640 × 360 çözünürlükte üç sahnenin toplam 108 karesi karşılaştırıldı. Ormanda RGB farkı 0,001125, ardışık kare farklarındaki ortalama sapma 0,002038 oldu.

Her platformda aynı 37 orman karesi ayrıca 1080p’de ölçüldü. `forest-frames.tsv` içindeki `metal` ve `web` eski ve yeni sürümleri aynı platformda, `cross` yeni sürümde iki platformu karşılaştırır. Her grup küp ve küre, fener, orman ve cam atölyesini kapsar. Eski kayıt P08’in ufuk düzeltmesi sonrasındaki 5.230 fark içeren turudur. Kamera rotası birebir eşleşti.

| Orman · 76.723.200 piksel konumu | RGB ortalama fark /255 | Ardışık fark /255 | Herhangi bir kanalda fark > 3 | En yüksek fark |
|---|---:|---:|---:|---:|
| Metal A → Z | 0,001542 | 0,002261 | 3.770 | 54 |
| WebGPU A → Z | 0,002025 | 0,003243 | 3.702 | 40 |
| Z · Metal ve WebGPU | 0,075552 | 0,141291 | 1.448 | 119 |

Ortalama sapmalar düşük. İnce kenarlarda ve kamera kesmesinde yerel farklar var. Örneğin Metal’de 29. karede (223, 708) konumunda kanallardan biri 54 değişti. Aynı noktada önceki sürümün farklı koşularında da değişim görülmüştü. Sonuçlar her pikselin aynı kalacağını garanti etmiyor.

## Tekrarlama

```sh
npm run build
cargo build --locked --release
target/release/luma-engine --scene nature --bench-frames
target/release/luma-engine --scene nature --bench-frames --profile
cargo test --locked --release --lib tree_ranges_preserve_camera_and_sun_depth -- --ignored --nocapture
npm run test:render
npm run test:platform
```

Her sürümde aynı dosyalar ve çözünürlükle çalıştırın. `light_motion` örneğini eskisinde `--record`, yenisinde aynı dizinle `--compare` kullanarak çalıştırın. 1080p eşlemesi için `platform_check --compare` aracına aynı platformun eski ve yeni karelerini sırasıyla `metal` ve `web` alt klasörlerinde verin. M1 MacBook performansı ve UE5 görsel kabulü ayrı değerlendirilir.
