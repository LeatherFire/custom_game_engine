# Büyük sahne ve açık dünya

## B01 · Genel sahne LOD’u

**B onaylandı.** [Uygulama, görüntüler ve ölçümler](../output/static-lod/README.md) Dağ Vadisi’ndeki taş kümelerini ve çok malzemeli otomobili kapsıyor. Kamera yaklaşınca tam geometri geri geliyor. Uygun olmayan parçalar ile güneş ve yansıma geçişleri özgün üçgenleri koruyor.

| Seçenek | Yaklaşım | Kazanç ve sınır |
|---|---|---|
| A · Elle hazırlanan modeller | Her mesafe için ayrı model hazırlarız. | Sanatçı biçimi denetler. Yeni varlık başına üretim ve bakım gerekir. |
| **B · Otomatik nesne LOD’u** | Mevcut bitki sadeleştiricisini opak, sabit nesnelere genişletiriz. Her görünümde ekrandaki sapma tahminine göre ayrıntı seçeriz. | Tek modelle çalışır. İlk yükleme, ek indis belleği, keskin hatlar ve farklı malzemelerin birleşim yerleri ölçülmeli. |
| C · Parça bazlı LOD | Her büyük modeli bağımsız sadeleşen bölgelere ayırırız. | Aynı nesnenin yakın ve uzak uçları farklı ayrıntıda kalabilir. Sınır çatlakları, geçişler, bellek ve çizim düzeni için daha kapsamlı çalışma gerekir. |

Mevcut [bitki sadeleştiricisini](../src/lod.rs) genişlettik. Ayrı model dosyaları ve yeni bir bağımlılık gerekmiyor. Ek indisleri ilk yüklemede oluşturmanın bir bedeli var. Parça bazlı seçim, açık kenarlarda iki farklı seviyenin nasıl birleştirileceği çözüldüğünde değerlendirilecek. [A01 arazi parçaları](TERRAIN.md) bu seçimden bağımsız.

## B02 · Bölgesel yükleme ve boşaltma

**B onaylandı.** [Dağ Vadisi](../output/valley/README.md) 256 parça halinde çiziliyor. Dörder parça bir yükleme bölgesini oluşturuyor. [Ölçüm, hata deneyi ve görüntüler](../output/streaming/README.md) iki platformu kapsıyor.

| Seçenek | Ne yaparız? | Sınırı |
|---|---|---|
| A · Yakın bölgeleri sırayla yükle | Kameranın etrafındaki sabit bir alanı tutar, dışarı çıkan parçaları boşaltırız. | Basit bir başlangıç. Hızlı dönüşte bekleme ve uzakta belirme riski var. |
| **B · Uzak manzarayı tut, ayrıntıyı önceden getir** | Hafif bir uzak araziyi sürekli tutarız. Yakındaki özgün parçaları hız ve yöne göre önden getiririz. Yeni parça hazır olduğunda geçiş yapar, geride kalanları bir süre sonra bırakırız. | Geçiş sırasında iki sürüme yer gerekir. Sınırları, gölgeleri ve yansımaları eşlemek gerekir. |
| C · Çok katmanlı dünya akışı | Uzak manzarayı da farklı boylarda bölgelere ayırır, her katmanı talebe göre getiririz. | Daha geniş dünya için uygun. İçerik üretimi, bellek yönetimi ve katman birleşimleri daha kapsamlı. |

**Uygulama.** [Arazi üreticisi](../scripts/valley-land.mjs) özgün GLB’den ortak bir taban ve 64 ayrı yüzey dosyası üretiyor. Aynı yüksekliklerden, aynı yere basan ağaçlardan ve aynı su seviyesinden vazgeçmeden bunu yapabildiğimiz için mevcut yolu genişlettik. Alternatif olarak her bölgeyi kendi malzemesi ve geometri tamponları olan ayrı bir GLB yapabilirdik. Bu seçenek ortak kenarların eşlenmesini ve malzeme paylaşımını daha karmaşık hale getiriyordu. Yeni bağımlılık veya dışarıdan içerik eklenmedi. [Teknik ayrıntılar](../ARCHITECTURE.md#b02--yüzey-ayrıntısını-bölgeye-göre-yükleme).

Konumlar bellekte kalır. Dalga, ağaç ve kaya modelleri bağımsız bölgeler halinde yüklenmez. B02, sonlu vadi üzerinde yüzey ayrıntısının önden getirilmesini, geciken dosyaları ve bellek geri kazanımını sınar. Tam açık dünya akışı için ileride yüksekliklerin ve nesnelerin de ayrı yüklenmesi gerekir.

## B03 · Uzak koordinatlarda kararlılık

**B onaylandı ve uygulandı.** [Karşılaştırma](../output/distance/index.html) · [Ölçümler ve kapsam](../output/distance/README.md). Başlangıçtan kilometrelerce uzaklaştığımızda küçük hareketler yuvarlanabilir. Bu, kamera yavaşça ilerlerken taşların, ağaçların veya gölgelerin sıçraması olarak görünebilir. [Ters derinlik](../GUIDE.tr.md#yüzey-çakışması-ve-kamera-hareketi) birbirine yakın yüzeyleri ayırmaya yardım eder. Konum hesabında daha önce kaybolmuş hassasiyeti geri getiremez.

| Seçenek | Yaklaşım | Sınır |
|---|---|---|
| A · Önce sınırı ölç | Aynı yakın planı farklı uzaklıklara taşıyıp titreşimin nerede başladığını ölçelim. | En kısa deney. İlk aşamada yalnız güvenli çalışma aralığını öğreniriz. |
| **B · Kameraya yakın bir başlangıç kullan** | Önce A’yı ölçelim. Kameranın yakınında ortak bir referans seçip nesneleri buna göre çizelim. Kamera uzaklaşınca referans da taşınsın. | Önceki kare, gölge, yansıma, rüzgâr ve su aynı yer değişimini hesaba katmalı. |
| C · Dünyayı bağımsız hücrelere ayır | Her nesne için hücre numarası ve o hücre içindeki konumu tutalım. | Çok geniş haritalar için esnek. Sahne kaydı, oyun verisi, ilerideki fizik ve komşu hücrelerin birlikte çizimi daha kapsamlı değişir. |

**Neden B?** Mevcut [TS paketini](../ts/engine.ts) ve [sahne okuyucusunu](../src/scene.rs) genişletmek, bütün dünyanın veri modelini değiştirmeden küçük hareketleri korumamızı sağladı. Yerel fark, GPU matrisine yazılmadan önce 64 bitte hesaplanıyor. Oyun API’si ve kare başına tek paket korundu. Yeni kütüphane veya dış kaynak eklenmedi.

**Sonuç.** 100 km’de 0,5 mm’lik 200 adımdan önce 187’si kayboluyordu. Yeni sürümde bu deneyde kayıp olmadı. Merkez ve uzak sahne, ileri ve geri referans değişimi, rüzgâr, göl, yansıma ve okyanus sınandı. Bu mesafe görüş menzilini belirtmez. [Teknik notlar](../ARCHITECTURE.md#b03--kameraya-yakın-koordinatlar) taşıma ve kayıt biçimini açıklıyor.

Sırada [R01 fizik altyapısı](PHYSICS.md) kararı var. UE5 ve M1 doğrulamaları ertelendi.
