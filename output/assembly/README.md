# UI10 · Sahne kurma ve çarpışma

29 Aralık 2026 · Apple M3 Pro · [Deneyi tekrarla](#tekrarlama) · [Kullanım](../../GUIDE.tr.md#sahneye-engel-ekleme)

![Regent LX editöründe sahne ağacı, model kartları ve fizik sınırları](metal/fixed.png)

D1 editörü yeni küpü yalnızca geometri olarak ekliyordu. Rapier’in önünde engel yoktu. Artık panelden veya görünümden eklenen küp ve küre sabit gövdeyle başlıyor. Oyun kodu ve eski sahneler aynı şekilde yükleniyor. Mevcut bir nesnede **Ayrıntılar → Çarpışma → Sabit** seçip kaydedin. Hareketli bir fizik nesnesi için **Dinamik** seçin. **Kapalı** çarpışmayı kaldırır.

| İşlem | Sonuç |
| --- | --- |
| İçerikten yerleştirme | Klasör, arama, ızgara, liste, GLB önizlemesi ve açık sahnedeki başvuru sayısı |
| Sahne ağacından seçim | Ayrıntılar açılır. Türkçe ve İngilizce arama, tür simgesi, çarpışma durumu ve sağ tık menüsü kullanılabilir. |
| [Çarpışma görünümü](../../src/editor/level/collision.rs) | Yeşil sabit, mavi dinamik, mor şasi sınırı. [Kapalı nesne](metal/off.png) sayılır ve çizgisiz kalır. Sarı köşeler seçimi gösterir. |
| Oynat ve durdur | Sürüş sırasında araç gösterilir. Durdurunca önceki nesne seçilir, düzenleme kamerası geri gelir. |

## Bir metrelik küp

Sıfırdan oluşturulan TS Regent projesinde editörün **Küp** eylemiyle bir nesne ekledik. Merkezini metre cinsinden `[-2.33, 0.5, -5]` yaptık. Düzenlemeyi geri alıp yineledik, kaydettik ve dosyayı yeniden açtık. Aracın merkezi başlangıçta Z = 4,10 m. Şasi ve küp boyutlarından hesaplanan ilk temasta merkez yaklaşık Z = −2,055 m olur.

| Hedef | Çarpışma | Son Z (m) | Son hız (m/s) | Görüntü |
| --- | --- | ---: | ---: | --- |
| Metal editör | Sabit | −2,050 | ≈ 0 | [Temas](metal/fixed-drive.png) |
| Metal editör | Kapalı | −19,962 | 13,212 | [Geçiş](metal/off-drive.png) |
| Chrome 159 WebGPU | Sabit | −2,050 | ≈ 0 | [Temas](web/fixed.png) |
| Chrome 159 WebGPU | Kapalı | −20,182 | 13,275 | [Geçiş](web/visual.png) |

![WebGPU oyununda sabit küpe temas eden Regent LX](web/fixed.png)

[Metal kaydında](metal/motion.json) her satır kare, X, Z ve ileri hız değerlerini içerir. 120 güncelleme, 1/30 s aralık ve basılı W ile dört saniyeyi sınar. İkinci sürüşte küpün `body` alanı yalnız çalışma kopyasından kaldırıldı. Durdurunca seçim, diskteki dosya ve geri alma denetlendi.

[WebGPU kaydı](web/feedback.json) aynı editör belgesinin ve WASM oyuncusunun özetlerini içerir. Oyun 1152 × 720 çözünürlükte gerçek kare süreleriyle dört saniye eşiğine kadar çalıştı. Bir ön darbe ve kontrol turunda sıfır darbe kaydedildi. Dört görüntüde temas veya geçiş anı görülebilsin diye kameralar ve çekim anları farklıdır. Tablodaki değerler sürüşlerin sonunda alındı. Editör karelerindeki FPS sayıları canlı hız ölçümü olarak kullanılmamalıdır.

## Sınırlar

- Çizgiler düzenleme görünümündeki şekil sınırlarıdır. Şasi kutusu köşe yuvarlamalarını, tekerlekleri veya kapı hareketini göstermez. Modelde **Sabit** seçilirse yerel merkezde 1 × 1 × 1 m kutu eklenir. Boyutları modelin ölçeğine göre düzenlemek gerekir. Ayrıntılı üçgen çarpışması yoktur.
- Küçük resim, tek ikili tamponlu desteklenen GLB dosyalarından geometri ve temel rengi alır. 32 MiB üzerindeki ve kaynak bütçesini aşan dosyalarda simge görünür. Doku, ışık ve animasyonu 3B görünümde inceleyin.
- Deney Regent LX ana sahnesindeki düz zeminde yapıldı. Diğer araçlar aynı D1 fiziğini kullanıyor. Eşlenmiş UE5 ve gerçek M1 doğrulamaları bekliyor.

## Tekrarlama

macOS’ta yeni bir hedef klasör adı seçin. Ağır komutları sırayla çalıştırın.

```sh
npm run test:obstacle -- .tools/kup-deneyi
npm run test:studio
```

[Metal editör deneyi](../../src/editor/level/tests/obstacle.rs) ve [WebGPU deneyi](../../scripts/vehicles/obstacle.mjs) ayrı kopyalarda çalışır. [Model ve lisanslar](../../assets/vehicles/LICENSE.md). Kullanıcının oyunu, kişisel yerleşimi ve çalışma dosyaları bu kayda dahil edilmez.
