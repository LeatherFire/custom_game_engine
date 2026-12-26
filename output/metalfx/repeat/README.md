# H14 · İkinci sunum ve kalite deneyi

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · [İlk tur ve yöntem](../README.md) · [Kullanım](../../../GUIDE.tr.md#metalfx-ara-kareleri)

**Koru’da daha çok görüntü gördük, oyun daha seyrek güncellendi.** MetalFX kapalıyken saniyede yaklaşık 60 görüntü ve 60 oyun adımı, açıkken 80 görüntü ve 40 oyun adımı ölçtük. Hafif sahnede gösterim her iki modda da 120 görüntü/sn düzeyinde kaldı. Bu iki örnek için ekrandaki kare sayısı tek başına oyunun tepkisini açıklamıyor. Tuşa basma ile ekranda karşılığını görme arasındaki gecikmeyi ölçmedik.

## Ekrana gelen gerçek ve ara kareler

[Ölçüm derlemesi](../../../scripts/live/build-metal.mjs) ve [zaman denetimi](../../../scripts/live/pairs.mjs) oyuncunun 1440 × 900 penceresindeki sunumları Metal sürücüsünün bildirdiği zamanlarla eşleştirdi. İki mod da aynı iç çözünürlükte. Kayıt aralığında pencereler örtülme olayı bildirmedi. Sıfır zamanlı sunumlar görülen kare sayısına katılmadı.

Her turda 150 oyun adımı var. Kapalı, açık, açık, kapalı sırasıyla denendi. Küre deneyinde sabit kamerada hareket eden bir küre var. Koru deneyinde kamera ve küre her turda aynı adım dizisini izliyor. Koru 96 çam, 96 eğrelti otu, bir nokta ışığı ve bir spot içeriyor.

| Deney | Mod | Gerçek görülen | Ara görülen | Zamanı 0 / eksik | Gösterim/sn | 3B adım/sn¹ | Oyun süresi / geçen süre | P95 ms² | Gizlenme adımı |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [Küre](present.json) 1 | Kapalı | 149 | 0 | 1 / 0 | 120,00 | 120,02 | 1,000 | 8,33 | — |
| Küre 2 | Açık | 149 | 148 | 1 / 0 | 120,00 | 59,97 | 1,000 | 8,33 | — |
| Küre 3 | Açık | 148 | 148 | 2 / 0 | 120,00 | 60,00 | 1,000 | 8,33 | — |
| Küre 4 | Kapalı | 149 | 0 | 1 / 0 | 120,00 | 119,91 | 1,001 | 8,33 | — |
| [Koru](grove.json) 1 | Kapalı | 148 | 0 | 2 / 0 | 60,00 | 59,76 | 1,004 | 16,67 | — |
| Koru 2 | Açık | 149 | 148 | 1 / 0 | 80,00 | 40,00 | 1,000 | 16,67 | — |
| Koru 3 | Açık | 148 | 148 | 2 / 0 | 80,00 | 40,00 | 1,000 | 16,67 | — |
| Koru 4 | Kapalı | 148 | 0 | 2 / 0 | 59,76 | 59,75 | 1,000 | 16,67 | — |

¹ Gösterim ve adım hızlarında ilk 24 güncellemeyi ısınma için ayırdık. Adım hızı oyunun kendi zamanındadır. Oran 1’e yakınsa oyun saati ölçülen ekran süresine yakın ilerlemiştir.

² Kare sayıları ve gösterimler arası 95. yüzdelik tüm turu içerir. Ekran zamanları sıfırdan büyük ve artan olmalıdır. Görünürlük değişimini ve eksik zamanları kayıtta tuttuk.

MetalFX açık dört koşunun her birinde 148 ara kareye pozitif ekran zamanı geldi. İki başlangıç karesi doğrudan gösterildi. Koru’daki iki açık turda ortalama 80 görüntü/sn ölçülse de gösterimler arası sürenin 95. yüzdeliği yaklaşık 16,67 ms kaldı. Isınma sonrasındaki 250 aralığın her iki turda da 125’i yaklaşık 8,33 ms, 125’i yaklaşık 16,67 ms sürdü.

## Önceki sürümle tam çözünürlükte karşılaştırma

A, [fb3f882](https://github.com/LeatherFire/custom_game_engine/commit/fb3f88212434e9bed2f9231a9c4901643ef7c61b) sürümü. B, [126333f](https://github.com/LeatherFire/custom_game_engine/commit/126333f549d31a21bef7837b2bf84c18a4d5dcb4) sürümü. Oyun içeriği, kamera, 1920 × 1080 çözünürlük, DDGI + SSGI ve yerel yansıma + SSR korundu. Panel, GPU profili ve kare üretimi kapalı. Her hedefte dört sahne, her sahnede ABBA veya BAAB sırasıyla dört tam tur var. Tablodaki süreler sürüm başına 2 × 180 örneğin ortalaması. Son iki sütun 32. sabit karedeki mutlak RGBA farkını 0–255 ölçeğinde gösteriyor.

| İçerik | Metal A → B (ms) | WebGPU A → B (ms) | Metal ort. / en çok | WebGPU ort. / en çok |
| --- | --- | --- | --- | --- |
| Şekiller | 9,22 → 9,31 | 16,57 → 16,56 | 0,000000 / 0 | 0,000000 / 0 |
| Orman | 25,51 → 21,71 | 18,02 → 17,93 | 0,000000 / 0 | 0,000072 / 3 |
| Göl | 27,82 → 28,14 | 20,23 → 20,98 | 0,000208 / 9 | 0,000001 / 1 |
| Çam Geçidi | 27,24 → 32,66 | 23,69 → 25,34 | 0,000078 / 2 | 0,000010 / 1 |

[Metal](quality.json) işlemci ve GPU’nun ardışık süresidir. [Chrome WebGPU](quality-web.json) bir animasyon çağrısı ve GPU kuyruğunun tamamlanması dahil adım süresidir. Bu iki zamanın ölçüm biçimi farklı. Sahneler arası veya platformlar arası hız sıralaması yapılmadı.

Şekiller her iki hedefte de piksel piksel aynı çıktı. Metal’de orman da aynı kaldı. Göl ve Çam Geçidi’nde 8 bit RGBA kanallarında ortalama mutlak fark 0,00021’in altındaydı. On altı görüntüde belirgin bir ayrıntı kaybı görmedik. Bu denetim sabit kareleri kapsıyor. Hareketli kareler [ayrı örneklendi](../README.md#görsel-karşılaştırma).

Çam Geçidi ortalamaları ilk iki turda da yeni sürümde daha yüksek. İkinci turda B’nin iki Metal koşusu 25,87 ve 39,45 ms verdi. Chrome’da B’nin ortalaması A’dan 1,65 ms daha uzun sürdü. Aynı sürümün çalışma sürelerinde de değişim var. Bu sonuçlardan genel bir hızlanma veya tek bir değişikliğe bağlı maliyet çıkarılamaz.

### Metal’de ek tur

Özellikle Çam Geçidi’nin iki denemesi arasındaki farkı incelemek için [aynı 16 kamera turunu](recheck/quality.json) Metal’de bir kez daha çalıştırdık. Her denemede 180 kare vardı. Bu kez eşzamanlı medya işlemlerinin anlık işlemci kullanımını da yaklaşık dört saniye arayla kontrol ettik.

| İçerik | Önceki sürüm (ms) | Önizleme 2 (ms) | Değişen piksel | En büyük kanal farkı |
| --- | ---: | ---: | ---: | ---: |
| Şekiller | 9,06 | 9,09 | 0 | 0 |
| Orman | 17,62 | 17,62 | 4 | 1 |
| Göl | 20,08 | 20,04 | 144 | 1 |
| Çam Geçidi | 20,74 | 21,70 | 9 | 1 |

Çam Geçidi’nde sıra B, A, A, B idi. Tur ortalamaları 20,90, 20,76, 20,72 ve 22,50 ms oldu. İlk 56 saniyede izlenen medya işlemlerinde yük görünmüyordu. 60. saniyeden sonra yük yükseldi. Tabloda son koşuyu da tuttuk. Sürüm başına iki koşu, yaklaşık 1 ms’lik farkın nedenini saptamak için yetersiz.

## Koşullar ve yeniden deneme

Adaptör bağlıydı ve pil %80’di. Güç tüketimi ölçülmedi. Önceki turun arka plan yükü değişkendi. Bu tekrarda iki Metal sunum deneyinin başında diğer medya işlemlerinin anlık işlemci yükü düşüktü. 1080p karşılaştırması sırasında yeniden arttı. Anlık kontrol bütün bir turdaki GPU yükünü vermez. Luma denemelerini sırayla çalıştırdık. Her iki turun verilerini koruduk.

[Yeniden ölçmek için](../README.md#tekrarlama) sonuçları yeni bir klasöre yaz. Buradaki kayıtları tekrar doğrulamak için depo kökünde şu komutları çalıştır.

```sh
node scripts/live/pairs.mjs --check output/metalfx/repeat
node scripts/live/pairs.mjs --check output/metalfx/repeat --grove
node scripts/live/quality.mjs --check output/metalfx/repeat
node scripts/live/quality-web.mjs --check output/metalfx/repeat
node scripts/live/quality.mjs --check output/metalfx/repeat/recheck
```
