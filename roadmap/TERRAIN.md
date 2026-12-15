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

**Onaylandı ve uygulandı.** [Aynı kamerada önce ve sonra](../output/contact/README.md) · [Metal turu](../output/contact/bank.mp4)

1. Çamların 16 taban noktasını ve kaya kümelerindeki dört taşın her birinden 12 noktayı tarıyoruz. Çam kökleri zeminin üstünde kalırsa veya taşlardan biri fazla gömülürse yeni yön ve komşu konumlar aranıyor.
2. Kıyıdaki çakıl, çalı, ot ve eğreltileri suya göre yükseklik ve eğime göre dağıttık. [Nehir](../output/contact/river.txt) yatağındaki 80 sabit taşın tamamında temas bulundu. Akış verisini yeniden üretip karşılaştırdık, mevcut dosya aynen kaldı.
3. Metal ve WebGPU’da toplam 74 kare çifti kaydedildi. [Vadi ölçümünde](../output/contact/summary.tsv) aynı rotanın ortalama kare süresi ek ayrıntılarla Metal’de 1,30 ms ve WebGPU’da 0,52 ms arttı.

Yerleşimi mevcut yükseklik örnekleyicisi ve GLB’lerden çıkardığımız küçük taban tablolarıyla genişlettik. Bu statik sahne için çalışma anında fizik motoru çalıştırmaya gerek kalmadı. Oyun API’si ve su tekniği değişmedi. [B01](WORLD.md) ile aynı taşların uzak ayrıntı seviyeleri de sınandı.
