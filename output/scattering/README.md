# M06-C · Bir yaprağın arkasındaki ışık

20 Aralık 2026 · [Görüntüleri kaydırarak karşılaştır](index.html) · [Karar](../../roadmap/MODEL-CHECK.md#m06--ince-malzemede-renkli-ışık) · [Teknik açıklama](../../ARCHITECTURE.md#m06-c--yayınık-geçirgenlik-ve-hacim-deneyi) · [Araştırma ve lisanslar](../../roadmap/TECH-WATCH.md#m06--ışığı-dağıtarak-geçiren-malzemeler)

**İnce yüzeylerde renkli geçiş ve hacimde kalınlığa bağlı sönüm ortak çizime girdi.** Işığın hacim içinde kaç kez yön değiştirdiğini glTF'nin sönüm renginden belirleyemiyoruz. Hızlı saçılma hesabı da dik ışın deneyinde ileri ve geri akıyı yüksek tahmin etti. Bu kısmı ayrı derlemede tuttuk.

| Arkadan güneş | 3fba798 | M06-C |
|---|---|---|
| Saksı bitkisi | ![Yaprakların eski hali](frames/before-plant-back-metal.png) | ![Renkli yaprak damarları](frames/after-plant-back-metal.png) |
| Mandalina | ![Mandalina, eski sürüm](frames/before-orange-back-web.png) | ![Dilimlerden geçen turuncu ışık](frames/after-orange-back-web.png) |

Saksı bitkisinde üst yapraklar sarı yeşilden kızıl tonlara döndü. Mandalinanın dilimleri arkadan ışık alınca aydınlandı. Kabuğun büyük kısmı koyu kaldı. Birinci örnekte Metal, ikincide Chrome WebGPU gösteriliyor. Modellerdeki fark ekranın tamamına da yayılıyor. Pozlama sahneye göre otomatik değiştiği için gökyüzündeki farkı geçen ışık miktarı olarak yorumlamıyoruz.

## Ne doğrulandı?

[56 kare](measurements.json) için 768 × 512 ilk görüntüler alındı. 3fba798 ve normal sürümde altı örnek, iki ışık yönü ve iki hedef var. Saçılma deneyinde ince levha ve kapalı kalınlık rampası tekrarlandı. Aynı örneğin oyun paketi, kamera, ışık, kaynak özetleri ve üçgen sayıları sürümler arasında denetlendi. 28 Metal ve WebGPU çiftinde ortalama mutlak kanal farkı 255 üzerinden 0,0121–0,0314. En yüksek tek kanal farkı 43 ile arkadan aydınlanan bitkide. Görüntüler birebir eşit değil.

- **Sıfır kontrolü.** Miktar sıfırken haritalı ve düz levha güncel sürümde tamamen aynı. Önceki sürüme göre arkada fark yok. Önde Metal’de 6, WebGPU’da 1 pikselde bir kod adımı fark var.
- **İki harita.** [İnce levhada](frames/after-thin-back-web.png) geçiş miktarları soldan sağa 0, yaklaşık 0,427 ve 0,85. Üst sırada önden gelen güneşte Metal kırmızı kanalı 156 → 144 → 122, arkadan 70 → 185 → 214. Alt sağda geçiş rengiyle RGB 242, 103, 56. Miktar dokusunun RGB'si ve renk dokusunun alfa kanalı sıfır. Yüzeyin kaplaması tam kaldı.
- **Kalınlık.** [Kapalı levha](frames/after-wedge-back-metal.png) 2 cm’den 40 cm’ye kalınlaşıyor. Kalınlık dokusunun G kanalı aynı eğimi izliyor. Arka ışıkta üç bölgenin yeşil ortalaması Metal’de 157 → 94 → 45, WebGPU’da 157 → 94 → 45. Farklı sönüm nedeniyle son bölge kırmızı kaldı. Kenarda yaklaşık iki piksellik şerit görünüyor. Tekrar eden doku örneklemesi ve kenar geometrisi için ayrı doğrulama gerekiyor.
- **Gölge.** Ek [Metal](frames/thin-shadow-metal.png) ve [WebGPU](frames/thin-shadow-web.png) karelerinde levhanın 50 cm arkasına bir engel koyduk. Sağ şeridin ortasındaki yeşil ortalaması iki hedefte de yaklaşık 207’den 130’a düştü. İki yan örnekte de değer en az 210 oldu. [16 × 16 bölgeler](shadow.json) mevcut güneş gölgesinin geçişi kestiğini gösteriyor. Malzemenin başka nesneye renkli gölge düşürmesi sınanmadı ve desteklenmiyor.

Ölçümler ton eşlemeli 8 bit ekran kodlarıdır. Enerji hesabında aşağıdaki bağımsız doğrusal deney kullanıldı.

## Hacmin içinde ne oluyor?

[CPU referansı](reference.tsv) sonlu kalınlıkta, yanal yönde sınırsız, homojen bir levhaya dik giren birim ışını izler. Yüzey sınırlarında yansıma yok. Üç kanal, dört kalınlık ve üç saçılma oranı ile toplam 36 durum var. Çok açılı integral 96 ve 192 hücreyle tekrarlandı. Doğrudan, ileri saçılan, geri saçılan ve soğurulan akıların toplamı denetlendi.

21 cm kalınlığındaki örnekte sönüm mesafesi 15 cm, yeşil kanal katsayısı 0,18 olarak seçildi. Etkileşimlerin %80’i her yöne eşit saçılma olarak varsayıldığında doğrudan %9,07 ile birlikte ileri saçılan %12,93, geri dönen %27,41 ve soğurulan %50,60 bulundu. İleri saçılan ışığın yanal yer değiştirmesinin kareli ortalama kökü 16,66 cm.

[İki akı denemesi](two-flux.tsv) aynı noktada toplam iletimi %29,70, geri dönen payı %34,32 hesapladı. Üç pozitif kalınlık × RGB için en yüksek mutlak sapmalar ileri yönde 7,70, geri yönde 9,67 yüzde puan. Dağınık aydınlatma yaklaşımını dik bir ışınla sınamak zorlayıcı bir karşılaştırmadır. Bu fark tüm malzemeler için hata sınırı vermez.

[Deneysel WGSL](../../src/shaders/geometry.wgsl) aynı iki akıyı kararlı üstel ifadelerle hesaplar. [Dağıtım](frames/after-wedge-back-web.png) ve [deney](frames/scatter-wedge-back-web.png) arasında orta bölgenin yeşil ortalaması 94’ten 119’a çıktı. İnce kontrol yüzeyinde dört karşılaştırmada piksel farkı yoktu. Bu deney ışığı komşu piksellere taşımaz. C kapsamındaki yanal yayılımın ölçümü CPU’dadır. Malzeme katsayıları ve yöntem seçimi olmadan genel yüzey altı saçılmasını açmayın.

## Maliyet ve geriye dönük kontroller

M3 Pro. GPU hazırlandıktan sonraki ilk paket ile GPU kuyruğunun bitişi arasındaki süre. Kamera için önceden okunan kaynaklar dosya önbelleğini ısıttı. Web yerel HTTP isteklerini içeriyor. Her değer tek çekim. Pencere açılışı, derleme ve soğuk başlatma bu sürede yok.

| Örnek | Metal önce → sonra (ms) | WebGPU önce → sonra (ms) | Doku artışı |
|---|---:|---:|---:|
| Mandalina, ön | 165,6 → 150,8 | 321,7 → 213,2 | 1,33 MiB |
| Mandalina, arka | 190,2 → 130,8 | 235,0 → 206,3 | 1,33 MiB |
| Saksı bitkisi, ön | 164,6 → 182,6 | 263,7 → 289,3 | 5,33 MiB |
| Saksı bitkisi, arka | 217,3 → 191,5 | 253,1 → 292,9 | 5,33 MiB |

Ayrı geometri kontrolünde mandalinanın özgün 3B ağı değişmedi. Aktif geçirgenlik statik sadeleştirme dışında kaldığı için uzak seviyelerin ek indisleri üretilmedi. Geometri tamponları 2.290.884 → 1.500.192 bayt oldu. Uzakta daha fazla üçgen çizilebilir. Diğer beş örneğin geometri belleği sabit kaldı.

Doku toplamı tüm mip düzeylerini kapsar. Sürücü ayırmaları ve geçici CPU belleği hariç. Aynı modelde ön ve arka satırları toplamayın. Farklı sürelerden genel hız kazancı çıkarılamaz.

[İki tur Metal](frames.tsv) her sürüm ve sahnede 2 × 180 kare, 1920 × 1080, ölçüm paneli kapalı, CPU ve GPU sıralı. İlk tur eski ardından yeni sürüm, ikinci tur ters sıra. İki ikili de `--release --locked --features editor --bin luma-engine` ile hazırlandı. İlk denemedeki farklı derleme seçenekleri eşleştirildi ve her iki tur yeniden alındı. [İkili özetleri ve ayarlar](timing.json) ile [ölçüm betiği](../../scripts/scattering/timing.mjs) saklandı. Eski ikiliyi `.tools/m06/before/bench` altına koyduktan sonra `node scripts/scattering/timing.mjs --record` ile tekrarlanabilir.

| Sahne | Ortalama önce → sonra | 95. yüzdelik önce → sonra |
|---|---:|---:|
| Ana sahne | 9,637 → 9,772 ms | 12,029 → 11,839 ms |
| Cam atölyesi | 14,084 → 14,169 ms | 17,812 → 18,053 ms |

İki sahnenin ortalamasında küçük bir artış var. Bu iki sahne önceki malzemelerin yükünü denetler. Adaptör bağlıydı, pil %26 düzeyinde şarj oluyordu. Arka plan yükü sabitlenmedi.

[Platform kontrolünde](platform.tsv) dört sahnede 37’şer eş kamera karesi alındı. Ortalama mutlak Metal ve WebGPU kanal farkı ana sahnede 0,021, fenerde 0,018, ormanda 0,076 ve atölyede 0,041. [Cam](glass.txt) açık ve opak üç kürede renk payı ile arka plan kontrastını korudu. [Eski yaprak deneyi](leaf.txt), kaput, ön cam, kapı ve iki otomobilin seçim testleri de geçti. M1 ve eşlenmiş UE5 karşılaştırması bekliyor.

`npm run test:projects` motor dışındaki TS ve Rust projelerinde bozuk girdi, düzeltme, paket ve kaynak klasörü silindikten sonra oynatımı yeniden doğruladı. İki Mac paketi 24 kare çizdi. İki web paketinde hareket ve TS’de bozuk yenilemeden kurtarma kontrol edildi. Bu deney aynı M3 Pro’da yapıldı. J01 için temiz ikinci Mac hâlâ gerekli.

## Destek sınırı ve yeniden üretim

- [Khronos uzantısı](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Khronos/KHR_materials_diffuse_transmission/README.md) isteğe bağlı olduğunda miktar, renk ve iki doku ortak malzeme yolunu kullanır. Zorunlu uzantı listesi, tek malzemede ayrı UV kümeleri ve etkin vernik veya emisyonla birleşim desteklenmiyor. İlk ikisi yükleme hatası, sonuncusu `DIFFUSE_TRANSMISSION_LIMITED` uyarısıdır. Nesne adına göre geçiş seçilmez.
- Q03’te 12 model ve 24 dosya tekrar kontrol edildi. İki hedefte mandalina malzemesi 0, bitki malzemesi 1 etkin. Örnekleyici uyarıları ile bitkinin yerel ışık ve iskeletsiz animasyon uyarıları korundu. Draco ve çoklu UV hataları, tilkinin ölçeği, kehribardaki böceğin zor seçilmesi ve eğrelti otunun adına bağlı rüzgâr davranışı hâlâ açık.
- [Q03 kurulumundan](../models/README.md#tekrarlama) sonra `npm run test:scattering` deney ve normal derlemeleri sırayla üretir. Son derleme normaldir. Kayıtları değiştirmeden eski arşivle karşılaştırır. `npm run check` GPU olmadan sayısal hesapları, arşivi ve galeriyi denetler.
- İlk karşılaştırma için 3fba798’de üretilen `model_check`, `luma.js` ve `luma_bg.wasm` dosyaları `.tools/m06/before/` altına kondu. [Çekim](../../scripts/scattering/run.mjs) sırası `--before`, `--scatter`, ardından seçenek olmadan normal sürüm. Yeni ölçümler incelendikten sonra `node scripts/scattering/report.mjs`, `node scripts/scattering/shadow.mjs --record` ve `node scripts/scattering/gallery.mjs` arşivi yeniler.

**Görüntü hakları.** [Mandarin Orange](../models/sources.md#mandarin-orange--orange) zamdreamer © 2015 ve Eric Chadwick / Wayfair © 2023, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Diffuse Transmission Plant](../models/sources.md#diffuse-transmission-plant--plant) Rico Cilliers (2021) ile Eric Chadwick / Darmstadt Graphics Group GmbH © 2024, CC BY 4.0 ve [CC0](https://creativecommons.org/publicdomain/zero/1.0/). Modeller değiştirilmedi. Kamera, aydınlatma ve görüntüleme Luma'ya ait. Özgün modeller dağıtıma eklenmedi.
