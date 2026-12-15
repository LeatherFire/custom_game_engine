# A01 · Tekrarlanabilir arazi üretimi

**B onaylandı ve uygulandı.** [Dağ Vadisi ve ölçümler](../output/valley/README.md) · [Metal kaydı](../output/valley/valley.mp4). Aynı tohumla üretilen konum ve eğimler eşleşti. Dağ Vadisi, kayalık yamaçlar ve ormanın arasında uzanan bir göl içeriyor. Bitkilerin ve suyun yüzeye tam oturması A02’ye bırakıldı.

| Seçenek | Ne yaparız? | Kazanç ve sınır |
|---|---|---|
| A · Hazır arazi | Mevcut sahne üreticilerini genişletip bütün vadiyi tek bir GLB olarak önceden hazırlarız. | İlk manzaraya en kısa yol. Araziyi değiştirmek için bütün modeli yeniden üretmek gerekir. |
| **B · Parçalı arazi** | Ortak bir üretici dağ sırtlarını, vadileri ve yamaçları belirler. İlk sürümde sınırlı bir alanı birbirine tam oturan parçalara böler ve oyun başlamadan hazırlarız. | Yakın planı ayrıntılı işleyebilir, her parçanın görünürlüğünü ayrı ölçebiliriz. Sınırdaki yükseklik, eğim ve aydınlatmanın eşleşmesini sağlamamız gerekir. |
| C · Canlı üretim | Oyuncu ilerledikçe GPU yeni arazi parçaları üretir. | Çok geniş alanlarda keşif için cazip. Görünürlük, bellek, veri aktarımı ve araziyle temas aynı anda çözülmeli. |

**B’nin uygulanışı.** [Göl](../scripts/lake-land.mjs), [nehir](../scripts/river-land.mjs) ve [koy](../scripts/sea-land.mjs) için ayrı ayrı yazılmış zemin üretiminden ve mevcut GLB yükleyicisinden yararlandık. Ortak yükseklik, eğim ve parça sınırı hesabını ekledik. [Rust’taki Terrain](../src/renderer/terrain.rs) yüklenmiş üçgenlerden bir nesnenin görünürlüğünü sınar. Bu işlevi koruduk. Yeni ana kütüphane eklemedik ve TypeScript oyun API’sini değiştirmedik.

[W06’da](../output/water/README.md) göl, nehir ve koyda en uzun GPU aşaması ana kameranın geometri çizimiydi. Bu nedenle [ana kameranın arazi çizimlerini](../output/valley/terrain.tsv) ayrıca saydık. Üçgen sayısı %63,35 azaldı. Çizim çağrıları arttı ve Metal’de ortalama kare süresi 0,57 ms kısaldı.

## B için kabul koşulları

- Aynı başlangıç sayısıyla iki üretimde yükseklik ve eğimler eşleşir. Farklı sayı vadiyi değiştirir.
- Komşu parçaların ortak kenarlarını ve köşelerini sayısal olarak kontrol ederiz. Yakın ve uzak kamera hareketinde çatlak, ışık çizgisi ve z-fighting ararız.
- Tek parçayı ve bölünmüş sürümü aynı ayrıntıda, aynı rotada Metal ve WebGPU’da karşılaştırırız. Üretim süresi, bellek, ortalama kare süresi ve p95’i ayrı kaydederiz.
- Dünya akışı ve LOD geçişleri daha sonraki aşamaya kalır. İleride C’ye geçmek istersek dünya koordinatlarından parça üreten hesabı çizimden ayrı tutarız.

## A02 · Arazi, bitki ve su birleşimi

**Öneri, onay bekliyor.** [A01](../output/valley/README.md) arazi parçalarının kenarlarını sınadı. Bir ağacın veya kayanın merkezindeki tek bir yükseklik örneği, eğimli zeminde bütün tabanının temas ettiğini göstermez.

1. Ağaç gövdeleri ve kaya kümeleri için tabanın birkaç noktasında gerçek yüzey yüksekliğini ölçelim. Havada kalan, aşırı gömülen veya dik yamaçta tutunamayan örnekleri raporlayalım.
2. Kıyıda su derinliği ve eğime göre ot, çalı, çakıl ve kaya dağılımını iyileştirelim. Orman Nehri’nde sabit kayalarla yatak temasını kontrol edelim. Yatak veya sabit kaya değişirse akış verisini yeniden üretelim.
3. Zemin ve su kesişimini yakın planda ve hareket halinde Metal ve WebGPU’da sınayalım. Aynı kamera turunda yükleme ve kare süresi farkını kaydedelim.

Yeni su tekniği, arazi akışı ve oyun API’si bu önerinin dışında kalıyor.
