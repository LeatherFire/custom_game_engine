# Luma · Göl ve kıyı

**14 Aralık 2026 · [W01](index.html#W01) · C onaylandı ve [W02](index.html#W02) uygulandı**

[Metal kaydı](../output/lake/lake.mp4) · [Ölçümler ve sınırlar](../output/lake/README.md) · [Çizim sırası](../ARCHITECTURE.md#orman-gölü)

Kullanıcı C seçeneğini, kıyı ve su optiğinin tamamını istedi. İlk sahne tek su seviyeli gölü kapsıyor. İlk tasarımdaki çevre haritası yedeği kadraj kenarında farklı bir manzara gösterdi. Uygulamada dalganın büktüğü ışın görüntü dışına çıkarken aynı kameranın düz yansımasına geçiliyor. Nehir, deniz ve okyanus için teknik seçim açık.

İlk sahne önerisi tek su seviyeli, hafif rüzgârlı bir orman gölü. Kamera kıyıda, suyun üstünde. Ayak ucumuzdaki çakılları görebilelim. Başımızı kaldırınca karşı kıyıdaki ağaçlar göle yansısın. Hafif esinti hem dalları hem de sudaki görüntülerini hareketlendirsin.

## Karşı kıyıyı nasıl yansıtalım?

| Seçenek | Kamerayı hareket ettirdiğimizde | Maliyet |
|---|---|---|
| A · Ekran yansıması | Yakın ayrıntılar iyi görünür. Kadrajdan çıkan ağaçların yansıması sönebilir. Luma’nın [mevcut araması](../src/screen/indirect.wgsl#L79) en fazla 20 m uzanır. | Mevcut görüntüden örnek alır. Sahneyi ikinci kez çizmez. |
| B · Yerel çevre haritası | Kadraj dışını da içerir. [Tek noktadan çekim](../src/reflections.rs#L14) yakın kayaları yürürken yanlış yerde gösterebilir. [Mevcut çekimde](../src/renderer.rs#L792) bitki geometrisi rüzgârla güncellenmez. | Altı yönün çekimi yenilendiğinde maliyetlidir. Aradaki karelerde kayıt kullanılır. |
| **C · Göl için aynalanmış kamera** | Aynı anda göle ters açıdan bakan bir kamera karşı kıyıyı çeker. Düz suda ağaçlar ana kadrajdan çıksa bile yansımaları doğru yerde kalabilir. | Göl görünürken bir ek görünüm çizilir. Yoğun ormanda maliyeti özellikle ölçülmeli. |

**Karar C.** Su düzlemine göre aynalanmış görünümde su ve su altında kalan geometri dışarıda kalır. Rüzgâr, güneş ve zaman ana kamerayla aynıdır. İnce dalgalar yansımanın yönünü hafifçe değiştirir. İlk karşılaştırma tam çözünürlükte yapıldı. [Epic’in düzlemsel yansıma karşılaştırması](https://dev.epicgames.com/documentation/en-us/unreal-engine/planar-reflections-in-unreal-engine) kadraj kenarındaki farkı gösteriyor.

## Kıyı ve suyun içi

Elle boyanmış bir sığlık şeridini hazırlamak kolay. Taşlar veya su seviyesi değişince şeridi de düzeltmek gerekir. **Gerçek göl tabanını ve su seviyesini kullanalım.**

- [Cam için kullanılan renk ve derinlik kopyasını](../src/renderer.rs#L1303) su görünürken de alalım. Dalgalar dipteki taşların görüntüsünü hafifçe kırsın. Öndeki kuru kayaları suyun içine taşıyan örnekleri reddedelim. Ekranda bulunmayan dip ayrıntılarını bu yolla geri getiremeyiz.
- Işığın suda katettiği mesafeyle dip giderek silinsin, su kendi rengini alsın. Bakış yüzeye paralel hale geldikçe yansıma güçlensin. Güneş alan sığ çakıllarda hafif hareketli ışık desenleri deneyelim. [Epic’in su modeli](https://dev.epicgames.com/documentation/unreal-engine/single-layer-water-shading-model-in-unreal-engine?lang=en-US) renk, derinlik ve ışık ilişkisi için teknik referans.
- Kıyıya değen taş ve toprakta su seviyesinin hemen üstüne kadar ıslaklık verelim. Etkiyi göl sınırıyla kısıtlayalım. Sakin gölde sürekli köpük şeridi kullanmayalım.

## W02 doğrulama rotası

1. Aynı kamera rotasında yukarıdan sığlığa, su hizasından karşı kıyıya bak. Bir ağacın tepesi kadrajdan çıktığında hâlâ görünmesi gereken yansımasını izle.
2. Yarı batmış kayanın yanından geç. Su çizgisinde boşluk, çift görüntü, titreşim veya karaya taşan kırılma ara. Rüzgârı açıp kapat ve yansımadaki dalları kontrol et.
3. Aynı TypeScript sahnesini Metal ve WebGPU’da sabit ve hareketli karelerle karşılaştır. Su kapalıyken, açıkken ve kadraj dışındayken ölçüm yap. Yansımanın ek maliyetini ve toplam kare süresini ayrı kaydet.

Sonraki görüşmelerde renk, kırılma ve kıyı temasını ortak tutmayı değerlendirelim. Nehirde akıntı ve kaya çevresi, denizde kırılan dalgalar, okyanusta ufka uzanan büyük dalgalar ayrı işler. Büyük dalgalar ve eğimli nehirler için düz göl kamerasını peşinen seçmiyoruz. Bu öneri yeni kütüphane veya TypeScript API kararı içermiyor.
