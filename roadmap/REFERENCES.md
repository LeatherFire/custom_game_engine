# Afterlight, Strada, C++ 3D Styles ve Rattle’dan ne alabiliriz?

20 Aralık 2026 · [İş planı](../ROADMAP.md) · [H11 ölçümü](../output/reflection-cost/README.md) · [Rust ile oyun geliştirme önerisi](RUST-GAME.md)

**H12 için çıkarım.** [Deneyde](../output/reflection-coverage/README.md) boş alanları güncel derinlikle elemek canlı turda tutarlı bir kazanç vermedi. [Mevcut shader](../src/shaders/reflection_capture.wgsl) boş pikselde zaten erken dönüyor. Kazanç, bu piksele kadar yapılan işten ve beklemeden gelebilir. Bölge bulma giderini de say. Bir yüzey bile kalırsa onu aydınlat. Aşağıdaki fikirler otomatik uygulama kararı getirmez.

## Afterlight · Işığı ne zaman hesaplamalı?

[OpenAI’ın teknik yazısında](https://developers.openai.com/blog/building-afterlight-with-astra) Three.js ve WebGL 2 kullanılıyor. Güneş sabit. C++ ışın izleyici ilk havuzun ışık haritalarını piksel başına ortalama 768 örnek ve en çok beş sekmeyle önceden hazırlıyor. Kapı açmak için duvarı değiştirmek bu işi tekrarlatıyor. Hareketli fener için GPU’da bir sekme tahmin ediliyor. Seramikte farklı noktalardan saklanmış görünümler, su birikintisinde aynalanmış kamera kullanılıyor.

- **Q04.** Aynı kamera ve pozlamada doğrudan ışık sabitken dolaylı ışığı açıp kapat. Islak fayans, kuru derz ve kırık kenarda yansımanın yürüyüşle nasıl değiştiğini izle. Ana renge parıltı çizme. Pürüzlülük ve yüzey yönüyle üret. [Luma’nın dinamik GI yolunu](../ARCHITECTURE.md#d-seçeneği--ddgi-ve-ssgi) koru. Sabit iç mekâna ön hesaplama eklemek ayrı teknik karar gerektirir.
- **Q06.** Yazıdaki kapı eşiği testini uyarlayabiliriz. Kapının iki yanındaki çok yakın kamera konumlarını iki bakış yönünde karşılaştır. Önce hareket ve gren kapalıyken sıçramayı ayır, sonra tam kalite yürüyüşte yinele. Ana kamera ile aynanın görüşünü bağımsız denetle. Islak zemindeki kare lekelerde önce üst üste binen yüzeyleri ara.

## Strada · Ultra’da 60 FPS neyi gösteriyor?

[Passo Sera](https://strada-passo-sera.lexn8.chatgpt.site/) için kullanıcının gözlemi Ultra’da 60 FPS. [İncelenen istemci sürümünde](https://strada-passo-sera.lexn8.chatgpt.site/assets/index-CobbB2bV.js) WebGL 2, Ultra için 6,72 milyon piksellik üst sınır ve kaporta yansımasında en çok 512 × 512 piksellik küp yüzleri var. Grafik profili ile sürüşte uyarlamalı çözünürlük ayrı ayarlar. İkincisi başlangıçta açık ve Ultra ile de çalışabiliyor. Kaydedilmiş kullanıcı ayarını ve o oturumun gerçek çizim boyutunu buradan bilemeyiz.

- Kaporta küpü gerektiğinde bütünüyle, olağan küçük hareketlerde sırayla tek yüz olarak yenilenebiliyor. Islak yolda aynanın çizilen bölümü bazı sürüş koşullarında görünen asfaltın izdüşümüyle sınırlanıyor.
- **H12 ve J04.** Alan sınırlamasını incele. Tek yüz sırası hareketli yansımayı geciktirebilir. Luma’da tam çözünürlüğü ve ışığın güncelliğini koru. Karşılaştırmada iç piksel boyutu, hava, ıslaklık, kamera, hız sınırı, ortalama ve p95’i kaydet. Profil adı tek başına eş koşul sağlamaz.

## C++ 3D Styles · Görsel etkileri nasıl sınarız?

[Galerinin](https://cpp-3d-styles.petergostev.chatgpt.site/) HTML içindeki `manifest` listesinde 630 stil için 630 ana MP4 ve 500 ayrı karşılaştırma videosu tanımlı. Klip oynatım hızı, o sahnenin canlı 3B çizim hızını ölçmez. **Q02 ve AI02** için her örneğe kamera rotası, etki açık ve kapalı görüntüsü, kusurun beklendiği kare ve aynı tekniği başka içerikte sınayacak ikinci bir sahne ekleyebiliriz.

## Rattle · Rust’a ne kazandırabilir?

[Anthropic’in Rattle projesi](https://github.com/anthropics/rattle) ön ve son koşulları ispat yükümlülüklerine dönüştüren Rust benzeri bir araştırma dili. Proje bakım almadığını ve üretim kullanımını önermediğini belirtiyor. [Resmî derleyici](https://github.com/anthropics/rattle/blob/main/rattle/README.md) yalnız x86-64 Linux hedefliyor. [Bağımsız WebAssembly çeviricisinin](https://github.com/mikamika06/rattle-wasm) doğruluk ispatı yok.

**Öneri.** Rust ve TypeScript ile devam et. [Rattle ışın izleme örneğindeki](https://github.com/anthropics/rattle/blob/main/rattle/examples/ray_tracer/README.md) yalın referans ile hızlı uygulamayı aynı kurala bağlama fikrini al. H12’de boşluk sınamasını, içinde tek yaprak olan bölgeyi ve doluyken boşalan yüzü tam çizimle karşılaştır. Bu deneysel bir doğrulama sağlar. Matematiksel ispat için ayrıca biçimsel model gerekir.

Kaynaklar teknik yazı, herkese açık istemci içeriği ve proje belgeleri üzerinden incelendi. Üçüncü taraf kodu veya varlığı Luma’ya aktarılmadı. Rattle deposunun [Apache 2.0 lisansı](https://github.com/anthropics/rattle/blob/main/LICENSE) için dizinlere özgü ek bildirimler var. Görsel demoların kaynaklarını yeniden kullanmadan önce her birinin izinlerini ayrıca doğrulamak gerekir.

## Ağaçlar · Crysis’te rüzgâr

26 Aralık 2026 · [Habiboi’nin kısa videosu](https://www.youtube.com/shorts/YLddeGqXRb4) · [Tiago Sousa, GPU Gems 3, bölüm 16](https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-16-vegetation-procedural-animation-and-shading-crysis)

Videoda önce gövdenin yüksekliğe göre eğilmesi, ardından boyanmış köşe kanallarıyla farklı zamanlarda hareket eden dallar ve yapraklar gösteriliyor. Son bölümde esintinin ağaçlar arasında ilerlemesi, aynı hareketin tekrarlanmasını önlüyor. Teknik yazı kırmızıyı yaprak kenarı sertliği, yeşili yaprak fazı, maviyi yaprağın genel sertliği için kullanıyor.

Luma’da [F04](../src/wind.rs) kök konumuna göre ilerleyen esintiyi, [köşe programı](../src/shaders/geometry.wgsl) yükseklik ve konumla yerel bükülmeyi zaten hesaplıyor. Eksik olan, sanatçının her dal ve yaprağın esnekliğini belirleyebilmesi. İlk deneyde F04’ü koru. Açıkça belirtilmiş ayrı bir rüzgâr verisini, aynı modelin mevcut yöntemle çizilen sürümüyle karşılaştır. glTF `COLOR_0` temel renge katılabilir. Onu otomatik biçimde rüzgâr olarak yorumlama. [Dosya adı bağımlılığını](../output/models/wind.md) da dene.

Çam ve eğreltiyi yakın ve uzak kamerada, gölge ve yansımasıyla birlikte kaydet. Kök sabitliği, komşu dalların faz farkı, ardışık kareler ve ek köşe belleğini ölç. Bu teknik bir öneri. Videodan ve kitaptan görüntü, kod veya varlık aktarılmadı.
