# Luma · Deniz kıyısı

**15 Aralık 2026 · [W04](index.html#W04) · Seçim bekleniyor**

İlk sahne için varsayımım, iki yanında kayalar olan kumlu bir koy ve orta boy dalgalar. Kamera suya yakın. Bir dalga kumun üzerinde ince bir tabaka hâlinde ilerlesin, kayanın iki yanından geçsin. Su çekilince yerde gökyüzünü yansıtan ıslak bir iz kalsın. Açık okyanus ve ufka kadar çok ölçekli dalgalar [W05](index.html#W05) kapsamında.

| Seçenek | Kıyıdaki görünüm | Beklenen maliyet ve sınır |
| --- | --- | --- |
| A · Hazır dalga hareketi | Deniz yüzeyi yükselip alçalır. Köpük, suyun kumla kesiştiği çizgiyi izler. | En düşük. Kayaların arkasındaki geri akış ve köpük kolayca tekrar eder. |
| **B · Kıyıda canlı su** | Açıkta dalgaların şeklini formüllerle üretiriz. Sahile yakın dar bir alanda suyun yüksekliğini ve hangi yöne aktığını hesaplarız. Köpük akıntıyla dağılır. Kum su çekildikten sonra yavaşça kurur. | Orta. Kıyıda ek GPU hesabı gerekir. Kırılmayı köpük ve ince sıçramalarla gösteririz. Dalga tepesi kendi üzerine kapanamaz. |
| C · Kıvrılıp devrilen dalgalar | B üzerine, dikleşen tepelerde öne kıvrılan ayrı bir su yüzeyi ve suya çarpınca dağılan damlalar ekleriz. | En yüksek. Büyük dalgada belirgin fark yaratır. Kıvrımın ana yüzeye bağlandığı noktalarda çatlak ve titreşim riski artar. |

**Önerim B.** Bu koyda asıl görsel kazanç her dalganın sahile farklı ulaşması, çekilen suyla gelen dalganın karşılaşması ve ıslak kumun bir sonraki dalgaya kadar değişmesi. Kamera büyük bir dalganın içinden bakacaksa C daha uygun.

## Mevcut motordan neyi kullanalım?

- [Gölün ışık kırılması ve derinliğe bağlı rengi](../src/shaders/lake.wgsl) sığ kumun görünmesi ve derinde rengin koyulaşması için başlangıç sağlar. Gölde dalga yüzeyin ışığı yansıtma yönünü değiştiriyor. Denizde yüzeyin kendisi de hareket etmeli.
- [Nehirdeki köpük ve ekran yansıması](../src/shaders/river.wgsl) uyarlanabilir. Kıyıda akış yönü değiştiğinden sabit hız haritasının yerini anlık hız alır. Yükselen dalgalarda gölün düz aynasını kullanmayız. Ekran dışındaki kayaların yansıması eksilebilir.
- [Mevcut ıslaklık](../src/shaders/geometry.wgsl) anlık su seviyesine bakıyor. B ve C için kumun ıslaklığını sahnedeki konumuna göre saklarız. Kamera döndüğünde izler kaybolmamalı.

Bu öneri mevcut Rust ve wgpu çizicisini genişletir. Yeni bir ana kütüphane ya da TypeScript komutu önermiyorum. Teknik dayanaklar [NVIDIA'nın geometrik dalga anlatımı](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-1-effective-water-simulation-physical-models), [Chentanez ve Müller’in sığ su ve parçacık çalışması](https://diglib.eg.org/server/api/core/bitstreams/091a537c-9e50-4e89-a784-e93b06c30ddc/content) ve [Thürey ve ekibinin kıvrılan dalga yöntemi](https://cgl.ethz.ch/Downloads/Publications/Papers/2007/Thue07b/Thue07b.pdf). Bu aşamada dışarıdan kod veya varlık alınmadı.

## Seçimden sonra nasıl sınayalım?

1. Aynı kıyıyı kum hizasından ve yukarıdan üç dalga boyunca izle. Köpük kayaların içinden geçmemeli. Geri çekilen suyun izi, kamera dönüp geri geldiğinde aynı yerde kalmalı.
2. Açık deniz ile kıyının birleştiği yerde ani yükseklik değişimi, çift köpük çizgisi ve titreşim ara. Aynı hareketi Metal ve WebGPU’da karşılaştır.
3. 1080p Quality profilinde panel kapalıyken kıyıya ve açığa bakan kameralarda su açık ve kapalı kare sürelerini karşılaştır. [Nehir turunda](../output/river/README.md) M3 Pro’da su 3,44 ms ekledi. Deniz henüz ölçülmedi. 60 FPS için toplam kare bütçesi 16,67 ms.
