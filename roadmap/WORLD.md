# Büyük sahne ve açık dünya

## B01 · Genel sahne LOD’u

**Seçim bekliyor.** Yakındaki modele dokunmadan, uzaktaki sabit nesnelerde kaç üçgen çizeceğimizi ekrandaki görünür farkla sınırlamak istiyoruz. İlk sınama sahnesi [Dağ Vadisi](../output/contact/README.md), ilk aday kıyıdaki taş kümeleri. İkinci sınama, taşlardan farklı bir silueti ve malzeme sınırları olan statik glTF modeli.

| Seçenek | Yaklaşım | Kazanç ve sınır |
|---|---|---|
| A · Elle hazırlanan modeller | Her mesafe için ayrı model hazırlarız. | Sanatçı biçimi denetler. Yeni varlık başına üretim ve bakım gerekir. |
| **B · Otomatik nesne LOD’u** | Mevcut bitki sadeleştiricisini opak, sabit nesnelere genişletiriz. Her görünümde ekrandaki sapma tahminine göre ayrıntı seçeriz. | Tek modelle çalışır. İlk yükleme, ek indis belleği, keskin hatlar ve farklı malzemelerin birleşim yerleri ölçülmeli. |
| C · Parça bazlı LOD | Her büyük modeli bağımsız sadeleşen bölgelere ayırırız. | Aynı nesnenin yakın ve uzak uçları farklı ayrıntıda kalabilir. Sınır çatlakları, geçişler, bellek ve çizim düzeni için daha kapsamlı çalışma gerekir. |

**Önerim B.** [Bitki LOD kodu](../src/lod.rs) zaten mevcut köşeleri, farklı indis aralıklarını ve ekrandaki boyuta bağlı kararlı geçişleri kullanıyor. Yeni bir sistem kurmadan hangi parçaların taş ve yapı gibi modellere uyduğunu sınayabiliriz. [A01 arazi parçaları](TERRAIN.md) görünürlük için var. Bu adımda arazi ağını değiştirmeyiz.

### B seçilirse nasıl sınayacağız?

- En yakın görünümde özgün geometriyi koruruz. UV dikişlerini, sert kenarları, temas noktalarını ve malzeme sınırlarını bozan seviyeleri eleriz. Güvenilir sonuç alamadığımız modellerde tam ayrıntı kalır.
- Tam ayrıntı ve otomatik LOD ile aynı yaklaşma, uzaklaşma ve yatay kamera hareketini kaydederiz. Siluet, renk, gölge, yansıma ve ardışık kare farklarıyla birlikte [zemin temasını](../scripts/check-valley-contact.mjs) da sınarız.
- Metal ve WebGPU’da üçgen ve çizim sayılarını, yükleme süresini, kare süresini ve erişilebilen bellek ölçülerini karşılaştırırız. Kazancı ölçmeden FPS sözü vermeyiz.

B02 bölgesel yükleme ve boşaltma, B03 uzak koordinatlarda kararlılık için ayrı kararlar alınacak. Bu seçim ana kütüphane, gölge tekniği veya oyun API’si değişikliği içermiyor.
