# Q03 · Bir modeli ilk seferde açmak

20 Aralık 2026 · B onaylandı ve uygulandı · [Galeri](../output/models/index.html) · [Deney raporu](../output/models/README.md) · [Plan](../ROADMAP.md) · [Teknoloji takibi](TECH-WATCH.md) · [Unreal incelemesi](unreal/README.md)

**Hedef** bir sanatçı veya ajan model getirdiğinde iki hedefte de aynı dosyanın ilk görüntüsünü ve varsa sorunun nedenini görebilmesi. Çizime devam ederken camı, dokuyu veya animasyonu haber vermeden kaybetmek başarısızlıktır.

| Yol | Kullanıcının kazancı | Sınırı |
|---|---|---|
| A · Model sınavı | 12 dosya için hangi özelliklerin çalıştığını görür. | Bir sonraki modelde aynı sorunu kendisi araştırır. |
| **B · Sınav ve anlaşılır yükleme raporu** | Dosya, mümkünse düğüm veya malzeme, hata nedeni ve düzeltme adımı. Aynı kaydı ajan da okuyabilir. | İlk aşama yalnız tanı verir. Yeni dosya biçimlerinin veya sıkıştırmanın desteği ayrı değerlendirilir. |
| C · Otomatik dönüştürme | Desteklenmeyen içerik için ikinci bir sürüm üretebilir. | Orijinal dosya, lisans, kalite, süre ve boyut denetimi gerekir. Yanlış dönüşüm hatayı gizleyebilir. |

