# İç mekânlar ve yerel gölgeler

## I01 · İki farklı aydınlatma koşulu

Kullanıcı B’yi seçti. Gün ışığı alan bir yaşam alanını ve bağımsız armatürlerin aydınlattığı ikinci bir odayı kur. Her odaya iki kamerayla bak. Aynı nesnelerin farklı konumları, gün ışığında ve lamba ışığında aynı malzemeler çalışmalı. Kaynaklar ve üretim kodu depoda kalmalı. Yerleşimi, ışığı ve malzemeyi incelemek için motorun normal yollarını kullan. Model yerleştirme ve tek adımda geri alma editörde de çalışmalı.

## L09 · Yerel ışık gölgeleri

İlk Plak Odası denemesinde ışıklar mobilyaları aydınlattı. L08’de lambayla yüzey arasına giren nesne ışığı kesmiyordu. Bu nedenle kullanıcı L09 için **B** ve oyun API’si için **P1** seçti.

| Seçenek | Sonuç |
| --- | --- |
| A | Yalnız spot ışıkları. Bir spot için tek görünüm yeterli. Masa lambası gibi her yöne ışık veren kaynakların gölgeleri eksik kalır. |
| B · onaylandı | Spot ve nokta ışıkları için Metal ve WebGPU’da ortak gölge atlası. Değişmeyen yüzler tekrar kullanılır. Güneşin kademeli haritaları ayrı kalır. |
| C | Bu adımı ertele. I01 görüntülerini ve ölçümlerini mevcut ışık sistemiyle sakla. |

P1 ile `scene.pointLight` ve `scene.spotLight` için isteğe bağlı `shadow: true` kullanılır. Rust ve native editörde aynı tercih bulunur. Eski oyunlar ve kayıtlar gölgeyi kendiliğinden açmaz. P2 yalnız editörde bir deney olarak değerlendirildi. GI yöntemi korunur.

Önce I01’deki iki ışık koşulunu kaydet. Sonra sahne adına bağlı karar olmadan tek nokta kaynağının altı yönünü, spot sınırını, önbelleği, hareketi, kaldırmayı, uzak koordinatı ve atlas kapasitesini doğrula. Aydınlatma değişikliği ile geometrinin değişmesini ayır. Tam kalite, eş kamera ve eş çözünürlükteki görüntü ve süreleri ayrı raporla.
