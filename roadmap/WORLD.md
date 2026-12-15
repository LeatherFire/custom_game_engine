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

**Seçim bekliyor.** [Dağ Vadisi](../output/valley/README.md) 256 parça olarak çiziliyor. Bugün bunların tamamı belleğe geliyor. Kameranın yakınında gereken ayrıntıyı yol boyunca hazırlamak, geride kalan bölgelerin belleğini geri vermek istiyoruz.

| Seçenek | Ne yaparız? | Sınırı |
|---|---|---|
| A · Yakın bölgeleri sırayla yükle | Kameranın etrafındaki sabit bir alanı tutar, dışarı çıkan parçaları boşaltırız. | Basit bir başlangıç. Hızlı dönüşte bekleme ve uzakta belirme riski var. |
| **B · Uzak manzarayı tut, ayrıntıyı önceden getir** | Hafif bir uzak araziyi sürekli tutarız. Yakındaki özgün parçaları hız ve yöne göre önden getiririz. Yeni parça hazır olduğunda geçiş yapar, geride kalanları bir süre sonra bırakırız. | Geçiş sırasında iki sürüme yer gerekir. Sınırları, gölgeleri ve yansımaları eşlemek gerekir. |
| C · Çok katmanlı dünya akışı | Uzak manzarayı da farklı boylarda bölgelere ayırır, her katmanı talebe göre getiririz. | Daha geniş dünya için uygun. İçerik üretimi, bellek yönetimi ve katman birleşimleri daha kapsamlı. |

**Önerim B.** Mevcut arazi üreticisini ve GLB yükleyicisini kullanarak önce tek bir uzun vadi rotasını sınayalım. Ortak ağaç ve kaya dosyalarını her bölgede yeniden yüklemeyelim. Yükleme geciktiğinde hazır yüzeyi tutalım. Bölge kimliklerini ve ortak kenar örneklerini C’ye geçişi kolaylaştıracak şekilde seçelim. Ana kütüphane veya TypeScript oyun API’si değişikliği bu önerinin dışında.

### B için kabul deneyi

- Önce her şey bellekteyken referans kaydı al. Sonra aynı kamera ile ileri git, hızla geri dön ve bölge sınırında bekle. Yakında boşluk, ani belirme, gölge ya da yansıma kaybı ve aynı parçanın gereksiz yeniden yüklenmesini denetle.
- Kaynakları aşamalı hazırla. Ortak varlıkları son kullanıcıları bırakınca boşalt. Yavaş veri gelişini ve bir dosyanın yüklenememesini ayrıca sına.
- Metal ve WebGPU’da ilk kullanılabilir kareyi, en uzun kareyi, p95 ve p99 sürelerini, aktarılan baytları, bekleyen iş sayısını ve ölçülebilen belleği karşılaştır. Tekrarlanan turlarda bellek büyümesini izle. Bölgeye girmeden ayrıntının hazır olup olmadığını raporla.

B03 uzak koordinatlarda kararlılık ayrı karar. M1 ve UE5 karşılaştırmaları ertelendi.
