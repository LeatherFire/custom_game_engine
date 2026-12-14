# Luma · Orman nehri

**15 Aralık 2026 · [W03](index.html#W03) · B onaylandı ve uygulandı**

Mac’te veya tarayıcıda **N** tuşuyla [Orman Nehri](../game/river.ts) açılır. Su dar geçitte hızlanır, kayaları dolaşır. Köpük akıntıyla taşınır. Akıntı düzlükte yavaşlayınca ağaçların yansıması belirginleşir. [11 saniyelik kayıt](../output/river/river.mp4) · [Ölçümler](../output/river/README.md)

## Değerlendirilen seçenekler

| Seçenek | Su ve köpük | Yansıma ve sınırlar |
| --- | --- | --- |
| A · Sakin dere | Yatak kıvrılır. Su tek yükseklikte kalır. Dalgalar yatağı izler, köpük önceden seçilen kayalarda belirir. | [Göl kamerası](../src/renderer/lake.rs) kullanılabilir. Gerçek bir iniş gösteremeyiz. |
| **B · Eğimli nehir ve akış haritası** | Yüzey yatakla birlikte alçalır. Sabit kayalar ve kıyılar çevresinde yön ve hız önceden hesaplanır. Dalgalar ve köpük bu haritayı izler. | Eğimde ekrandaki yüzeyleri, sakin düzlükte gölün aynasını kullanırız. Yer değiştiren kaya için akış haritasını yenilemek gerekir. |
| C · Canlı sığ su simülasyonu | Yükseklik ve hızı GPU’da küçük hücrelerde güncelleriz. Hareketli engeller suyu saptırabilir. Köpük yerel akışa göre oluşur. | B’deki yansıma yöntemi yine gerekir. Ek hesaplama ve bellek maliyeti var. Kararlılık ve su miktarı ayrıca sınanmalı. |

## Neden B?

İlk nehirdeki kayalar sabit. Akış alanını [yatakla birlikte](../scripts/river-land.mjs) üreterek gerçek eğimi koruyoruz. Her karede sıvı denklemlerini yeniden çözmüyoruz. Rüzgâr durduğunda akıntı sürüyor. Hareketli engeller veya değişen su seviyesi gerekirse C yeniden değerlendirilebilir.

## Gölün hangi parçaları ortak?

[Yansıma kamerası](../src/renderer/lake.rs) düz suda doğru yükseklikte görüntü veriyor. Eğimde aynı kamerayı kullanırsak kıyıdaki kayanın yansıması yerinden kayar. [Nehir gölgelendiricisi](../src/shaders/river.wgsl) eğimde opak görüntünün derinliğini tarıyor. Ekran dışındaki ayrıntılar için çevre ışığına geçiyor. Düzlüğün ilk 2,6 metresinde iki yansımayı harmanlıyor.

[Fresnel ve kırılma](../src/shaders/lake.wgsl) gölle ortak. Suyun derinliği, kıyı ıslaklığı ve sığlık ışığı yerel su yüksekliğini izliyor. Ana kütüphane ve TypeScript API’si değişmedi. Yatak dokuları ve engel geometrisinin [kaynakları](../assets/nature/LICENSE.md) CC0. Akış üreticisi ve su kodu bu proje için yazıldı.

## Doğrulama

- [Yukarıdan](../output/river/top.png) taşların iki yanındaki akış, [yakından](../output/river/bank.png) ıslak kıyı ve sığ su kontrol edildi. Örnekleme aralığı nedeniyle küçük taşların çevresinde akış yaklaşık kalabilir.
- [37 karelik rotada](../output/river/parity.tsv) aynı TS sahnesi Metal ve WebGPU’da düz sudan eğime, sonra geri ve kıyıya taşındı. Geçişte belirgin bir ayna sıçraması görülmedi.
- [Metal ölçümünde](../output/river/metal.txt) su açık, kapalı ve görüş dışındayken yüzey ve yansıma geçişleri sayıldı. [Önceki göl sürümü](../output/river/lake-check.tsv) aynı kameralarda iki platformda yeniden kontrol edildi.
