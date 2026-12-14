# Küp ve küre için UE5 referansı

[D03](../ROADMAP.md) için henüz gerçek bir UE5 çekimi yok. [Karşılaştırma galerisi](../output/compare.html) bir aday görüntüyü yalnızca yerel olarak açar. Çizgiler kamerayı sınamaya yarar. Bir görüntünün kaynağını veya sinematik kalitesini doğrulayamaz.

Başka bir bilgisayarda karşılaştırmak için proje dizininde `npm run reference:pack` çalıştırın. Üretilen `output/Luma-UE5.html` dosyası tek başına yeterlidir. İçinde iki Three.js örneği, Metal çıktısı ve çekim bilgileri bulunur. Yerel kopya ağ bağlantısı gerektirmez.

![Three.js ve Luma üzerinde hedeflenen küp ve küre kadrajı](../output/playwright/alignment.png)

## Aynı sahneyi kurma

Kaynaklar [oyun kodu](../game/main.ts), [malzeme ve ışık varsayılanları](../ts/engine.ts), [kamera](../src/scene.rs) ve [Three.js sahnesi](three.mjs). Luma’da Y yukarı, uzunluk birimi metredir. UE’de varsayılan sahne ölçeğini ve ileri, sağ, yukarı sırasını kullanıyoruz. Dönüşümümüz `(X, Y, Z) = 100 × (−z, x, y)`. Yönlerde 100 katsayısı gerekmez. [Epic eksen tanımları](https://dev.epicgames.com/documentation/en-us/unreal-engine/coordinate-system-and-spaces-in-unreal-engine) ve [ölçü birimleri](https://dev.epicgames.com/documentation/unreal-engine/units-of-measurement-in-unreal-engine?lang=en-US) bu eşlemenin temelidir.

| Öğe | UE dünya konumu X, Y, Z (cm) | Ayar |
|---|---|---|
| Perspektif kamera | −685, 100, 235 | Hedef 0, 0, 96. Pitch −11,353525° · Yaw −8,305676° · Roll 0° |
| Küp | 0, −128, 90 | Kenar 180 cm · Yaw +32,658594° |
| Küre | 0, 123, 98 | Çap 196 cm |
| Zemin | 0, 0, 0 | Üst yüzey Z = 0 · 20.000 × 20.000 cm |
| Güneş | Yönlü ışık | Işın yönü (3,6 / 2,8 / −3,3) · Pitch −35,888479° · Yaw +37,874984° |

Merkezleri verilen cisimler için dünya ölçülerini kullanın. Pivot konumunu ve son boyutları kontrol edin. Açıların yönü [Epic rotasyon tanımına](https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Core/TRotator?application_version=5.8) göredir. Luma güneşe **doğru** yönü verir. UE ışık oku ışığın **yayıldığı** yöne bakar. [Epic yönlü ışık açıklaması](https://dev.epicgames.com/documentation/en-us/unreal-engine/directional-lights-in-unreal-engine).

1920 × 1080, kare piksel, 16:9 ve perspektif kullanın. Kameranın yatay görüş açısı **54,022207°** olmalı. Luma’daki dikey 32° değerinden `2 × atan(tan(16°) × 16 / 9)` ile hesaplandı. Kamera bileşeninin en boy kısıtını da kontrol edin. [Epic kamera görüş alanı](https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Engine/Camera/UCameraComponent/FieldOfView?application_version=5.5).

| Yüzey | Başlangıç rengi (sRGB) | Metalik | Pürüzlülük |
|---|---|---:|---:|
| Küp | #e4d6bc | 0 | 0,39 |
| Küre | #c57847 | 0,83 | 0,25 |
| Zemin | #999187 | 0 | 0,72 |

Hedef varsayılan görüntüyü değerlendirmek. Malzeme tabanı, boyutlar, ışık yönü ve kamera aynı kalsın. Luma’nın otomatik pahı, zemindeki taş deseni, gökyüzü ve pozlama davranışı ürün özellikleri. Örneğin keskin kenarlı bir küpün silueti ile Luma’nın pahı arasında ufak bir fark beklenir. Güneşin motor içindeki 1 şiddeti UE’ye 1 lüks olarak aktarılmaz. UE’de kullandığınız değer ve birimi kaydedin.

## Kayıt ve inceleme

1. Gerçek zamanlı görünümden arayüz, seçim çizgileri, siyah bant veya yeniden ölçekleme içermeyen bir 1920 × 1080 PNG alın. Görüntünün kararlı hale gelmesini bekleyin. Kullanılan cihazı, UE sürümünü, kamera ve ışık ayarlarını, gökyüzünü, pozlamayı, GI, gölge, yansıma, AA ve iç çözünürlük ayarlarını saklayın.
2. Galeride **Küp ve küre** sahnesinde **UE5 karesi seç** düğmesini kullanın. **Hizalama** çizgileriyle küpün kenarları ve kürenin çevresini kontrol edin. Uyuşmuyorsa kamerayı veya sahne ölçülerini düzeltin. Kadrajı sonradan kırpıp esnetmeyin.
3. **UE5 çekim bilgileri** altında kullandığınız gerçek ayarları yazın. **Kaydı indir** ile çıkan JSON dosyasını orijinal PNG ile birlikte tutun. Başka bir oturumda önce PNG’yi seçin, ardından **Kayıt aç** ile JSON’u yükleyin. Dosyanın SHA-256 özeti ve hedef sahne eşleşirse ayarlar geri gelir. Ölçüler, özgün kaynak ve ayarlar kontrol edilmeden D03 kapanmaz.
4. D04 için kılavuzu kapatın. Hem yalın hem gölgeli Three.js referansını Luma ve gerçek UE5 ile **Üçlü** görünümde inceleyin. Temas gölgeleri, yüzey ayrımı, ufuk, yansıma, parlak alanlar ve kenarlarda en belirgin eksikleri not edin. Görsel kabul kararı kullanıcıya aittir.
