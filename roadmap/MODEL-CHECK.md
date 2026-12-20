# Q03 · Bir modeli ilk seferde açmak

20 Aralık 2026 · Karar önerisi · [Plan](../ROADMAP.md) · [Teknoloji takibi](TECH-WATCH.md) · [Unreal incelemesi](unreal/README.md)

**Hedef** bir sanatçı veya ajan model getirdiğinde iki hedefte de aynı dosyanın ilk görüntüsünü ve varsa sorunun nedenini görebilmesi. Çizime devam ederken camı, dokuyu veya animasyonu haber vermeden kaybetmek başarısızlıktır.

| Yol | Kullanıcının kazancı | Sınırı |
|---|---|---|
| A · Model sınavı | 12 dosya için hangi özelliklerin çalıştığını görür. | Bir sonraki modelde aynı sorunu kendisi araştırır. |
| **B · Sınav ve anlaşılır yükleme raporu** | Dosya, mümkünse düğüm veya malzeme, hata nedeni ve düzeltme adımı. Aynı kaydı ajan da okuyabilir. | İlk aşama yalnız tanı verir. Yeni dosya biçimlerinin veya sıkıştırmanın desteği ayrı değerlendirilir. |
| C · Otomatik dönüştürme | Desteklenmeyen içerik için ikinci bir sürüm üretebilir. | Orijinal dosya, lisans, kalite, süre ve boyut denetimi gerekir. Yanlış dönüşüm hatayı gizleyebilir. |

**Önerim B.** [Mevcut yükleyiciyi](../src/mesh.rs) genişletelim. [Khronos doğrulayıcısını](https://github.com/KhronosGroup/glTF-Validator) geliştirme sırasında ayrı bir araç olarak değerlendirelim. Böylece geçersiz veri ile Luma’nın henüz desteklemediği özellikler ayrılır. Oyuncuya yeni bağımlılık veya sunucu eklenmez. TS oyun arayüzü korunur. Yeni ana kütüphane, yükleme mimarisi veya oyun API’si gerekiyorsa önce ayrıca seçilir.

## Doğrulama

1. Sketchfab dahil farklı kaynaklardan dağıtım izni doğrulanmış 12 özgün dosya seç. Kaynağı, yapımcıyı, lisansı, değişiklik durumunu ve özeti sakla. İndirme veya yeniden dağıtım hakkı belirsizse dosyayı projeye katma.
2. Her birini elle düzeltmeden aynı model çağrısıyla aç. Mac ve Chrome’da ilk görünür kareyi, açılış süresini, doku ve geometri belleğini kaydet. Saydamlık, UV, normal, renk uzayı, ölçek ve sıkıştırma kapsamını yaz. Bir bitkinin yalnız adını değiştirerek rüzgâr tepkisini kontrol et.
3. Özgün modellerden ayrı olarak dokusu eksik, dizini hatalı ve desteklenmeyen zorunlu uzantılı küçük test dosyaları ekle. Sorunu dosya ve mümkünse düğümle göster. Doğru görüntü, açıklanan eksik ve sessiz bozulma sayısını ayrı tut. Bir dosyayı iki platform için iki model sayma.
4. En çok kullanıcıyı etkileyen gerçek açığı sonraki özellik adayı yap. AI02’de dosya kaydı, sahne sürümü ve görüntü eşleşsin. J01’de ikinci bir bağımsız oyun paketiyle tekrarla. Hız çalışmasına yeni bir özellikte ölçülen sorun varsa dön.