**B seçildi.** [Mevcut yükleyici](../src/mesh.rs) ve [ortak inceleme](../src/model_check.rs) aynı sorun kodlarını Mac’te ve WASM’da üretiyor. Bağımsız bir içe aktarıcı yazmak yükleyici ile tanı arasında ikinci bir destek tablosu yaratacaktı. [Khronos doğrulayıcısı](https://github.com/KhronosGroup/glTF-Validator) geliştirmede ayrı çalışıyor. Bu araç geçersiz dosyayı belirlemeye yardımcı oluyor. Luma’nın çizebildiği özellikler ayrıca sınanıyor. TS oyun arayüzü, çizim ayarları ve oyuncu bağımlılıkları korundu.

## Sonuç ve açıklar

- [12 özgün model](../output/models/sources.md) ve 24 dosya denendi. Her iki hedefte 10 model çizildi. Mandalina ve yaprak uyarılı. Aynı malzemede çoklu UV ve zorunlu Draco tanılı hata. [İlk karelerde](../output/models/index.html) tilkinin ölçeği ve kehribarın iç görünürlüğü için ek inceleme gerekiyor.
- [Dört kontrol](../scripts/models/fixtures.mjs) bozuk veri, eksik yan dosya ve desteklenmeyen zorunlu uzantı arasındaki ayrımı doğruladı. [Eğrelti otunda](../output/models/wind.md) hareket ve uzak ayrıntı dosya adına bağlı. Yeni ad otomatik bir tür kararı oluşturmuyor.
- [M06](TECH-WATCH.md) iki gerçek malzemede karşılaşılan renkli ışık geçirgenliğini ele aldı. Doğrudan malzeme desteği her yeni modelde ayrı bir kopya üretmeden özgün içeriği koruyabilir. [AI02-B](../output/diagnostics/README.md) dosya tanısını sahne ve kare kimliğine bağladı.

## Q07 · C seçeneğini ne zaman açalım?

Kullanıcı C’ye ileride geçmek istiyor. Q07 öneri olarak bekliyor. Aynı destek sorunu bağımsız bir oyunda tekrarlandığında veya çoklu UV ya da Draco gerçek bir varlığı engellediğinde önce özgün biçimi doğrudan desteklemenin maliyetini karşılaştır. Birden fazla biçim ve hedef için dönüşüm yarar sağlıyorsa yöntemi ve ana kütüphaneyi kullanıcıyla seç.

1. [Sürümlü sonuçta](../output/models/results.json) her satırın özgün dosya ve yan kaynak SHA-256 özetleri, yapılandırılmış sorun konumları ve boş bir çıktı alanı var. `sourceRecord.schema = 1`. Kaynak ve lisans satırla birlikte okunur. Değişen dosya veya belirsiz hak durumunda türev üretme.
2. Yeni bir dosya kullan. Kaynak üzerine yazma. Türev kaydında çıktı özeti, kullanılan aracın sürümü, ayarlar, değişiklikler ve atıf bulunmalı. Kaynak, hedef, yöntem veya izinler değişirse eski çıktıyı kullanma. Tek işlemle özgün sürüme dönülebilmeli.
3. Her iki platformda özgün ve türetilmiş sürümün yön, UV, alfa, animasyon, renk ve geometri farklarını karşılaştır. Dosya boyutu, hazırlık ve ilk görüntü süresi, GPU bellek yükü ile kayıpları göster. Eşlenmiş referans yoksa görsel eşdeğerlik iddiasında bulunma. Bitki türünü yalnız dosya adından tahmin edip kalıcı hâle getirme.

## Doğrulama

1. Sketchfab dahil farklı kaynaklardan dağıtım izni doğrulanmış 12 özgün dosya seç. Kaynağı, yapımcıyı, lisansı, değişiklik durumunu ve özeti sakla. İndirme veya yeniden dağıtım hakkı belirsizse dosyayı projeye katma.
2. Her birini elle düzeltmeden aynı model çağrısıyla aç. Mac ve Chrome’da ilk görünür kareyi, açılış süresini, doku ve geometri belleğini kaydet. Saydamlık, UV, normal, renk uzayı, ölçek ve sıkıştırma kapsamını yaz. Bir bitkinin yalnız adını değiştirerek rüzgâr tepkisini kontrol et.
3. Özgün modellerden ayrı olarak dokusu eksik, dizini hatalı ve desteklenmeyen zorunlu uzantılı küçük test dosyaları ekle. Sorunu dosya ve mümkünse düğümle göster. Doğru görüntü, açıklanan eksik ve sessiz bozulma sayısını ayrı tut. Bir dosyayı iki platform için iki model sayma.
4. En çok kullanıcıyı etkileyen gerçek açığı sonraki özellik adayı yap. AI02’de dosya kaydı, sahne sürümü ve görüntü eşleşsin. J01’de ikinci bir bağımsız oyun paketiyle tekrarla. Hız çalışmasına yeni bir özellikte ölçülen sorun varsa dön.

## M06 · İnce malzemede renkli ışık

**C seçildi.** [Q03 deneyi](../output/models/README.md) sırasında mandalina ve saksı bitkisinde `KHR_materials_diffuse_transmission` uyarısı alındı. Amaç, ışığın yaprak veya kâğıt gibi ince bir yüzeyden geçerken dağılarak karşı tarafı nasıl aydınlattığını modellemek. [Khronos metni](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_diffuse_transmission/README.md) inceleme sırasında sürüm adayıydı. 20 Aralık tarihli [kaynak ve lisans incelemesi](TECH-WATCH.md#m06--ışığı-dağıtarak-geçiren-malzemeler) ile durum yeniden kontrol edildi.

| Seçenek | Kapsam | Sınır / maliyet |
|---|---|---|
| A · Yalnız sabit malzeme değerleri | Miktar ve rengi malzeme başına oku. Dokulu durumlarda uyarıyı koru. | Aynı yüzeyde değişen geçirgenliği gösteremez. |
| B · Özgün glTF değerleri ve dokular | Mevcut Rust yükleyiciyi ve ortak WGSL malzemeyi genişlet. Geçiş miktarını, renk çarpanını ve iki haritayı oku. Ön ve arka yüze dağılacak ışığı paylaştır. | İlave örnekleme, doku kanalları ve malzeme belleği iki hedefte ölçülmeli. |
| **C · Kalınlığa bağlı saçılma araştırması** | Kalın hacimler için ayrıca ışığın malzeme içindeki yayılımını değerlendir. | İnce yüzey sorusunu aşar. Yeni bir görüntü tekniği ve ayrı karar gerektirir. |

**Kararın uygulanması.** C için önce B’deki özgün parametreleri ortak ışık hesabına bağladık. Kalınlığa göre renk sönümünü ve daha ileri hacim saçılmasını ayrı ölçtük. [Metal ve WebGPU karşılaştırmasında](../output/scattering/README.md) aynı kamera ile önden ve arkadan ışık, sıfır kontrolü, iki harita, kalınlık rampası, mandalina ve saksı bitkisi var. Standart kullanımda glTF’nin verdiği kalınlık, sönüm mesafesi ve renk geçerli. Çakışan katmanlar artık açık bir tanı veriyor. Kaynak dosyalar, TS oyun API’si, ana kütüphaneler, GI ve gölge yöntemi korunuyor.

**Araştırma sonucu.** Hızlı iki akı yaklaşımı %80 saçılma denemesinde dik ışın referansına göre dokuz örnekte de daha yüksek ileri ve geri akı verdi. Normal oyuncuya varsayımsal bir saçılma oranı eklemedik. Tam yüzey altı yayılımı için güvenilir malzeme katsayıları ve yanal yayılımı doğrulayacak bir kaynak gerektiğinde yöntemi yeniden görüş. Mevcut ince yüzeyler, cam davranışı ve sıfır katsayısı korunmalı. [Kaynak ve lisans kayıtları](../output/models/sources.md) karşılaştırma görüntüleri için de geçerli.
