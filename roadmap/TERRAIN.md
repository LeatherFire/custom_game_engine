# A01 · Tekrarlanabilir arazi üretimi

**Karar bekliyor.** Aynı başlangıç sayısı ve aynı ayarlar aynı araziyi üretmeli. İlk sahne için bir tarafında çıplak kaya, diğer tarafında orman ve suya inen yamaçlar olan bir dağ vadisi öneriyorum. Önce zemini ve silueti doğrulayalım. Bitkilerin ve suyun yüzeye tam oturması A02’de sınanacak.

| Seçenek | Ne yaparız? | Kazanç ve sınır |
|---|---|---|
| A · Hazır arazi | Mevcut sahne üreticilerini genişletip bütün vadiyi tek bir GLB olarak önceden hazırlarız. | İlk manzaraya en kısa yol. Araziyi değiştirmek için bütün modeli yeniden üretmek gerekir. |
| **B · Parçalı arazi** | Ortak bir üretici dağ sırtlarını, vadileri ve yamaçları belirler. İlk sürümde sınırlı bir alanı birbirine tam oturan parçalara böler ve oyun başlamadan hazırlarız. | Yakın planı ayrıntılı işleyebilir, her parçanın görünürlüğünü ayrı ölçebiliriz. Sınırdaki yükseklik, eğim ve aydınlatmanın eşleşmesini sağlamamız gerekir. |
| C · Canlı üretim | Oyuncu ilerledikçe GPU yeni arazi parçaları üretir. | Çok geniş alanlarda keşif için cazip. Görünürlük, bellek, veri aktarımı ve araziyle temas aynı anda çözülmeli. |

**Önerim B.** [Göl](../scripts/lake-land.mjs), [nehir](../scripts/river-land.mjs) ve [koy](../scripts/sea-land.mjs) için ayrı ayrı yazılmış zemin üretiminden ve mevcut GLB yükleyicisinden yararlanırız. Sadece ortak yükseklik, eğim ve parça sınırı hesabını yeni yazarız. [Rust’taki Terrain](../src/renderer/terrain.rs) yüklenmiş üçgenlerden bir nesnenin görünürlüğünü sınar. Bu işlevi koruruz. Yeni ana kütüphane veya oyun API’si önermiyorum.

[W06’da](../output/water/README.md) göl, nehir ve koyda en uzun GPU aşaması ana kameranın geometri çizimiydi. Araziyi ayrı ölçebilen bir başlangıç bu yüzden değerli. Parça sayısı arttıkça çizim çağrıları da artabilir. Kazancı ölçmeden varsaymayalım.

## B seçilirse ilk kabul koşulları

- Aynı başlangıç sayısıyla iki üretimde yükseklik ve eğimler eşleşir. Farklı sayı vadiyi değiştirir.
- Komşu parçaların ortak kenarlarını ve köşelerini sayısal olarak kontrol ederiz. Yakın ve uzak kamera hareketinde çatlak, ışık çizgisi ve z-fighting ararız.
- Tek parçayı ve bölünmüş sürümü aynı ayrıntıda, aynı rotada Metal ve WebGPU’da karşılaştırırız. Üretim süresi, bellek, ortalama kare süresi ve p95’i ayrı kaydederiz.
- Dünya akışı ve LOD geçişleri daha sonraki aşamaya kalır. İleride C’ye geçmek istersek dünya koordinatlarından parça üreten hesabı çizimden ayrı tutarız.
