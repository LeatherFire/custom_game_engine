# Luma · Deniz kıyısı

**15 Aralık 2026 · [W04](index.html#W04) · B onaylandı ve uygulandı**

**D** ile [Ege Koyu](../game/sea.ts) açılır. Su kumsala yayılır, geri çekilince parlak bir iz kalır. [13 saniyelik kayıt](../output/sea/sea.mp4) · [Ölçümler](../output/sea/README.md). Açık okyanus ve ufka kadar çok ölçekli dalgalar [W05](index.html#W05) kapsamında.

| Seçenek | Kıyıdaki görünüm | Beklenen maliyet ve sınır |
| --- | --- | --- |
| A · Hazır dalga hareketi | Deniz yüzeyi yükselip alçalır. Köpük, suyun kumla kesiştiği çizgiyi izler. | En düşük. Kayaların arkasındaki geri akış ve köpük kolayca tekrar eder. |
| **B · Kıyıda canlı su** | Açıkta dalgaların şeklini formüllerle üretiriz. Sahile yakın dar bir alanda suyun yüksekliğini ve hangi yöne aktığını hesaplarız. Köpük akıntıyla dağılır. Kum su çekildikten sonra yavaşça kurur. | Orta. Kıyıda ek GPU hesabı gerekir. Kırılmayı köpük ve ince sıçramalarla gösteririz. Dalga tepesi kendi üzerine kapanamaz. |
| C · Kıvrılıp devrilen dalgalar | B üzerine, dikleşen tepelerde öne kıvrılan ayrı bir su yüzeyi ve suya çarpınca dağılan damlalar ekleriz. | En yüksek. Büyük dalgada belirgin fark yaratır. Kıvrımın ana yüzeye bağlandığı noktalarda çatlak ve titreşim riski artar. |

**Karar B.** Bu koyda asıl görsel kazanç her dalganın sahile farklı ulaşması, çekilen suyla gelen dalganın karşılaşması ve ıslak kumun bir sonraki dalgaya kadar değişmesi. Kamera büyük bir dalganın içinden bakacaksa C daha uygun.

## Ortak su kodu ve teknik dayanaklar

- [Gölün ışık kırılması ve derinliğe bağlı rengi](../src/shaders/lake.wgsl) sığ kumun görünmesi ve derinde rengin koyulaşması için başlangıç sağlar. Gölde dalga yüzeyin ışığı yansıtma yönünü değiştiriyor. Denizde yüzeyin kendisi de hareket etmeli.
- [Nehirdeki köpük ve ekran yansıması](../src/shaders/river.wgsl) uyarlanabilir. Kıyıda akış yönü değiştiğinden sabit hız haritasının yerini anlık hız alır. Yükselen dalgalarda gölün düz aynasını kullanmayız. Ekran dışındaki kayaların yansıması eksilebilir.
- [Mevcut ıslaklık](../src/shaders/geometry.wgsl) anlık su seviyesine bakıyor. B ve C için kumun ıslaklığını sahnedeki konumuna göre saklarız. Kamera döndüğünde izler kaybolmamalı.

Mevcut Rust ve wgpu çizicisi genişletildi. TypeScript komutları ve ana kütüphaneler korundu. Teknik dayanaklar [NVIDIA'nın geometrik dalga anlatımı](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-1-effective-water-simulation-physical-models), [Chentanez ve Müller’in sığ su ve parçacık çalışması](https://diglib.eg.org/server/api/core/bitstreams/091a537c-9e50-4e89-a784-e93b06c30ddc/content) ve [Thürey ve ekibinin kıvrılan dalga yöntemi](https://cgl.ethz.ch/Downloads/Publications/Papers/2007/Thue07b/Thue07b.pdf). Projede var olan [CC0 bitki ve kaya modelleri](../assets/nature/LICENSE.md) yeniden kullanıldı. Kum dokuları ve dalga hesabı bu proje için üretildi.

## C için hazır olanlar

[Hücre verisi](../src/shaders/swell.wgsl) dalga önü şiddetini, yüksekliği, yönü ve damlaların çıkış verisini taşıyor. [Sığ su hesabı](../src/shaders/surf.wgsl) kameradan bağımsız. Şu anda bu veriler [köpüğü ve sıçramaları](../src/shaders/sea.wgsl) besliyor. C ileride seçilirse aynı cepheden ikinci bir yüzey uzatmak, kıvrımın bağlantısını korumak ve suya çarpmasını hesaplamak gerekecek.

## Nasıl kontrol edildi?

1. [Metal’de 810 kare](../output/sea/solver.txt) boyunca iki yönlü akış, kayalar, köpük ve ıslaklık sınandı. [Kıyı kaydı](../output/sea/swash.png) aynı kum şeridini 11,4 saniye izliyor.
2. [37 eşlenmiş kare](../output/sea/parity.tsv) kamera açılıştan dalgalara ve kuşbakışına ilerlerken, geri dönerken ve kuma yaklaşırken Metal ve WebGPU sonuçlarını karşılaştırıyor.
3. [Sabit kameralar](../output/sea/metal.txt) ve [kamera turu](../output/sea/tour.tsv) su açık ve kapalıyken ayrı ölçüldü. Her açıda 1080p60 henüz sağlanmadı.
