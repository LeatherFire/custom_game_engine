# Luma · Orman nehri

**15 Aralık 2026 · [W03](index.html#W03) · Seçim bekleniyor**

İlk sahnede çamlar arasından kıvrılarak inen bir nehir düşünelim. Su dar geçitte hızlansın, kayanın iki yanından dolaşsın. Köpük aşağı taşınıp dağılsın. Akıntı geniş bir düzlükte yavaşlayınca ağaçların yansıması belirginleşsin.

## Akıntıyı nasıl oluşturalım?

| Seçenek | Su ve köpük | Yansıma ve sınırlar |
| --- | --- | --- |
| A · Sakin dere | Yatak kıvrılır. Su tek yükseklikte kalır. Dalgalar yatağı izler, köpük önceden seçilen kayalarda belirir. | [Göl kamerası](../src/renderer/lake.rs) kullanılabilir. Gerçek bir iniş gösteremeyiz. |
| **B · Eğimli nehir ve akış haritası** | Yüzey yatakla birlikte alçalır. Sabit kayalar ve kıyılar çevresinde yön ve hız önceden hesaplanır. Dalgalar ve köpük bu haritayı izler. | Eğimde ekrandaki yüzeyleri, sakin düzlükte gölün aynasını kullanırız. Yer değiştiren kaya için akış haritasını yenilemek gerekir. |
| C · Canlı sığ su simülasyonu | Yükseklik ve hızı GPU’da küçük hücrelerde güncelleriz. Hareketli engeller suyu saptırabilir. Köpük yerel akışa göre oluşur. | B’deki yansıma yöntemi yine gerekir. Ek hesaplama ve bellek maliyeti var. Kararlılık ve su miktarı ayrıca sınanmalı. |

**Önerim B.** Sabit kayalı ilk sahnede kıvrım, eğim ve köpüğü yakından izleyebiliriz. Rüzgâr durduğunda akıntı sürer. C’yi hareketli engeller veya değişen su seviyesi gerektiğinde yeniden değerlendirelim.

## Gölde çalışan ayna nerede yanılır?

Yatay kıvrım tek başına sorun yaratmaz. Su alçaldığında veya eğimi değiştiğinde tek bir yatay ayna, kıyıdaki kayayı yanlış yükseklikte gösterebilir. Aynayı yalnız düz ve sakin bölümde kullanalım. Eğimli bölümde [ekran yansımasını](../src/screen/indirect.wgsl) suya uyarlayalım. Ekranın dışında kalan ağacın ayrıntısı kaybolabilir. Bu bölgelerde çevre ışığına yumuşak geçişi ve iki yöntem arasındaki sınırı hareket hâlinde sınayalım.

[Gölün ışık kırılması ve su rengi hesabını](../src/shaders/lake.wgsl) koruyup derinliği ve kıyı ıslaklığını yerel su yüksekliğine bağlayalım. Yeni kütüphane veya TypeScript API değişikliği önermiyorum.

## Onaydan sonra nasıl doğrulayacağız?

1. Yukarıdan akış yönünü, su hizasından kaya çevresini ve kıyıyı izle. Köpüğün kayadan geçmediğini, sığ kıyıda kuru taşların görüntüsünün uzamadığını kontrol et.
2. Kamerayı eğimden düzlüğe taşı. Yansımada sıçrama, çift ağaç ve kadraj kenarında parlak çizgi ara. Aynı rotayı Metal ve WebGPU’da karşılaştır.
3. 1080p’de panel kapalıyken su açık, kapalı ve kadraj dışındayken ortalama kare süresi, p95 ve yansıma maliyetini kaydet. [Gölü](../output/plant-culling.md) aynı sürümde yeniden kontrol et.

**W03 uygulaması için A, B veya C seçiminizi bekliyoruz.**
