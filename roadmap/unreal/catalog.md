# Luma ve Unreal Engine 5.9 · 2027-01-02

[Kısa değerlendirme ve öncelikler](README.md) · [Arama ve filtreler](../index.html#sample) · [Yol haritası](../../ROADMAP.md)

58 başlık · 432 iş · 189 Epic kaynağı · 1998 dizin adresi · Luma 6b22035 + R14 + R15

| Alan | Başlık | Var | Kısmi | Eksik | Belirsiz | Toplam |
|---|---:|---:|---:|---:|---:|---:|
| Grafik ve film | 17 | 31 | 39 | 73 | 4 | 147 |
| Dünya ve editör | 12 | 32 | 10 | 51 | 0 | 93 |
| Oyun ve ses | 18 | 29 | 12 | 75 | 0 | 116 |
| Üretim ve araçlar | 11 | 25 | 15 | 30 | 6 | 76 |
| **Toplam** | 58 | 117 | 76 | 229 | 10 | 432 |

Var, dar kapsamda çalışan bir örnek veya kod yolu anlamına gelir. Kısmi, işin bir bölümünü karşılar. Eksik, incelenen arayüzde veya hatta destek bulamadığımızı gösterir. Belirsiz için kanıt yetersiz. Luma bağlantısı mevcut kanıta veya eksikliği incelediğimiz yere gider. Epic bağlantısı karşılaştırılan konuyu açar. Kabul deneylerine Luma’ya özgü koşullar da ekledik. Tüm satırlar iki motorda çalıştırılmış testler değildir.

Bu dağılım, UE kapsamını, görsel benzerliği veya kalan emeği yüzde olarak ölçmez. [Belge dizini](epic.txt) ayrı, eksik ve kimi kaynaklarla örtüşen bir arama listesidir. Sayıları toplamayın.

## Grafik ve film

### GEO · Geometri, LOD ve Nanite

Nanite görünür kümelerin ayrıntısını seçer. Üst üste binen yüzeyler yine pahalıdır. Epic’in Mac tablosu Nanite ve sanal gölge haritalarını M2 ve üstünde beta gösteriyor. Luma’da M1 ve WebGPU için çalışan ayrık LOD yolunu koru. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| GEO01 | İçe aktarılan statik modelden daha hafif ağlar üret | Var | Taş ve otomobilde dört ek ayrıntı düzeyi üretildi. Tüm dosyalar için kalite garantisi yok. | [Luma](../../output/static-lod/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/static-mesh-automatic-lod-generation-in-unreal-engine) |
| GEO02 | Kameraya yaklaşırken özgün siluete dön | Var | Yakın plan sekiz kare eşleşti. Uzakta bazı karelerde bir piksellik fark ölçüldü. | [Luma](../../output/static-lod/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details) |
| GEO03 | Tek bir büyük heykelde yalnız yakındaki yüzeyleri ayrıntılı çiz | Eksik | Aynı nesne içinde ekran hatasına göre üçgen kümesi seçimi gerekiyor. Mevcut seçim parça düzeyinde. | [Luma](../../output/static-lod/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details) |
| GEO04 | Kısmen görünen modelin kapalı kümelerini çizimden çıkar | Eksik | Duvar arkasına tek büyük ağ yerleştir. Görünen üçgenlerle gönderilenleri karşılaştır. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details) |
| GEO05 | Görüşe göre büyük bir ağın üçgen ve konum sayfalarını getir | Eksik | Vadide bölgesel ayrıntı geliyor. Konumlar bellekte kalıyor. Genel ağ sayfalaması yok. | [Luma](../../output/streaming/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details) |
| GEO06 | Geometri için yerleşik bellek payı ayır ve ani dönüşte delik oluşmasını engelle | Eksik | Yavaş depolamada büyük modelin düşük ayrıntılı tabanının sürekli hazır olduğunu sına. | [Luma](../../output/static-lod/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details) |
| GEO07 | Sadeleştirilmiş ağı çarpışma sorgularında kullan | Eksik | Aynı yüksek yoğunluklu ağ ile fizik için kullanılan vekil ağdaki temasları kıyasla. | [Luma](../../output/physics/workshop/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details) |
| GEO08 | Malzeme yüksekliğini silueti değiştiren geometriye dönüştür | Eksik | Tuğla kenarına eğik bakışta gerçek çıkıntıyı ve gölgesini karşılaştır. | [Luma](../../src/shaders/geometry.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-in-unreal-engine) |
| GEO09 | Küme yoğunluğunu ve üst üste çizilen katmanları renkle göster | Eksik | Tek kabuk ve birbirine çok yakın on kabuk için aynı görüntüde maliyet haritası iste. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/nanite-technical-details) |
| GEO10 | Sanal geometri çalışmayan hedefte aynı varlığı alternatif ağla aç | Belirsiz | Sanal biçim henüz üretilmiyor. M1 ve WebGPU’da klasik yolun gelecekteki biçimi karşılayıp karşılamayacağı ölçülmedi. | [Luma](../../output/static-lod/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/macos-development-requirements-for-unreal-engine) |

### VIS · Görüş ve örtülme

Ucuz sınır testlerini önce yap. Gecikmeli örtülme sonucunu ani dönüşte körlemesine kullanırsak yeni görünen nesne kaybolabilir. Ana kamera, yansıma ve ışık için görünürlük ayrı hesaplanmalı. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| VIS01 | Kamera hacmi dışındaki nesneleri ele | Kısmi | Sınır testi var. Çok büyük, hareketli ve ölçekli modellerde kenar geçişlerini de denetle. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine) |
| VIS02 | Kapalı nesneleri ana kamera çiziminden çıkar | Var | Örtücü panel deneyinde 180 çamdan 116’sı elendi. Sonucu farklı nesne türlerinde yeniden ölç. | [Luma](../../output/occlusion.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine) |
| VIS03 | Aynı nesneyi başka bakış yönünden görünüyorsa koru | Var | Yerel yansıma küpünün yüzlerine göre engel testi yapılıyor. Duvar deneyi kayıtlı. | [Luma](../../output/reflection-cost/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine) |
| VIS04 | Büyük bir kalabalığın örtülmesini GPU’da derinlik piramidiyle sına | Eksik | Önceki derinliğin geçersiz olduğu ilk kare ve kamera kesmesinde hatalı elemeyi say. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine) |
| VIS05 | Sabit iç mekânın görünür odalarını önceden hesapla | Eksik | Koridor köşesinde sabit hücre sonuçlarını tam çizimle karşılaştır. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine) |
| VIS06 | Bölge ve nesne boyutuna göre son görünme mesafesi tanımla | Eksik | Aynı boy nesne için iki bölgede farklı sanatçı kuralı uygula. Varsayılan kaliteyi değiştirme. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine) |
| VIS07 | Yanlış elenen bir modelin sınır kutusunu incele | Eksik | Hareketli modelin çizim sınırı ile gerçek pozunu editörde üst üste göster. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/visibility-and-occlusion-culling-in-unreal-engine) |

### LIT · Işık tipleri ve kontrol

Hareketli ışığın gölge ve dolaylı ışık maliyeti de değişir. L08’de iki renkli lamba ve spot konisi iki hedefte ölçüldü. I01’de 17 lambanın etkisi ayrıldı. L09’da iki nokta ve dört spot aynı karede gölge üretti. Işık sayısından ayrı olarak yenilenen yüzleri izle. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/light-types-and-their-mobility-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| LIT01 | Güneşin yönünü ve şiddetini oyun kodundan ayarla | Var | Atölye örneği tek yönlü kaynağın yönünü ve şiddetini birlikte belirliyor. | [Luma](../../game/atelier.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-types-and-their-mobility-in-unreal-engine) |
| LIT02 | Gökyüzünden gelen dolgu ışığını hava değişince yenile | Kısmi | Gökyüzü ve yansıma değişimi ölçüldü. Haricî ortam küpünü canlı yenileme ayrı bir ihtiyaç. | [Luma](../../output/sky-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-types-and-their-mobility-in-unreal-engine) |
| LIT03 | Odada iki bağımsız nokta ışığı taşı | Var | L08 iki nokta ışığını ayrı rotalarda taşıdı. Metal ve WebGPU duvarın iki tarafında farklı renkler üretti. | [Luma](../../output/lights/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-types-and-their-mobility-in-unreal-engine) |
| LIT04 | Bir sahne spotunun iç ve dış konisini ayarla | Var | Spot yarı açısı ve yumuşak kenar oranı değişti. L08’de kenar aydınlanırken merkez iki hedefte de korundu. | [Luma](../../output/lights/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-types-and-their-mobility-in-unreal-engine) |
| LIT05 | Dikdörtgen ışıkla ürün üzerinde uzun parlama üret | Eksik | Işığın enini değiştirince metal küredeki yansımanın biçimini izle. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-types-and-their-mobility-in-unreal-engine) |
| LIT06 | Aydınlatmayı fiziksel birimlerle yeniden kur | Kısmi | Güneşte şiddet var. Ölçülü lüks ve lümen değerlerinden aynı oda sonucunu doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-properties-in-unreal-engine) |
| LIT07 | Ampulün renk sıcaklığını Kelvin ile değiştir | Eksik | Sabit pozlamada beyaz duvarı 2700 ve 6500 K altında karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-properties-in-unreal-engine) |
| LIT08 | Gerçek armatürün IES dağılımını kullan | Eksik | Profil yönünü döndür ve aydınlık kesitini üreticinin eğrisiyle karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-ies-light-profiles-in-unreal-engine) |
| LIT09 | Işığa hareketli desen yansıt | Eksik | Panjur desenini iki farklı derinlikteki yüzeyden geçir. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-light-functions-in-unreal-engine) |
| LIT10 | Sadece karakteri aydınlatan bir dolgu ışığı seç | Eksik | Karaktere atanan kanalla duvardaki doğrudan ışığı sabit tut. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/light-properties-in-unreal-engine) |
| LIT11 | Çok sayıda hareketli ve gölgeli yerel ışığı aynı karede yönet | Kısmi | L08 iki hedefte 67 kaynaktan aynı 64 ışığı kullandı. L09’da 18 ışıktan altısı atlasın 16 yüzünü doldurdu. Çok sayıda hareketli gölgeli kaynağı henüz ölçmedik. | [Luma](../../output/local-shadows/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/megalights-in-unreal-engine) |

### SHD · Güneş, yerel ve sanal gölgeler

Sanal gölge haritasında sayfa önbelleği ışık hareketi veya geniş nesne sınırları yüzünden sık sık boşalabilir. Luma’nın kademeli gölgelerinde de tekrar çizilen alanı ve kaçan gölgeyi birlikte ölç. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/virtual-shadow-maps-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| SHD01 | Yakından uzağa güneş gölgesini kademelendir | Kısmi | Güneşte üç kademe kullanılır. Hareketli kamera yakın kademeyi dengeler. Lastik temasındaki piksel farkı 3,485’ten 2,008’e indi. Tüm kademe geçişleri ölçülmedi. | [Luma](../../output/handling/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shadowing-in-unreal-engine) |
| SHD02 | Engel uzaklaştıkça gölge kenarını yumuşat | Kısmi | Yakın gölgede PCSS var. Farklı engel yüksekliklerinde yarı gölge genişliğini ayrıca ölç. | [Luma](../../src/shaders/lighting.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shadowing-in-unreal-engine) |
| SHD03 | Değişmeyen gölge işini tekrar kullan | Kısmi | L09’da engel oynadığında nokta ışığının altı yüzünden biri yenilendi. Renk değiştiğinde altısı da korundu. Sanal sayfa yok. | [Luma](../../output/local-shadows/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/virtual-shadow-maps-in-unreal-engine) |
| SHD04 | Yalnız görünen yüzeylerin gerektirdiği gölge sayfalarını ayır | Eksik | Yakın plan ve boş alan arasındaki fiziksel sayfa sayısını bellek sınırında izle. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/virtual-shadow-maps-in-unreal-engine) |
| SHD05 | Hangi hareketin hangi gölge sayfasını geçersiz kıldığını izle | Eksik | Bir kol oynadığında tüm binanın gölgesinin yeniden çizilip çizilmediğini görselleştir. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/virtual-shadow-maps-in-unreal-engine) |
| SHD06 | Güneş açısı değişince gölgede eski iz bırakma | Belirsiz | Güneşi döndür ve her kareyi sıfırdan üretilen gölgeyle karşılaştır. | [Luma](../../game/sky.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/virtual-shadow-maps-in-unreal-engine) |
| SHD07 | Nokta ışığının her yönde engellenmesini sağla | Var | L09 ile altı yön ve iki yüzün birleşimi Metal ve WebGPU’da ayrı görüntülerle doğrulandı. 100 km ve spot dönüşümü de sınandı. | [Luma](../../output/local-shadows/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shadowing-in-unreal-engine) |
| SHD08 | İnce ayrıntıya ekran uzayında ışık yönüne bağlı temas gölgesi ekle | Eksik | Pimli yüzeyde ışık yönüne bağlı dar gölgeyi AO’dan ayrı incele. | [Luma](../../src/screen/indirect.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shadowing-in-unreal-engine) |
| SHD09 | Uzakta mesafe alanıyla güneş gölgesi üret | Eksik | Kademelerin ötesinde kule gölgesinin sürekliliğini yakın bir ölçümle karşılaştır. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shadowing-in-unreal-engine) |

### GI · Dolaylı ışık, Lumen ve ortam kapanması

Lumen önce ekranı tarar, gerektiğinde sahne temsiline başvurur. Surface Cache kapsamındaki boşluklar ve yazılımsal izde ince duvarlar sorun çıkarabilir. Luma’nın DDGI ve SSGI birleşiminde de kaynak görüşten çıkınca, engel eklenince ve kamera dönünce sonucu ölç. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| GI01 | Kadraj dışındaki renkli yüzeyden seken ışığı koru | Var | Kırmızı sıçrama SSGI tek başınayken kayboldu. Hibrit yolda ölçüldü. | [Luma](../../output/gi-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine) |
| GI02 | Ekrandaki küçük ayrıntılardan yakın çevreye ışık taşı | Kısmi | Ekran örnekleri bir sıçramayı destekliyor. Nesne kadraj sınırını geçerken enerji sürekliliğini sına. | [Luma](../../src/screen/indirect.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| GI03 | İkinci odada birden çok yüzeyden seken ışığı göster | Kısmi | I02’de sabit yüzeylere Cycles ile dört sekmeye kadar ışık işlendi. Hareketli sahnede iki köşeli koridor deneyi açık. | [Luma](../../scripts/bake/cycles.py) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-global-illumination-and-reflections-in-unreal-engine) |
| GI04 | İnce duvarın arkasına renk sızmasını önle | Kısmi | İki santimetrelik kontrollü duvar sınandı. Eğik, köşeli ve hareketli duvarlarda kapsama açık. | [Luma](../../output/wall-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine) |
| GI05 | Hareketli karakter girince sabit ışık verisini yeniden kullan | Var | Çam Geçidi’nde sabit yüzeyler ve hareketli karakter birlikte denendi. | [Luma](../../output/gi-cache/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine) |
| GI06 | Kamera bölge değiştirdiğinde ışık alanını kademeli yenile | Var | Bölgesel güncelleme izlenen rotada denendi. Tüm geçişler için kare süresi garantisi yok. | [Luma](../../output/scroll/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine) |
| GI07 | Karmaşık bir yapıda ışık temsili eksik kalan yüzleri göster | Eksik | Çok odalı tek ağda dolaylı ışığa hiç katılmayan yüzleri hata görünümünde işaretle. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine) |
| GI08 | Işığı yalnız yazılımsal mesafe alanı üzerinden izle | Eksik | Ekran dışındaki hareketli engeli tekil ve birleştirilmiş alanla karşılaştır. Luma’nın sonda yolu farklı. | [Luma](../../ARCHITECTURE.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-technical-details-in-unreal-engine) |
| GI09 | Işık saçan küçük bir tabelayla çevreyi aydınlat | Belirsiz | Emissive malzemenin görünmesi tek başına kanıt sayılmaz. Tabela gizlenince duvarı ölç. | [Luma](../../src/mesh.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-global-illumination-and-reflections-in-unreal-engine) |
| GI10 | Yerdeki temas koyuluğunu nesne kaldırılınca azalt | Var | Zemine oturan ve yukarı alınan nesne karşılaştırıldı. | [Luma](../../output/contact-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| GI11 | Sabit yapının dolaylı ışığını önceden dokuya işle | Var | I02’de ikinci UV kümesinde doğrudan ve seken yayınık ışık saklanıyor. Yer değiştiren örnek canlı ışığa dönüyor. Çevrede bıraktığı sabit gölge tekrar hesaplanmalı. | [Luma](../../output/night/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gpu-lightmass-global-illumination-in-unreal-engine) |
| GI12 | Farklı kare hedeflerine göre ışık bütçesini sınayıp raporla | Kısmi | Epic’in konsol hedefi GI, yansıma ve hacimsel sis için 60 FPS’te 4 ms, 30 FPS’te 8 ms. H12-B, Luma’da örnek sayısını ve canlı kare sürelerini ölçtü. Aynı kapsamda GPU süresi açık. | [Luma](../../output/reflection-contribution/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/lumen-performance-guide-for-unreal-engine) |

### RFL · Yansıma görünürlüğü ve doğruluğu

Ekran, yerel küp ve gökyüzü arasında yansımanın sürekliliğini izle. H12-B macOS’ta yalnız katkısı tam sıfır olan zemin ışığı veya gölge örneklerini atlıyor. WebGPU’da H11’in 16 örneği korundu. Suyun ikinci kamerası ayrı ölçülmeli. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| RFL01 | Ekrandaki renkli nesneyi parlak zemine yansıt | Kısmi | SSR menzili ve ekran kapsamı sınırlı. Kenara yaklaşırken yansımanın sürekliliğini izle. | [Luma](../../src/screen/indirect.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine) |
| RFL02 | Kadraj dışındaki nesneyi metal yüzeyde tut | Var | Kırmızı ve mavi nesneler yerel küp deneyinde sınandı. | [Luma](../../output/reflection-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine) |
| RFL03 | Pürüzlülük arttıkça yansımanın ayrıntısını azalt | Kısmi | Önceden süzülmüş seviyeler var. Aynı çevrede düzgün pürüzlülük geçişini ölç. | [Luma](../../src/shaders/reflection_sample.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine) |
| RFL04 | Duvar yakınında yansıyan nesnenin konumunu düzelt | Kısmi | Tek yerel merkezden derinlikle düzeltme var. Oda köşesinde çoklu yakalama çözümü sınanmadı. | [Luma](../../src/shaders/reflection_sample.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine) |
| RFL05 | Komşu odalardaki yansıma hacimlerini karıştır | Eksik | İki farklı aydınlatılmış oda arasında metal küre taşı. Kapıda renk sıçraması ara. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine) |
| RFL06 | Düz yüzeyi ikinci kamerayla yansıt | Kısmi | Gölün tek su seviyesinde çalışıyor. Herhangi bir eğik aynaya atanabilen genel özellik yok. | [Luma](../../output/lake/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine) |
| RFL07 | Hareketli nesne değişince yalnız ilgili yansımayı yenile | Kısmi | Yerel yansıma güncellemesi ölçüldü. Birden fazla bağımsız hacimle tekrarla. | [Luma](../../output/reflections/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflections-environment-in-unreal-engine) |
| RFL08 | İki aynada birbirini izleyen yansımaları göster | Eksik | Açılı iki ayna ve kadraj dışı nesneyle ikinci sıçramayı denetle. | [Luma](../../ARCHITECTURE.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/hardware-ray-tracing-in-unreal-engine) |

### RT · Donanımsal ışın izleme ve referans görüntü

Hareketli geometri hızlandırma yapısını güncelleme maliyeti getirir. Yüksek örnekli çevrimdışı referans, gerçek zamanlı yöntemlerin nerede enerji kaybettiğini gösterir. Mac ve tarayıcı ölçümlerini ayrı tut. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/hardware-ray-tracing-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| RT01 | Pozu değişen ağı üçgen düzeyinde ışın izlemeye kat | Eksik | Animasyonlu kolun o karedeki siluetiyle ışın isabetini eşleştir. | [Luma](../../src/shaders/skin.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/ray-tracing-performance-guide-in-unreal-engine) |
| RT02 | Geniş ışık kaynağından ışın izlemeli yumuşak gölge al | Eksik | Alan ışığının boyutunu ikiye katla. Temas ve uzak yarı gölgeyi ölç. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/hardware-ray-tracing-in-unreal-engine) |
| RT03 | Yansıyan noktadaki malzemeyi isabet anında aydınlat | Eksik | Parlak metaldeki nesneyi dolaylı önbellek ve gerçek isabet ışığıyla karşılaştır. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/hardware-ray-tracing-in-unreal-engine) |
| RT04 | Sabit kamera için giderek yakınsayan referans kare al | Eksik | Örnek sayısını artırırken dolaylı ışık hatasını kaydet. Kamera değişince birikimi temizle. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/path-tracer-in-unreal-engine) |
| RT05 | Referans görüntüde sıçrama sayısının etkisini ayır | Eksik | Bir ve sekiz sıçramayla aynı odayı üretip köşe aydınlığını kıyasla. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/path-tracer-in-unreal-engine) |
| RT06 | Düşük örnekli ışın izini ayrıntıyı koruyarak temizle | Eksik | Gürültü giderilmiş kumaş desenini yüksek örnekli görüntüyle karşılaştır. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/path-tracer-in-unreal-engine) |
| RT07 | Aydınlatma bileşenlerini ayrı referans çıktıları olarak kaydet | Eksik | Doğrudan ve dolaylı ışık katmanlarını birleştirip ana görüntüyle eşleştir. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/path-tracer-in-unreal-engine) |

### MAT · PBR, malzeme düzenleme ve Substrate

Katmanlı malzemelerde saklama ve aydınlatma maliyeti büyür. Substrate bütçe yetmeyince karmaşıklığı azaltabilir. Luma’da desteklenmeyen glTF özelliklerini ve sadeleştirme farkını görünür kıl. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/physically-based-materials-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| MAT01 | Kutuyu ve küreyi farklı metal ve pürüz değerleriyle oluştur | Var | Gözlemevi örneğinde pirinç taban ile parlak küre farklı yüzey değerleri kullanıyor. | [Luma](../../game/sky.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/physically-based-materials-in-unreal-engine) |
| MAT02 | Dokulu glTF modeli malzemeleriyle aç | Var | Q03-B’de avokado, koltuk ve taburenin dokuları iki hedefte göründü. Çoklu UV ve zorunlu Draco desteklenmiyor. M06-C ile mandalina ve bitkinin özgün geçirgenlik dokuları kullanılıyor. | [Luma](../../output/models/index.html) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/physically-based-materials-in-unreal-engine) |
| MAT03 | Kabartmayı normal haritasından aydınlat | Var | Normal Tangent Mirror Test’te geometri, normal ve aynalı U/V sütunları Metal ve WebGPU’da kabartmalı göründü. Kanıt ilk kareyle sınırlı. Hareketli dikiş denetimi açık. | [Luma](../../output/models/index.html) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/physically-based-materials-in-unreal-engine) |
| MAT04 | Modelin köşe rengini doku rengiyle birleştir | Kısmi | COLOR_0 okunuyor. Tek modelde vertex rengi, alfa ve yüzey çarpanını karşılaştır. | [Luma](../../src/mesh.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/physically-based-materials-in-unreal-engine) |
| MAT05 | Seçilen parçanın özgün malzemesini bozmadan rengini değiştir | Var | İki otomobilde seçim ve rengi geri alma sınandı. | [Luma](../../output/picking/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/creating-and-using-material-instances-in-unreal-engine) |
| MAT06 | Vernikli boyanın üst parlama katmanını göster | Kısmi | Clearcoat yolu var. Vernik ve alt boya için farklı normal dokularını karşılaştır. | [Luma](../../src/mesh.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shading-models-in-unreal-engine) |
| MAT07 | Cam kalınlığına göre arka planı renklendir ve kır | Var | Tek çıkış ve opak arka plan kullanılıyor. I02’de 16 m gerideki desenin çizgileri eğimli camda 1–5 piksel kaydı. Q03’te kehribar içindeki sivrisinek zor seçiliyor. | [Luma](../../output/night/optics/results.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shading-models-in-unreal-engine) |
| MAT08 | İnce yarı saydam yüzeyde beyaz parlama ve renkli geçirgenliği ayır | Kısmi | M06-C ile ince levha, mandalina ve yaprak iki yönden aydınlatıldı. Parlak yansıma geçiş renginden bağımsız hesaplanıyor. Emisyon ve vernik ile birlikte kullanım, yanal saçılma ve ayrı parlama ölçümü açık. | [Luma](../../output/scattering/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shading-models-in-unreal-engine) |
| MAT09 | Ciltte ışığın yüzey altına yayılmasını üret | Eksik | Profil yarıçapı değişince kulak ve yüz gölgesindeki renk dağılımını ölç. | [Luma](../../src/shaders/geometry.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shading-models-in-unreal-engine) |
| MAT10 | Saç telinde yöne bağlı iki parlama lobu üret | Eksik | Işığı döndürüp tel doğrultusuna göre parlamayı izle. | [Luma](../../src/shaders/lighting.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shading-models-in-unreal-engine) |
| MAT11 | Kumaşta lif kaynaklı kenar parlaması oluştur | Eksik | Kadifeyi eğik açıda düz plastikle karşılaştır. | [Luma](../../src/shaders/lighting.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/shading-models-in-unreal-engine) |
| MAT12 | Ana malzemeden farklı parametreli örnekler türet | Kısmi | Nesne rengi değişebiliyor. Ortak parametre şablonunu yüz ayrı malzemeye bağlama yok. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/creating-and-using-material-instances-in-unreal-engine) |
| MAT13 | Düğüm grafiğiyle yeni yüzey davranışı tasarla | Eksik | Renk ve normal girişlerini bağla, hatalı tip bağlantısını editörde göster. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-materials) |
| MAT14 | İki fiziksel malzemeyi maske ile katmanla | Eksik | Islak seramik üzerindeki kuru alanların enerji dengesini eğik açıda incele. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-substrate-materials-in-unreal-engine) |
| MAT15 | Katman maliyeti bütçeyi aştığında hangi ayrıntının değiştiğini gör | Eksik | Aynı katmanların tam ve bütçeye sığan sürümlerinin piksel farkını göster. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-substrate-materials-in-unreal-engine) |
| MAT16 | Duvara rengini ve pürüzünü değiştiren çıkartma yansıt | Eksik | Köşeden geçen etiketi komşu yüzeylere taşmadan yerleştir. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/decal-materials-in-unreal-engine) |

### TEX · Dokular, mipmap ve sanal dokular

Doku seviyesini seçmek ile belleğe yalnız gereken parçaları almak farklı işler. Yüksek çözünürlüklü bir varlıkta ilk görüntü, dönüş sırasındaki netleşme ve en yüksek bellek birlikte ölçülmeli. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/virtual-texturing-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| TEX01 | Renk dokusunu küçültürken açık ve koyu bölgelerin ortalamasını koru | Var | Doğrusal süzme, siyah ve kırmızı çizgiler ile sabit renk örneğinde birim testinde sınandı. | [Luma](../../src/mips.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/texture-streaming-overview-for-unreal-engine) |
| TEX02 | Kesik alfa maskesini uzak seviyelerde görünür tut | Kısmi | Kapsama düzeltmesi ölçüldü. Son seviyelerde sapma kalıyor. | [Luma](../../output/texture-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/texture-streaming-overview-for-unreal-engine) |
| TEX03 | Bellek dolduğunda görünür dokuların gerekli seviyelerine öncelik ver | Eksik | Aynı bellekle iki oda arasında dön ve yüklenen seviyeleri izle. | [Luma](../../src/assets.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/texture-streaming-overview-for-unreal-engine) |
| TEX04 | Büyük dokunun yalnız görünen karolarını yükle | Eksik | Duvar afişine yaklaşıp hangi karoların istendiğini ve yer kapladığını ölç. | [Luma](../../src/assets.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/virtual-texturing-in-unreal-engine) |
| TEX05 | Çalışma anında karmaşık yüzey sonucunu sanal dokuya yaz | Eksik | Değişen izi yalnız dokunduğu karolarda yenile. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/virtual-texturing-in-unreal-engine) |
| TEX06 | Yüksek çözünürlüklü ışık haritalarını karolar halinde getir | Eksik | Geniş binanın bir odasına girince tüm bina dokularının yüklenmediğini doğrula. | [Luma](../../src/assets.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/virtual-texturing-in-unreal-engine) |

### ATM · Gökyüzü, bulut ve hacimsel sis

Hacimsel sisin zamana yayılan örnekleri, hızla değişen ışığın ardında iz bırakabilir. Gökyüzü, bulut, nesne ve yansımanın aynı anda değiştiği bir gün batımı rotasını koru. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/environmental-light-with-fog-clouds-sky-and-atmosphere-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| ATM01 | Güneş alçalınca gökyüzünü fiziksel saçılmayla renklendir | Var | Akşam renk değişimi gökyüzünde ve yansımada ölçüldü. | [Luma](../../output/sky-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/sky-atmosphere-component-in-unreal-engine) |
| ATM02 | Uzak yüzeylerin kontrastını hava derinliğine göre azalt | Kısmi | Hava katkısı var. Uzak dağ sıralarının farklı yüksekliklerdeki kontrastını ölç. | [Luma](../../src/shaders/sky.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/sky-atmosphere-component-in-unreal-engine) |
| ATM03 | Yerden uzaya çıkarken atmosferin dış sınırını göster | Eksik | Yüzeyden yörüngeye kesintisiz geçişte ufuk çizgisini izle. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/sky-atmosphere-component-in-unreal-engine) |
| ATM04 | Güneş ve ayı iki ayrı atmosfer ışığına bağla | Eksik | Güneş battığında ay yönünün bağımsız kaldığını doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/sky-atmosphere-component-in-unreal-engine) |
| ATM05 | Rüzgârla ilerleyen hacimsel bulut üret | Var | Bulut hareketi ve yansıma değişimi ölçüldü. | [Luma](../../output/sky-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/volumetric-cloud-component-in-unreal-engine) |
| ATM06 | Bulutun katman yüksekliğini ve kalınlığını değiştir | Kısmi | Katman sınırları gölgelendiricide belirli. Sahne üzerinden farklı iklimleri düzenleme eksik. | [Luma](../../src/shaders/clouds.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/volumetric-cloud-component-in-unreal-engine) |
| ATM07 | Güneşin engel arasından geçtiği ışık huzmesini göster | Var | Huzme ve kapalı bölge kontrastı kontrollü deneyde ölçüldü. | [Luma](../../output/optics-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/volumetric-fog-in-unreal-engine) |
| ATM08 | Sis yoğunluğunu tek bir bölge içinde biçimlendir | Eksik | Sadece tünel içinde yoğunlaşan bir hacim oluştur ve girişten geç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/volumetric-fog-in-unreal-engine) |
| ATM09 | Hareketli yerel ışığı sis içinde saç | Eksik | Spot kapandıktan sonra hacimsel izin kaç kare sürdüğünü ölç. | [Luma](../../src/shaders/fog.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/volumetric-fog-in-unreal-engine) |

### POST · Pozlama, tonlama ve görüntü işleme

Global pozlama karanlık iç mekân ile parlak dışarıyı tek başına dengeleyemeyebilir. Önce aynı sahnede ışık enerjisini, sonra tonlama ve bölgesel düzeltme etkisini ayrı incele. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| POST01 | Karanlıktan güneşe çıkınca pozlamayı yumuşakça uyarla | Var | Uyarlanma 30 ve 60 Hz’de sınandı. | [Luma](../../output/exposure-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST02 | Ufak ve çok parlak bir noktanın pozlamayı bozmasını önle | Var | Parlak aykırı değerler pozlama deneyinde sınandı. | [Luma](../../output/exposure-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST03 | Tek karede pencere ve iç mekân ayrıntısını yerel pozlamayla koru | Eksik | Pencere çevresindeki haleyi ve gölgedeki kontrastı ölç. | [Luma](../../src/screen/display.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST04 | HDR aydınlatmayı ekrana tonla | Kısmi | AgX ile standart ve doğal görünüm, kameraya bağlı EV telafisi var. Nötr gri ve doygun parlak geçişlerin referansla kıyası açık. | [Luma](../../src/screen/display.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST05 | Parlak yüzeyin çevresine yumuşak ışık yay | Kısmi | Üç ölçekte bloom ve pozlama telafisi var. Küçük ışığın hareketinde parlamanın kararlılığını ölç. | [Luma](../../src/screen/display.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST06 | Mercek kenarlarını hafifçe koyulaştır | Kısmi | İki görünümde sabit katsayılar kullanılıyor. Doğal görünüm kenarları daha az koyulaştırıyor. Serbest katsayı ayarı yok. | [Luma](../../src/screen/display.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST07 | Kamera hacimler arasında geçerken renk düzenlerini karıştır | Eksik | İç ve dış renk ayarlarının çakıştığı bölgede öncelik ve ağırlığı dene. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST08 | Renk derecelendirmesini gölge, orta ton ve parlak alana ayrı uygula | Kısmi | Çizgi ve Baskı görünümlerinde palet, ton sayısı ve kontur ayarlanır. Üç parlaklık aralığı için bağımsız renk denetimi yok. | [Luma](../../output/styles/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST09 | Hareketli nesnede poz süresine bağlı bulanıklık üret | Eksik | Hareketli teker ve sabit zemin üzerinde izi zamansal filtre hayaletinden ayır. | [Luma](../../src/screen/temporal.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| POST10 | Özel bir son işlem malzemesi bağla | Eksik | K06 kameraya hazır görünüm bağlar. Oyun kendi son işlem malzemesini ekleyemez. | [Luma](../../output/styles/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |

### AA · Kenar yumuşatma ve TSR

Zamansal yeniden oluşturma geçmişten ayrıntı toplar. Hatalı hareket vektörü, yeni açılan yüzey ve saydamlık bu geçmişi bozabilir. Luma’da TAA var. TSR ile aynı iş veya aynı iç çözünürlük varsayılmamalı. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/temporal-super-resolution-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| AA01 | Sabit ve hareketli kadrajda kenar titreşimini zamansal örneklerle azalt | Var | Hareket deneyinde TAA ve izler incelendi. Her materyal için güvence yok. | [Luma](../../output/motion-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/anti-aliasing-and-upscaling-in-unreal-engine) |
| AA02 | Hareket eden modelin önceki pozunu piksele taşı | Kısmi | Hareket bilgisi var. Hızlı dönen eklemde eski ve yeni silueti denetle. | [Luma](../../src/shaders/geometry.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/temporal-super-resolution-in-unreal-engine) |
| AA03 | Örtücü çekildiğinde eski pikseli reddet | Kısmi | Geçmiş denetimi var. Nesne arkasından açılan ince desende toparlanma süresini ölç. | [Luma](../../src/screen/temporal.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/temporal-super-resolution-in-unreal-engine) |
| AA04 | Kamera kesmesinden sonra geçmiş izi temizle | Kısmi | Kamera süreksizliğinde geçmiş yenileniyor. İlk kareyi yeni yüklenen sahneyle kıyasla. | [Luma](../../src/screen.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/temporal-super-resolution-in-unreal-engine) |
| AA05 | Saydam nesnenin hareketini arkasındaki yüzeyden ayrı işle | Belirsiz | Hareketli renkli cam arkasında sabit yazı ve hareketli desenle izi kaydet. | [Luma](../../src/shaders/transparent.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/temporal-super-resolution-in-unreal-engine) |
| AA06 | Düşük iç çözünürlükten zamansal olarak daha yüksek çıktı üret | Eksik | Yalnız ayrı deney olarak yerel çözünürlükle karşılaştır. Quality hedefini düşük çözünürlükle kapatma. | [Luma](../../src/screen/temporal.wgsl) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/temporal-super-resolution-in-unreal-engine) |

### CAM · Fiziksel kamera ve odak

Aynı görüş açısı farklı sensör ve lens çiftleriyle elde edilir. Görüş açısı eşleşse bile alan derinliği değişebilir. Luma’da karşılaştırmaya odak uzaklığı ve açıklık koşullarını da yaz. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/cinematic-cameras-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| CAM01 | Hedefe bakarak konum ve görüş açısı belirle | Var | Sabit hedef, görüş açısı, şasiye göre yerel göz ve hedef veya ufku sabit takip tanımlanır. Fareyle hareket üç açıdan sınandı. | [Luma](../../output/handling/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-cameras-in-unreal-engine) |
| CAM02 | Hareket eden karakteri yumuşakça takip et | Var | Çam Geçidi’nde takip ve sütun çevresindeki hareket iki platformda sınandı. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-cameras-in-unreal-engine) |
| CAM03 | Odaklanan nesneyi net tutarken arka planı bulanıklaştır | Var | Heykel deneyine ek olarak 0,75 m ve 2,6 m netleme mesafelerinde ön ve arka plan keskinliği ayrı ölçüldü. | [Luma](../../output/night/optics/results.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/post-process-effects-in-unreal-engine) |
| CAM04 | Sensör ölçüsü ve lens odak uzaklığıyla kadraj kur | Kısmi | Dikey görüş açısı ve 36 mm sabit sensör yüksekliği kullanılıyor. Kullanıcı sensörü veya lens profilini seçemiyor. | [Luma](../../src/screen.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-cameras-in-unreal-engine) |
| CAM05 | Diyaframla bulanıklığı kontrol et | Var | I02’de aynı kadraj ve 0,75 m netleme mesafesinde f/1,5 ve f/16 arka plan keskinliği iki hedefte ölçüldü. | [Luma](../../output/night/optics/results.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-cameras-in-unreal-engine) |
| CAM06 | İki oyuncu arasında süreli netlik geçişi yap | Kısmi | I02’de iki nesne arasında sabit bakışla 32 adımda netlik değişti. İki hareketli oyuncunun takibi ayrıca sınanmalı. | [Luma](../../scripts/night/lens.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-cameras-in-unreal-engine) |
| CAM07 | Editörde ikinci kameranın çekimini küçük pencerede izle | Eksik | Sahneyi serbest açıdan gezerken aktif kamera önizlemesini koru. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-cameras-in-unreal-engine) |

### FX · Niagara ve görsel efekt üretimi

Luma R08 ile araçlarda sınırlı sayıda duman, ateş ve kıvılcım kartını çalıştırır. Niagara’daki genel amaçlı yayıcı ve modül düzenleme deneyimi açık. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| FX01 | Aynı efekt içine duman ve kıvılcım yayıcıları ekle | Kısmi | R08 üç araçta duman ve kıvılcımı aynı darbede üretir. Yayıcı ekleyen genel bir efekt düzenleyicisi yok. | [Luma](../../output/impact/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| FX02 | Parçacığın doğumunu ve kare başına hareketini ayrı yönet | Kısmi | Araç etkilerinde parçacık üretimi ve 120 Hz hareket ayrı hesaplanır. Oyun kendi doğum ve güncelleme programını veremez. | [Luma](../../output/impact/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| FX03 | Parçacıkları kameraya dönük kart olarak çiz | Var | Duman ve kıvılcımlar kameraya dönük, derinlikle sınanan kartlar olarak çizilir. Metal ve WebGPU araç çarpışmalarıyla doğrulandı. | [Luma](../../output/impact/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| FX04 | Bir modelin kopyalarını parçacık olarak dağıt | Eksik | Her parçaya farklı dönme ve yaşam süresi ver. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| FX05 | Hareketli bir ucun arkasında sürekli şerit oluştur | Eksik | Hızlı dönüşte şeridin sırası ve genişliğini koru. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| FX06 | Çarpışan parçacıktan ikinci bir efekt başlat | Eksik | Zemine düşen her damla için tek sıçrama üret. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| FX07 | Oyun kodundan efekt parametrelerini canlı değiştir | Eksik | Aynı efektin iki kopyasından sadece birinin yoğunluğunu değiştir. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine) |
| FX08 | Izgara üzerinde hacimsel duman simüle et | Eksik | Engel çevresinde akışı ve çözünürlük arttıkça bellek maliyetini izle. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/niagara-fluids-in-unreal-engine) |

### SEQ · Sequencer ve çekim düzenleme

Oynatmayı bir zaman çizelgesinde ileri ve geri sarmak, oyunu yalnız ileri çalıştırmaktan farklıdır. Aynı kareye dönünce kamera, animasyon, ışık ve sesin aynı ana gelmesini sına. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/cinematics-and-movie-making-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| SEQ01 | Kamera hareketini anahtar karelerle düzenle | Kısmi | Araç betiğinde tekrarlanabilir rota var. Editörde kamera eğrisi düzenlenemiyor. | [Luma](../../scripts/walk-motion.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematics-and-movie-making-in-unreal-engine) |
| SEQ02 | Bir nesnenin konum eğrisindeki geçiş hızını değiştir | Eksik | İki anahtarın arasına yumuşak hızlanma ekle ve orta kareyi denetle. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/sequencer-cinematic-editor-unreal-engine) |
| SEQ03 | İki kamerayı farklı çekimlerde kesmeyle bağla | Eksik | Kesme karesinde doğru kamerayı ve temiz zamansal geçmişi doğrula. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematics-and-movie-making-in-unreal-engine) |
| SEQ04 | Alt sekansları ana kurgu içinde yeniden sırala | Eksik | Aynı çekimi farklı başlangıçlarda tekrar kullan ve olayların zamanını koru. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematics-and-movie-making-in-unreal-engine) |
| SEQ05 | Animasyon klibi ile sesi aynı karede düzenle | Kısmi | Klibe bağlı kanat sesi var. İleri ve geri sarılabilen ortak kurgu eksik. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematics-and-movie-making-in-unreal-engine) |
| SEQ06 | Oyun içindeki olaydan özel çekime geçip kontrolü geri ver | Eksik | Yürüyüş sırasında sekansı başlat. Bitişte kamera ve kullanıcı girdisini geri al. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematics-and-movie-making-in-unreal-engine) |
| SEQ07 | Canlı performansı alternatif çekimler halinde kaydet | Eksik | Aynı sahnede iki kayıt al ve ilk kaydı bozmadan ikincisini seç. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematics-and-movie-making-in-unreal-engine) |

### FILM · Movie Render Queue ve Movie Render Graph

Çevrimdışı görüntüde örnek maliyeti süreye yayılır. Isınma ve çoklu örnekler sonucu değiştirir. Böyle bir çıktıyı canlı oyuncunun ilk açılış görüntüsü veya FPS kanıtı olarak kullanma. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/cinematic-rendering-image-quality-settings-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| FILM01 | Sabit zaman adımıyla tekrar üretilebilir çekim al | Kısmi | Betik kontrollü kamera kareleri var. Genel çekim sırası ve proje ayarları yok. | [Luma](../../scripts/walk-motion.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-rendering-image-quality-settings-in-unreal-engine) |
| FILM02 | İlk çıktı karesinden önce zamansal geçmişi ısıt | Kısmi | Ölçüm rotalarında hazırlık var. Çekim bazında simülasyon ve görüntü hazırlığı ayrı ayarlanamıyor. | [Luma](../../output/occlusion.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-rendering-image-quality-settings-in-unreal-engine) |
| FILM03 | Tek anı birden çok uzamsal örnekle işle | Eksik | Sabit zamanda ince ızgarada örnek sayısına göre kenar hatasını ölç. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-rendering-image-quality-settings-in-unreal-engine) |
| FILM04 | Poz süresi boyunca alt kareler örnekle | Eksik | Dönen tekerin aynı çıktı karesine farklı zamanlardan katkı verdiğini doğrula. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-rendering-image-quality-settings-in-unreal-engine) |
| FILM05 | Belleğe sığmayan yüksek çözünürlüklü kareyi karolarla işle | Eksik | Birleşim çizgilerinde bloom ve odak sürekliliğini denetle. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-rendering-image-quality-settings-in-unreal-engine) |
| FILM06 | HDR görüntü dizisini EXR olarak dışa aktar | Eksik | Tonlama öncesi 1 üstü ışık değerlerini tekrar okuyup karşılaştır. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-render-settings-and-formats-in-unreal-engine) |
| FILM07 | Kurgu sesini görüntüyle eş zamanlı ayrı dosyaya çıkar | Kısmi | Çevrimdışı ses karışımı sınandı. Tam filmde kare ve örnek eşlemesi açık. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-render-settings-and-formats-in-unreal-engine) |
| FILM08 | Çekimleri katmanlara ayırıp farklı çıktılara yönlendir | Eksik | Karakter ve ortam katmanlarını ayrı yaz ve birleştirince ana kareyi karşılaştır. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movie-render-graph-nodes-in-unreal-engine) |
| FILM09 | Renk dönüşümünü OCIO yapılandırmasıyla yönet | Eksik | Referans renk kartını kurgu yazılımında aynı dönüşümle açıp ölç. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/cinematic-rendering-image-quality-settings-in-unreal-engine) |

### VP · Sanal prodüksiyon ve kamera içi efekt

LED sahnesinde fiziksel kamera, görüntü sunumu ve takip zamanı birlikte kalibre edilir. Tek Mac’te çalışan oyun döngüsü bu iş akışının kanıtı olamaz. Bu alanı mevcut oyun hedeflerinden ayrı değerlendir. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/in-camera-vfx-overview-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| VP01 | Fiziksel kameranın pozunu canlı sanal kameraya aktar | Eksik | Takip kaydını yeniden oynatıp konum, yön ve gecikmeyi ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/in-camera-vfx-overview-in-unreal-engine) |
| VP02 | LED duvarda yalnız çekime giren bölgeyi kamera perspektifiyle çiz | Eksik | Kamera yanal kayınca sanal arka planın paralaksını ve dış alanı kontrol et. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/in-camera-vfx-overview-in-unreal-engine) |
| VP03 | Birden fazla ekranı ortak sahneye bağla | Eksik | İki ekranın birleşiminden geçen nesnenin konumu ve kare numarasını karşılaştır. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/in-camera-vfx-overview-in-unreal-engine) |
| VP04 | Kamera kaydı ve görüntü sunumunu ortak saate kilitle | Eksik | Gerçek donanımda zaman kodu ile kare kilidini ayrı doğrula. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/in-camera-vfx-overview-in-unreal-engine) |
| VP05 | Sette ışık ve sahne ayarlarını uzaktan değiştir | Eksik | Yetkili kumandadan yapılan değişimin sahneye ve operatöre geri yansımasını sına. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/in-camera-vfx-overview-in-unreal-engine) |

## Dünya ve editör

### WPT · Dünyayı bölme ve bölge yükleme

World Partition yükleme kaynaklarını hücrelerden ayırır. Birbirine bağlı nesneler birlikte yüklenebilir. Luma’da tek bir kaynağın kaç komşu hücreyi bellekte tuttuğu ölçülmeli. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| WPT01 | Mevcut bir sahneyi otomatik bölgelere ayırmak | Kısmi | Üretici yalnız Dağ Vadisi için taban ve 64 yüzey dosyası çıkarıyor. Başka bir GLB ile tekrarla. | [Luma](../../scripts/valley-stream.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine) |
| WPT02 | Kamera yaklaşırken vadi yüzeyinin ayrıntılarını önceden getirmek | Var | Metal ve WebGPU turunda yakın ayrıntılar zamanında hazırdı. Yüksekliklerin tamamı baştan bellekte. | [Luma](../../output/streaming/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine) |
| WPT03 | Uzaklaşınca vadi yüzeyinin ayrıntılarını bırakmak | Var | Geri dönüş turunda yükleme ve bırakma izlendi. Bitkiler ve taşlar bu yolla boşaltılmıyor. | [Luma](../../output/streaming/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine) |
| WPT04 | Nesneleri hücreyle birlikte yükleyip boşaltmak | Eksik | Bir köyden ayrılınca evleri serbest bırak, dönünce aynı kapı durumunu geri getir. | [Luma](../../src/stream.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine) |
| WPT05 | Dünya genelindeki nesneleri bölge yükünden bağımsız tutmak | Kısmi | Vadide ortak nesneler kalıyor. Kullanıcı hangi nesnenin kalıcı olacağını seçemiyor. | [Luma](../../output/streaming/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine) |
| WPT06 | Işınlanmadan önce hedefi ikinci bir kaynaktan hazırlamak | Eksik | Mevcut kamera görünürken hedefi hazırla, hazır sinyali gelince geç. Ani kamera atlamasını tanımak bu işi karşılamıyor. | [Luma](../../src/stream/policy.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine) |
| WPT07 | Editörde yalnız seçilen harita bölgesini açmak | Eksik | Küçük bir alan seçip komşu köyün varlıklarını yüklemeden düzenle. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-in-unreal-engine) |
| WPT08 | Bir hacme girince alt seviyeyi yüklemek | Eksik | Bina girişindeki hacimden içeri yürürken iç mekânı yükle, ana dünyayı koru. | [Luma](../../ts/entry.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/level-streaming-overview-in-unreal-engine) |

### LWC · Uzak dünya koordinatları

Epic, çift hassasiyetli bir değerin dar bir parametreye aktarıldığında hassasiyet kaybedebileceğini belirtiyor. Her yeni TS komutu için uzak konumu paket girişinden görüntüye kadar sınamak gerekir. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/large-world-coordinates-in-unreal-engine-5)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| LWC01 | 100 km ötede yarım milimetrelik kamera hareketini korumak | Var | CPU izdüşüm testinde 200 adımın tamamı korundu. Metal ve WebGPU rotalarında sahne de kamerayla taşındı. | [Luma](../../output/distance/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/large-world-coordinates-rendering-in-unreal-engine-5) |
| LWC02 | Uzakta bırakılan bir nesneye tekrar tekrar dönmek | Var | CPU testinde dört gidiş dönüşten sonra 0,5 mm hareket korundu. Yolun tamamı çizilmedi. | [Luma](../../src/scene.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/large-world-coordinates-in-unreal-engine-5) |
| LWC03 | Çizim merkezi kayarken uzaktaki fizik hareketini korumak | Var | 100 km’de 19 gövdeyle yapılan deneyde referans değişince fizik durumları eşleşti. | [Luma](../../output/physics/workshop/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/large-world-coordinates-in-unreal-engine-5) |
| LWC04 | Uzakta sahne düzenleyip kayıpsız yeniden açmak | Eksik | Editörde 100 km ötede bir nesneyi 1 mm kaydır, kaydet, yeniden açıp mutlak konumu karşılaştır. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/large-world-coordinates-in-unreal-engine-5) |

### HLOD · Uzak nesneler ve hücrelerin toplu temsili

HLOD boşaltılan hücrelerin görünümünü daha ucuz temsillerle korur. Tekil nesne LOD’u bu maliyeti ölçmez. Hem ufuk siluetini hem bellekte kalan kaynakları denetle. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/world-partition-hierarchical-level-of-detail-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| HLOD01 | Uzak temsile hangi nesnelerin gireceğini belirlemek | Eksik | Köyün uzak görünümüne kule ve evleri kat, küçük avlu eşyalarını dışarıda bırak. Şu anda yalnız tekil modeller sadeleşiyor. | [Luma](../../output/static-lod/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-hierarchical-level-of-detail-in-unreal-engine) |
| HLOD02 | Kaynak hücre boşalınca koruluğun uzak örneklerini görünür tutmak | Eksik | Tekil ağaçlar gruplanıyor. Hücreden bağımsız uzak temsil üretilmiyor. | [Luma](../../src/stream.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-hierarchical-level-of-detail-in-unreal-engine) |
| HLOD03 | Bir yerleşimin farklı yapılarını tek uzak geometride birleştirmek | Eksik | Özgün hücre boşken evlerin ve kulenin siluetini koruyan birleşik modeli göster. | [Luma](../../src/stream.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-hierarchical-level-of-detail-in-unreal-engine) |
| HLOD04 | Uzak temsil için birden fazla malzemeyi tek dokuya aktarmak | Eksik | Duvardaki boya ve çatı kiremidini aynı atlasla göster, renk kaymasını yakın modelle karşılaştır. | [Luma](../../src/mesh.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-hierarchical-level-of-detail-in-unreal-engine) |
| HLOD05 | Uzak temsilleri katmanlayıp üst seviyeye devretmek | Eksik | Evden mahalleye ve mahalleden kente geçerken iki kez çizilen ya da kaybolan parçaları say. | [Luma](../../src/stream.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-hierarchical-level-of-detail-in-unreal-engine) |

### DLY · Veri katmanları ve tekrar kullanılabilir seviyeler

Epic, editör katmanlarını oyun anındaki katmanlardan ayırır. Birçok katmana dağılan içerik yükleme maliyetini artırabilir. Görünürlüğü ve bellekte olmayı ayrı ölç. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/world-partition-data-layers-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| DLY01 | Editörde bir nesne grubunu oyunu etkilemeden gizlemek | Eksik | Dekoru saklayarak zemini düzenle, oyuncu paketinde dekor görünür kalsın. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-data-layers-in-unreal-engine) |
| DLY02 | Görev sırasında yıkık ve sağlam köy arasında geçmek | Eksik | İkinci katmanı görünmeden yükle, görev tamamlanınca etkinleştir ve ilkini boşalt. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-data-layers-in-unreal-engine) |
| DLY03 | Üst katman kapalıyken alt katmanların etkinliğini sınırlamak | Eksik | İç mekân etkin kalsa bile ana bina boşaltılınca içeriğin görünmediğini doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-partition-data-layers-in-unreal-engine) |
| DLY04 | Bir nesne topluluğunu tekrar kullanılabilir seviyeye dönüştürmek | Kısmi | UI16 seçili dalları proje şablonuna kaydeder. Regent LX bariyerleri ikinci sahneye sürüklendi. Ayrı bir seviyenin akışını yönetme kapsam dışı. | [Luma](../../output/prefabs/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/level-instancing-in-unreal-engine) |
| DLY05 | Bir evin kaynağını yerinde düzenleyip bütün kopyaları güncellemek | Kısmi | UI16 açık sahnedeki bağlı örnekleri tek önizlemede günceller. Yerel çakışma ve yerleşim korunur. Kapalı sahnelere toplu uygulama açık. | [Luma](../../output/prefabs/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/level-instancing-in-unreal-engine) |
| DLY06 | Sabit dekor topluluğunu çizim için paketlemek | Eksik | Aynı binayı ayrı nesneler ve paketlenmiş örnek olarak karşılaştır, kaynak sahne düzenlenebilir kalsın. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/level-instancing-in-unreal-engine) |

### LND · Arazi geometrisi ve düzenleme

Epic’in arazi bileşenleri küçüldükçe görünürlük elemesi hassaslaşır ama CPU ve çizim yükü artabilir. Luma’da parça boyutunu kamera, gölge ve yansıma maliyetiyle birlikte seç. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/landscape-technical-guide-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| LND01 | Parçalı arazide sınırları boşluksuz birleştirmek | Var | Vadide 256 parçanın ortak köşeleri eşleşti. Yükseklik farkı sıfırdı. | [Luma](../../output/valley/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/landscape-technical-guide-in-unreal-engine) |
| LND02 | Kamera uzaklığına göre arazi geometrisini kademelendirmek | Eksik | Vadide 524.288 üçgenin konumu sabit. Komşu çözünürlükler arasında çatlak ve sıçramayı ölç. | [Luma](../../output/streaming/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/landscape-technical-guide-in-unreal-engine) |
| LND03 | Ölçekli yükseklik haritasını içe ve dışa aktarmak | Eksik | Döşenmiş 16 bit bir haritayı aç, geri yaz ve kenarlarla tepe yüksekliğini karşılaştır. | [Luma](../../scripts/valley-land.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/importing-and-exporting-landscape-heightmaps-in-unreal-engine) |
| LND04 | Araziyi fırçayla yükseltip düzleştirmek | Eksik | İki parça sınırında bir ev temeli açıp düzgün yüzeyi ölç. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/landscape-sculpt-mode-in-unreal-engine) |
| LND05 | Yol ve toprak işlerini ayrı katmanlarda geri alınabilir tutmak | Eksik | Yolu gizlediğinde alttaki özel tepe biçimi eksiksiz geri gelsin. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/landscape-edit-layers-in-unreal-engine) |
| LND06 | Arazi kaplamalarını ağırlıklarla karıştırıp elle boyamak | Kısmi | Vadi üreticisi eğim ve yüksekliğe göre kaplama dağıtıyor. Elle ağırlık boyama aracı yok. | [Luma](../../scripts/valley-land.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/landscape-paint-mode-in-unreal-engine) |
| LND07 | Eğri boyunca yol döşeyip araziyi uydurmak | Eksik | Kontrol noktası taşındığında yol geometrisi, toprak seviyesi ve kenar maskesi birlikte güncellensin. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/landscape-splines-in-unreal-engine) |
| LND08 | Fizik için arazi ayrıntısını bağımsız seçmek | Eksik | TS yükseklik örnekleri dekor yerleşiminde kullanılıyor. İki çarpışma çözünürlüğünde küre yuvarlamayı karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/landscape-collision-guide-in-unreal-engine) |

### PCG · Kurallarla içerik üretimi

Luma A03 ile elle çizilen yol ve alan üzerinde aday üretir. Düzenleyici normal proje nesneleri kaydeder. Hücrelere göre çalışma zamanı üretimi ve düğüm grafiği açık. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/procedural-content-generation-framework-node-reference-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| PCG01 | Aynı tohumla aynı araziyi yeniden üretmek | Var | Aynı tohumla konum ve normal özetleri eşleşti, farklı tohum ikisini de değiştirdi. | [Luma](../../output/valley/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/procedural-content-generation-framework-node-reference-in-unreal-engine) |
| PCG02 | Eğim ve yüksekliğe göre bitki türlerini dağıtmak | Var | Vadi betiğinde aday konumları yükseklik ve eğimle süzüyoruz. Kurallar bu sahneye özgü. | [Luma](../../game/valley.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/procedural-content-generation-framework-node-reference-in-unreal-engine) |
| PCG03 | Modellerin tabanını örnekleyerek eğimli zemine oturtmak | Var | Örnek bitki ve kayalarda çok noktalı temas denetimi var. Model değişince taban örneklerini yeniden üretmek gerekiyor. | [Luma](../../output/contact/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/procedural-content-generation-framework-node-reference-in-unreal-engine) |
| PCG04 | Üretim kurallarını bağlayıp ara sonuçlarını görsel olarak incelemek | Kısmi | Alan veya çizgi boyunca tohum, aralık, eğim, ağırlıklı modeller ve engellerle önizleme ve yeniden üretme var. Birden çok kuralın bağlandığı düğüm grafiği yok. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/procedural-content-generation-framework-in-unreal-engine) |
| PCG05 | Yaklaştıkça küçük ayrıntıları üretip uzaklaşınca silmek | Eksik | Sabit TS yerleşimi yerine yürüyüş çevresinde çalı üret, geri dönüşte kimlikleri ve sayıları karşılaştır. | [Luma](../../game/valley.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-pcg-generation-modes-in-unreal-engine) |
| PCG06 | Üretilen nesneleri kaynak katmanlarıyla birlikte yönetmek | Eksik | Kural ve üretilen nesneler aynı D1 grubunda saklanır. Veri katmanı açılıp kapandığında üretim ve uzak temsilleri henüz onu izlemez. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-pcg-with-world-partition-in-unreal-engine) |

### FOL · Bitki örtüsü, yerleştirme ve uzak görünüm

Epic aynı modelin örneklerini toplu çizerken davranışlı aktörler için ek maliyet öngörür. Luma’da dekor ve etkileşimli bitkileri ayırıp çağrı sayısının yanında toplam süreyi de ölç. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/foliage-mode-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| FOL01 | Aynı ağaç parçalarını daha az çizim çağrısıyla göstermek | Var | Orman ve gölde ana kamera çağrıları azaldı. Genel kare süresinde tutarlı bir hızlanma görülmedi. | [Luma](../../output/tree-batches.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/instanced-static-mesh-component-in-unreal-engine) |
| FOL02 | Uzaktaki çim ve ağaç gövdesini kademeli sadeleştirmek | Var | Örneklerde gövde ve çim sadeleşiyor. Yaprak kartlarının üçgen sayısı korunuyor. | [Luma](../../output/lod.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/static-mesh-automatic-lod-generation-in-unreal-engine) |
| FOL03 | Çok uzak ağaçları görüntü tabanlı temsile geçirmek | Var | Örnek çamların uzak görünümü ve geçişleri ayrı ölçüldü. Her ağaç türünde sınanmadı. | [Luma](../../output/impostors.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/impostor-baker-plugin-in-unreal-engine) |
| FOL04 | Bitkileri ve gölgelerini aynı rüzgârla hareket ettirmek | Var | Çim, eğrelti ve çamda ölçüldü. Q03-B’de aynı eğrelti otunun adı değişince rüzgâr ve bitki LOD’u kapandı. Tanı dosya adına bağımlılığı bildiriyor. | [Luma](../../output/wind-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/world-position-offset-material-functions-in-unreal-engine) |
| FOL05 | Birden çok bitki türünü fırçayla boyayıp silmek | Eksik | Fırça altında seçili bitkileri yoğunluğa göre dağıt ve yalnız seçili türü sil. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/foliage-mode-in-unreal-engine) |
| FOL06 | Mevcut örneklere değişen bitki kurallarını yeniden uygulamak | Eksik | Çalı ölçeğini değiştirip yalnız seçili bölgede güncelle, komşu çamların konumları korunsun. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/foliage-mode-in-unreal-engine) |
| FOL07 | Zemin değişince bağlantısı kopan bitkileri bulmak | Kısmi | Çevrimdışı temas denetimi mevcut. Düzenleme sonrası sorunlu örnekleri panelde seçip zemine yeniden bağlama yok. | [Luma](../../output/contact/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/foliage-mode-in-unreal-engine) |

### WTR · Göl, nehir, kıyı ve açık deniz

Epic su biçimini, araziye etkisini ve çizim ağını ayırır. Luma’da dört su sahnesinin ortak sınavı aynı dünyada akış, yansıma ve yükseklik sürekliliği olmalı. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/water-body-actors-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| WTR01 | Bir gölün kıyısını arazi kesişimiyle göstermek | Var | GLB içindeki LumaLake düğümü sınırları ve tek su seviyesini belirliyor. Kıyı ve yansımalar iki platformda incelendi. | [Luma](../../output/lake/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-body-actors-in-unreal-engine) |
| WTR02 | Eğimli nehirde köpüğü sabit kayaların çevresinden taşımak | Var | Akış haritası hazır yatak ve kayalara bağlı. Yerleşim değiştiğinde yeniden üretmek gerekiyor. | [Luma](../../output/river/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-body-actors-in-unreal-engine) |
| WTR03 | Farklı noktalarda nehrin genişliğini, hızını ve derinliğini düzenlemek | Kısmi | Yatak ve akış üretici betiğinde tanımlı. Editörde eğri kontrol noktalarını değiştirerek üretme yok. | [Luma](../../scripts/river-land.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-body-actors-in-unreal-engine) |
| WTR04 | Su sınırlarını oynatarak araziyi otomatik oymak | Eksik | Göl kenarını taşı, kıyı topografyası güncellensin ve işlem geri alınınca taban geri gelsin. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-body-actors-in-unreal-engine) |
| WTR05 | Aynı dünyada nehri göle kesintisiz bağlamak | Eksik | Göl ve nehir ayrı örneklerde. Birleşme yerinde çift yüzey, hız ve renk sıçramasını kontrol et. | [Luma](../../roadmap/parity/nature.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-meshing-system-and-surface-rendering-in-unreal-engine) |
| WTR06 | Kıyıya vuran dalganın ıslattığı kumun kurumasını göstermek | Var | Ege Koyu’nda ıslanıp geri çekilen su ve nem azalması GPU verisinde ölçüldü. Taban sabit. | [Luma](../../output/sea/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-system-in-unreal-engine) |
| WTR07 | Rüzgâr dindiğinde uzun açık deniz dalgalarını sürdürmek | Var | Luma GPU’da farklı ölçekleri FFT ile birleştiriyor. Epic’in varsayılan Gerstner modeliyle sayısal eşdeğerlik aranmadı. | [Luma](../../output/ocean/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/simulating-waves-using-the-water-waves-asset-in-unreal-engine) |
| WTR08 | Kamerayla açık denizde ilerlerken ufku doldurmak | Var | Dünya konumuna bağlı dalgalar ve uzak yüzey yaklaşık 1,9 km ötede görüntülendi. | [Luma](../../output/ocean/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-meshing-system-and-surface-rendering-in-unreal-engine) |
| WTR09 | Kamera su çizgisini geçince su altı görünümüne geçmek | Eksik | Suya dalıp çıkarken renk, görüş mesafesi ve yüzey yönünü iki taraftan denetle. | [Luma](../../roadmap/WATER.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-body-actors-in-unreal-engine) |
| WTR10 | Dalgalar üzerinde bir tekneyi yüzdürmek | Eksik | Yüzerlik için gövdenin farklı noktalarında su seviyesini örnekle, denge ve salınımı ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-buoyancy-component-in-unreal-engine) |
| WTR11 | Oyunda bir konumun su derinliğini ve akışını sorgulamak | Kısmi | Nehir ve koyda simülasyon verileri var. TS oyun koduna ortak su sorgusu sunulmuyor. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-debugging-and-scalability-options-in-unreal-engine) |
| WTR12 | Yüzeydeki uzaklık geçişlerini ağ görünümünde incelemek | Eksik | Yakın ve uzak suyun birleşimini editörde tel kafesle izle, dikiş ve gereksiz yoğunluğu bul. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/water-debugging-and-scalability-options-in-unreal-engine) |

### IMPT · Model alma, dönüştürme ve yeniden alma

Interchange, dosyanın okunmasıyla içeriğe uygulanacak kuralları ayırır. Q03-B özgün dosya özetlerini, yan dosyaları ve yükleme tanılarını saklıyor. Q07 önerisinde her dönüşümün hangi kaynaktan üretildiği izlenebilmeli. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/importing-assets-using-interchange-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| IMPT01 | Yüklenen modeli sonraki karelerde diskten tekrar okumadan kullanmak | Var | Orman ve sırt deneyinde 17 koşuda 2–92. karelerde ek okuma yok. | [Luma](../../output/load-check.txt) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gltf-file-format-support-in-unreal-engine) |
| IMPT02 | Ayrı tampon ve dokular kullanan glTF dosyasını açmak | Var | Q03-B’de KayKit koltuğu ve Poly Haven taburesi Metal ve WebGPU’da açıldı. Taburede ikili tampon ile textures alt dizinindeki üç doku yüklendi. Eksik doku için yol ve düğüm raporlandı. | [Luma](../../output/models/index.html) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gltf-file-format-support-in-unreal-engine) |
| IMPT03 | İskelet ve klipleri yüklerken bozuk veriyi reddetmek | Var | Geçersiz iskelet ve klip girdileri için hata dönüşü birim testinde sınanıyor. | [Luma](../../src/skin/tests.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gltf-file-format-support-in-unreal-engine) |
| IMPT04 | Eksik yüzey normallerini ve teğetlerini üretmek | Var | Üçgenlerde eksik normal yüz başına hesaplanıyor. Teğetler eksikse yükleyici üretiyor. | [Luma](../../src/mesh.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/interchange-import-reference-in-unreal-engine) |
| IMPT05 | Birden çok UV kümesindeki haritaları korumak | Eksik | Multi UV Test’te taban rengi ve ışık yayan doku farklı UV kümeleri istiyor. İki hedefte de UNSUPPORTED_UV_SETS ile reddediliyor. Draco sıkıştırmalı Box için ayrı bir zorunlu uzantı hatası var. | [Luma](../../output/models/results.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/interchange-import-reference-in-unreal-engine) |
| IMPT06 | Dosya gruplarına kayıtlı içe alma kuralları uygulamak | Eksik | Q03-B’de 12 model için aynı yükleme deneyi ve dosya başına tanı var. Kayıtlı ölçek, normal veya dönüştürme kuralları uygulanmıyor. Q07 bir öneri. | [Luma](../../output/models/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/importing-assets-using-interchange-in-unreal-engine) |
| IMPT07 | FBX içindeki özel çarpışma şekillerini modelle almak | Eksik | Kapı boşluğu olan bir FBX yükle, çarpışma geometrisi görünmesin ve oyuncu açıklıktan geçsin. | [Luma](../../src/mesh.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/fbx-static-mesh-pipeline-in-unreal-engine) |
| IMPT08 | Kaynak sahneyi yenilerken yerel nesne değişikliklerini korumak | Eksik | Bir modeli kaynağında değiştir. Yeniden alma sonrasında editörde taşınmış kopya konumunu korusun. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/datasmith-reimport-workflow-in-unreal-engine) |
| IMPT09 | Kaynak sahne ile editörün eklenen ve silinen nesnelerini eşitlemek | Eksik | Kaynakta bir pencere ekle, diğerini kaldır. Yenilemede yerel dekor korunarak fark listelensin. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/datasmith-reimport-workflow-in-unreal-engine) |
| IMPT10 | USD sahnesini katmanlarıyla incelemek | Eksik | Bir USD sahnesini açıp bir katmanı kapat, orijinal dosyayı değiştirmeden sonucu önizle. | [Luma](../../src/mesh.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/universal-scene-description-in-unreal-engine) |
| IMPT11 | Sahneyi glTF olarak dışa aktarmak | Eksik | İki nesneli sahneyi dışa yaz, bağımsız görüntüleyicide ölçek ve malzeme eşleşmesini kontrol et. Özel GLB üreticileri genel dışa aktarım sunmuyor. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/exporting-unreal-engine-content-to-gltf) |

### LIB · İçerik kataloğu ve bağımlılık takibi

Epic arama ve koleksiyonları dosya yerleşiminden ayırır. Luma, örnek sahne listesinden bağımsız bir varlık dizininde kaynakları ve onları kullanan sahneleri birlikte göstermeli. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/content-browser-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| LIB01 | İçeriği ada ve türe göre aramak | Var | UI10 içerik kartlarında klasör, dosya yolu, küçük resim ve açık sahnedeki kullanım sayısı bulunur. Sahne ağacı ayrıca bileşen ve çarpışmayı süzer. | [Luma](../../output/assembly/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/content-browser-in-unreal-engine) |
| LIB02 | Dosya taşımadan paylaşılabilir bir koleksiyon oluşturmak | Eksik | Farklı dizinlerdeki malzeme ve modelleri tek koleksiyona ekle, ikinci çalışma kopyasından aç. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/content-browser-in-unreal-engine) |
| LIB03 | Bir dokunun bağlı olduğu modelleri geriye doğru bulmak | Eksik | Ortak dokudan onu kullanan iki modele ve sahnelere kadar bağımlılık zincirini göster. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reference-viewer-in-unreal-engine) |
| LIB04 | Referansları koruyarak bir varlığı yeniden adlandırmak | Eksik | Q03-B’de fern.glb → specimen.glb değişikliği tek başına rüzgârı kapattı. En uzak düzeyde 2.276 yerine 3.200 üçgen kaldı. Eski yolları kullanan sahneleri güncelleyen genel bir araç yok. | [Luma](../../output/models/wind.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/working-with-assets-in-unreal-engine) |
| LIB05 | Bağımlılıklarıyla birlikte başka projeye taşımak | Eksik | Tek bir glTF modeli seç, gereken tampon ve dokularla boş projede aç. İlgisiz dosya kopyalanmasın. | [Luma](../../src/assets.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/migrating-assets-in-unreal-engine) |
| LIB06 | Ortak bir varlığı silmeden önce etkilenen sahneleri görmek | Eksik | İki sahnenin kullandığı dokuyu silmeyi dene, işlem öncesinde her iki kullanıcıyı da listele. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/working-with-assets-in-unreal-engine) |

### LEDIT · Yerel sahne editörü ve modelleme

Sahne seçimi, içerik, sahne ağacı, özellikler ve kaynaklar aynı native çalışma alanındadır. D1 projeleri düzenlenebilir. Hazır motor örnekleri ve oyunun kendi kaynakları ayrı tutulur. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/level-editor-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| LEDIT01 | Masaüstü panelinden hazır sahneler arasında geçmek | Var | İki dilde hazır sahne kartları, arama ve dört düzenlenebilir örnek. İlk açılış yerel kopya oluşturur. Sonraki açılış düzenlenen sahneyi korur. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/level-editor-in-unreal-engine) |
| LEDIT02 | Sahneyi izlerken rüzgârı, bulutları ve sisi değiştirmek | Var | Yerel panelde üç anahtar ve kamerayı sıfırlama sınandı. Değişiklikleri projeye yazma ayrı bir iş. | [Luma](../../src/editor/tests.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/level-editor-in-unreal-engine) |
| LEDIT03 | Yeni bir seviyeyi oluşturup kaydetmek ve yeniden açmak | Var | UI07 ve UI09 ile belge içinde kimlikleri koruyarak düzenle, kaydet ve yeniden aç. A03 ile üretilen gruplar da aynı belgeye yazılır. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/working-with-levels-in-unreal-engine) |
| LEDIT04 | Ağaçta ve 3B görünümde aynı nesneyi seçmek | Var | UI13 kilitleri ve görünürlüğü korunur. UI14 ile elle oluşturulan listeler, UI15 ile güncel sahneyi tarayan kurallar çağrılır. Üç sabit bariyere kopya eklenince dört, geri alınca üç nesne seçildi. | [Luma](../../output/rules/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/selecting-actors-in-unreal-engine) |
| LEDIT05 | Seçilen nesnenin özelliklerini sayısal düzenlemek | Var | UI11 ortak eksen, malzeme, çarpışma ve ışık alanlarında farklı değerleri gösterir. Düzenlenen alan yalnız ilgili nesnelerde değişir. | [Luma](../../output/selection/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/level-editor-details-panel-in-unreal-engine) |
| LEDIT06 | Nesneyi sahne içinde taşıma, döndürme ve ölçek araçlarıyla düzenlemek | Var | UI11 çoklu seçimde grup merkezini ve dünya eksenlerini kullanır. Grup ölçeği eşittir. Seçili çocuklar üstüyle birlikte bir kez hareket eder. | [Luma](../../output/selection/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/selecting-actors-in-unreal-engine) |
| LEDIT07 | Yapı parçalarını ızgaraya ve köşelere hizalamak | Var | UI06’da 100 km’de düz ve dönük duvarları önce ızgaraya sonra en yakın iki sınır köşesine taşıdık. Kalan köşe farkı 0,001 mm altında. Tekil ağ tepe noktası seçimi yok. | [Luma](../../output/studio/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/actor-snapping-in-unreal-engine) |
| LEDIT08 | Düzenlemeleri işlem bazında geri almak ve yinelemek | Var | UI11 ile üç bariyerin tek sürüklemesi bir adımda geri alındı. TS ve Rust projelerinde 12 cm hareket geri alınıp yinelendi. Geçmiş oturuma aittir. | [Luma](../../output/selection/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/multi-user-editing-overview-for-unreal-engine) |
| LEDIT09 | Sahneyi oynatıp durdurunca düzenleme durumuna dönmek | Var | UI13 ile gizli ve kilitli Regent LX, Oynat sırasında yeniden görünür. Durdurunca iki tercih de geri gelir. Bu Mac’te proje ve sahneye göre saklanır ve tek tıkla sıfırlanır. | [Luma](../../output/visibility/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-editor-interface) |
| LEDIT10 | Editörde bir geometriden diğerini çıkarıp kapı açmak | Eksik | İki kutuyla açıklık kes, çıkan geometrinin yüz yönlerini ve açık kenarlarını denetle. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/modeling-tools-in-unreal-engine) |
| LEDIT11 | Modelin UV adalarını editörde açıp paketlemek | Eksik | Bir modelin dikişlerini seçip UV’leri yeniden yerleştir, denetim dokusuyla taşmayı kontrol et. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/modeling-tools-in-unreal-engine) |
| LEDIT12 | Bir modeli basitleştirip yeni varlık olarak saklamak | Kısmi | Çalışma anında bazı statik modeller sadeleşiyor. Seçili modeli düzenleyip ayrı bir varlığa kaydetme yok. | [Luma](../../output/static-lod/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/modeling-tools-in-unreal-engine) |

### TEAM · Sürüm kontrolü ve ortak düzenleme

Epic’in çok kullanıcılı düzenlemesi ortak bir başlangıç durumu gerektirir. Seviyedeki anlık düzenlemeler ile kaydedilince paylaşılan varlıklar farklı davranır. Önce iki yerel çalışma kopyasında güvenli birleştirmeyi sına. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/source-control-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| TEAM01 | Aynı seviyedeki iki nesneyi ayrı dosyalarda değiştirmek | Eksik | İki kişinin iki farklı evdeki değişikliği tek seviye dosyasında çakışmadan birleşsin. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/one-file-per-actor-in-unreal-engine) |
| TEAM02 | Paylaşılan bir varlığı düzenlemeden önce kilitlemek | Eksik | İki editör aynı model için yazma izni istediğinde kilit sahibi görünsün. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/source-control-in-unreal-engine) |
| TEAM03 | Editörden varlık geçmişini inceleyip eski sürümü geri getirmek | Eksik | Bir modelin önceki sürümünü aç ve gördüğün sürümü geri al. Depodaki Git geçmişi tek başına bu akışı sağlamıyor. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/source-control-in-unreal-engine) |
| TEAM04 | Ortak oturuma katılırken proje sürümünü doğrulamak | Eksik | Uyumsuz başlangıç sürümüyle katılım denemesinde hangi sürümün gerektiğini göster. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/multi-user-editing-overview-for-unreal-engine) |
| TEAM05 | İki kişinin aynı nesneyi çelişkili konumlara sürüklemesini önlemek | Eksik | İlk kullanıcı nesneyi sürüklerken diğerinin hareketini engelle, işlem bitince yeniden izin ver. | [Luma](../../src/editor/panel.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/multi-user-editing-overview-for-unreal-engine) |
| TEAM06 | Seviye düzenlemelerini oturumda anlık paylaşmak | Eksik | Bir kullanıcı sandalyeyi taşırken diğerinin görünümündeki gecikmeyi ölç, bırakınca iki konumu karşılaştır. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/multi-user-editing-overview-for-unreal-engine) |
| TEAM07 | Yalnız kendi işlemlerini geri almak | Eksik | İki kullanıcı farklı nesneleri taşısın. Birincinin geri alması ikincinin değişikliğini korusun. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/multi-user-editing-overview-for-unreal-engine) |
| TEAM08 | Ortak oturumda varlık değişikliğini kaydedildiğinde paylaşmak | Eksik | Malzeme düzenlemesi kaydedilmeden diğer kullanıcıya yansımasın, kayıttan sonra iki görünüm eşleşsin. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/multi-user-editing-overview-for-unreal-engine) |

## Oyun ve ses

### ACT · Nesneler ve bileşenler · Actor

Unreal dönüşümü kök bileşende tutar. Luma proje belgesinde üst nesneyi değiştirirken dünya dönüşümünü korur. Silme ve çoğaltma alt dalı birlikte etkiler. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| ACT01 | Çalışan oyunda nesne oluşturup silmek | Var | Modeli sildikten sonra eski kimlikle oynatma kabul edilmiyor. | [Luma](../../ts/engine.test.mjs) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine) |
| ACT02 | Aynı modelin iki örneğini bağımsız taşımak | Var | İki turna tek GLB kaynağını paylaşır ve ayrı yollar izler. | [Luma](../../game/flight.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine) |
| ACT03 | Nesneyi üç eksende serbestçe döndürmek | Kısmi | D1 içinde TS ve Rust üç eksende yerel dönüş uygular. Doğrudan oluşturulan şekillerde yaw sınırı sürüyor. | [Luma](../../scripts/scenes/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine) |
| ACT04 | Hareketli bir platforma yerel dönüşümle nesne bağlamak | Kısmi | D1 grubunun hareketini alt nesne izler. Üst nesne editörde değişir. Oyun çalışırken yeni üst atama ve hareketli fizik gövdesine bağlama açık. | [Luma](../../src/scene/documents/tests.rs) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine) |
| ACT05 | Aynı oyun davranışını farklı nesnelere bileşen olarak takmak | Kısmi | Rust oyunu kendi durumunu Game içinde tutup nesneleri kimlikle izleyebilir. Motorun hecs dünyasına özel bileşen türü kaydetme yolu yok. | [Luma](../../games/amber/src/lib.rs) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine) |
| ACT06 | Her karede geçen süreye göre oyun durumunu güncellemek | Var | TS güncellemesi ve Rust Game::update süreyi alır. Rust, son tamamlanan kareyi World ile okur ve değişiklikleri Commands ile toplu iletir. | [Luma](../../src/play.rs) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine) |
| ACT07 | Nesneleri farklı güncelleme aralıklarında çalıştırmak | Kısmi | Sahne zamanını oyun kodu bölebilir. Nesne başına zamanlayıcı yok. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine) |

### RULE · Oyuncu, oturum ve kayıt · Gameplay Framework

Unreal, oyunun kurallarıyla oyuncuların gördüğü durumu ayırır. Luma’da ilk sınav, oyuncu yeniden doğduğunda puanın korunması ve sahne nesnelerinin doğru yenilenmesi. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/gameplay-framework-quick-reference-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| RULE01 | Karakter ile taşıt arasında kontrolü devretmek | Eksik | Oyuncu kimliği aynı kalmalı, giriş ve kamera tek hedefe aktarılmalı. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gameplay-framework-quick-reference-in-unreal-engine) |
| RULE02 | Oyuncu başlangıç noktası seçip yeniden doğmak | Var | H1 ile aynı karakterin ayak konumu, yürüyüşü ve kamerası sıfırlanır. Kayıttan yüklemede oyun başlangıç noktasını seçer. | [Luma](../../output/trail/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/game-mode-and-game-state-in-unreal-engine) |
| RULE03 | Oyun kuralını sahne verisinden bağımsız değiştirmek | Eksik | İki haritada aynı süreli yarış kuralını yeniden kullan, ardından serbest gezintiye geç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/game-mode-and-game-state-in-unreal-engine) |
| RULE04 | Turun bekleme, oynama ve bitiş aşamalarını yönetmek | Kısmi | Kıyı Nöbeti menü, yürüyüş, mola, bitiş ve tekrar oynama durumlarını tek oyuncu için yönetir. Ortak oturum sistemi yok. | [Luma](../../scripts/trail/src/main.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/game-mode-and-game-state-in-unreal-engine) |
| RULE05 | Karakter değişse de oyuncunun bilgilerini korumak | Eksik | Bir oyuncunun puanını karakter ömründen ayrı izle ve ikinci oyuncuyla karışmadığını doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gameplay-framework-quick-reference-in-unreal-engine) |
| RULE06 | Oyun kapatılıp açıldığında kayıtlı ilerlemeye dönmek | Var | K1 bağımsız TypeScript oyununa tek JSON kaydı sağlar. JavaScriptCore ve Chrome yeniden açılışta son işareti yükledi. Birden çok yuva ve eşitleme yok. | [Luma](../../output/trail/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/saving-and-loading-your-game-in-unreal-engine) |
| RULE07 | Büyük kayıtları oynanışı durdurmadan yazmak | Eksik | Arka planda kayıt sürerken giriş gecikmesini ve başarısız yazmada eski kaydı ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/saving-and-loading-your-game-in-unreal-engine) |

### GAS · Oyun yetenekleri, etkiler ve etiketler · GAS

Gameplay Ability System, bir etkinin sahibini, uygulanmasını ve sunumunu ayırır. Luma önce tek oyuncuda iptal edilebilen bir beceriyi sınayabilir. Ağ tahmini ayrı bir karardır. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| GAS01 | Bir beceriyi nesneye verip geri almak | Eksik | Bir eşya takılınca hızlanmayı aç, çıkarınca kullanımını kapat. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system) |
| GAS02 | Hiyerarşik etiketlerle durum sorgulamak | Eksik | Hareket.Yüzme durumunu hem kendi adı hem üst grubu ile bul. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-gameplay-tags-in-unreal-engine) |
| GAS03 | Dayanıklılık gibi değişen nitelikleri izlemek | Eksik | Harcamayı sınırla, değer değişince yalnız ilgili göstergeyi güncelle. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system) |
| GAS04 | Süreli etki uygulayıp güvenle geri almak | Eksik | İki hız etkisinin süreleri bittiğinde özgün değere dön. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system) |
| GAS05 | Bekleme süresi ve kaynak maliyetiyle etkinleştirmeyi sınırlamak | Eksik | Peş peşe iki istek geldiğinde kaynağı yalnız bir kez harca. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system) |
| GAS06 | Devam eden beceriyi iptal edip bağlı işlemleri durdurmak | Eksik | İptalden sonra gecikmiş animasyon veya görev tamamlaması eski etkiyi geri getirmesin. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system) |
| GAS07 | Oyun olayını görsel ve sesli geri bildirimden ayırmak | Eksik | Efekt kapalıyken aynı durum değişikliğini ve süreyi üret. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system) |
| GAS08 | Sunucudan önce gösterilen beceriyi ret durumunda geri almak | Eksik | Gecikmeli bir rette görseli, harcamayı ve bekleme süresini uzlaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system) |

### INP · Girdi ve kontrol düzeni · Enhanced Input

Klavye, fare ve kumanda bir eylemi paylaşır. Eşlemeler projede saklanır. Öncelikli bağlam yığını ve süre tabanlı tetikleyiciler açık. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| INP01 | Klavyeden iki eksenli hareket yönü almak | Var | WASD çapraz yönde birim uzunluğu korur. Mac ve tarayıcı girişleri sınandı. | [Luma](../../output/input/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine) |
| INP02 | Fareyle kamerayı döndürüp yakınlaştırmak | Var | Dönüş pikselden hesaplanır. Takip, kabin ve stüdyoda imleci bırakıp yeniden sürükleme 306 karede izlendi. Oyunlar başlangıç kamerasını ilk tıklamada değiştirmez. | [Luma](../../output/handling/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/input-overview-in-unreal-engine) |
| INP03 | İşaretçi konumunda tıklama ve sürüklemeyi ayırmak | Var | Kısa tıklama ve sürükleme ayrı alanlar verir. Aynı karede son tıklama tutulur. | [Luma](../../output/input/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/input-overview-in-unreal-engine) |
| INP04 | Aynı eyleme klavye ve oyun kumandası atamak | Var | U06 ile Game.json içinde bir eyleme tuş, fare ve kumanda bağlanır. İki oyunda WASD ve IJKL, tarayıcıda sanal kumanda doğrulandı. Fiziksel kumanda deneyi açık. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine) |
| INP05 | Çalışma sırasında öncelikli giriş bağlamlarını değiştirmek | Kısmi | Oyun ve görüntüleyici WASD kullanımını paylaşır. Genel bağlam yığını sunulmuyor. | [Luma](../../ARCHITECTURE.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine) |
| INP06 | Basılı tutma ve çift dokunma tetikleyicileri kurmak | Kısmi | pressed, held ve released olayları var. Basma süresi eşiğini ve çift dokunmayı oyun hesaplar. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine) |
| INP07 | Analog girişe ölü bölge ve tepki eğrisi uygulamak | Kısmi | Girdi başına işaret, çarpan ve ölü bölge ayarlanır. Merkez ve bağlantı kesilmesi sınandı. Özel tepki eğrisi yok. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine) |
| INP08 | Kumandaya süreli titreşim geri bildirimi vermek | Eksik | Destekleyen bir aygıtta titreşimi oynat, duraklamada kes. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/force-feedback-in-unreal-engine?lang=en-US) |

### CTRL · Karakter hareketi ve kamera

Unreal’ın karakter hareketi ayrı bir bileşene bağlı. Luma’nın tek çağrılı başlangıcı korunurken hareket, görünüm ve kamera ayrı ayrı değiştirilebilmeli. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| CTRL01 | Görüş yönüne göre yürüyen karakter başlatmak | Var | scene.character tek yerel karakter, kinematik kapsül ve takip kamerası kurar. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine) |
| CTRL02 | Sabit engelin önünde durup kenarı boyunca kaymak | Var | Kaide önünde duruş ve yana kaçış ölçüldü. Dekoratif glTF engel oluşturmaz. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine) |
| CTRL03 | Basamak ve eğim sınırlarında karakteri zeminde tutmak | Var | 18 cm’lik basamaktan çıkış ve iniş ile 20 derecelik rampada yere temas sınandı. | [Luma](../../src/physics/character.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine) |
| CTRL04 | Duvar araya girdiğinde takip kamerasını yaklaştırmak | Var | Kamera küre süpürmesiyle boşluğu denetler. Çok dar yerde karakter görüntüden geçici çıkabilir. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Engine/GameFramework/USpringArmComponent?application_version=5.5) |
| CTRL05 | Karakterin yerden sıçrayıp inişe geçmesini sağlamak | Eksik | Giriş örneğinde zıplayan küre var. Yerleşik karakterde sıçrama yok. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine) |
| CTRL06 | Yürüyüşten koşuya kontrollü hız değiştirmek | Eksik | Karakterin ivmesi var, ayrı koşu komutu ve koşu durumu yok. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine) |
| CTRL07 | Suya girerken yüzme hareketine geçmek | Eksik | Su çizimi var. Karakterin yüzme ve kıyıya çıkma durumları yok. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine) |
| CTRL08 | Karakterin hareketli fizik kutusunu itmesini sağlamak | Eksik | Kinematik kapsül kutulara itki aktarmıyor. U08 bu alan için bir seçenek. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine) |

### MENU · Oyun içi arayüz · UMG ve CommonUI

CommonUI açık katmana göre girdi yönlendirir. Fener Rotası’nda iki dil ve iki hedef aynı odak sırasını kullanıyor. Yerel editörün egui paneli ayrı kalır. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-ui-designer-quick-start-guide-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| MENU01 | Oyun sahnesinin üstünde canlı durum göstergesi çizmek | Var | Fener Rotası toplanan küp sayısını ve ilerleme çubuğunu birlikte güncelliyor. | [Luma](../../output/ui/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-ui-designer-quick-start-guide-in-unreal-engine) |
| MENU02 | Başlangıç menüsünden oyuna girmek ve duraklatmak | Var | Başla, duraklat ve devam et iki dilde ve iki hedefte sınandı. Molada oyun saati ilerlemiyor. | [Luma](../../output/ui/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-ui-designer-quick-start-guide-in-unreal-engine) |
| MENU03 | Farklı pencere oranlarında arayüzü kenarlara sabitlemek | Var | Geniş ekranda ve 320 piksel eninde menü sağ alt köşeyi koruyor. Metal’de 1,5× ve 2× ölçek denendi. | [Luma](../../output/ui/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-anchors-in-unreal-engine-ui) |
| MENU04 | Üst üste menülerde odağı doğru katmana yönlendirmek | Var | Ayarlar arkadaki Başla düğmesine tıklamayı engelliyor. Kapanınca odak Ayarlar düğmesine dönüyor. | [Luma](../../output/ui/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-advanced-multiplatform-user-interfaces-with-common-ui-for-unreal-engine) |
| MENU05 | Etkin giriş aygıtına göre düğme ipucu değiştirmek | Eksik | Klavye ve kumanda arasında geçerken gösterilen simge yenilensin. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-advanced-multiplatform-user-interfaces-with-common-ui-for-unreal-engine) |
| MENU06 | Sahne içine üç boyutlu bir bilgi paneli yerleştirmek | Eksik | Panel dünya konumunu korusun ve öndeki duvar tarafından örtülsün. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/widget-components-in-unreal-engine) |
| MENU07 | Bir arayüz bileşenine animasyon uygulamak | Eksik | Menüyü ekran dışından taşırken saydamlığı da kademeli değiştir. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/animating-umg-widgets-in-unreal-engine) |

### ACC · Erişilebilirlik ve yerelleştirme

Epic’in deneysel ekran okuyucu belgesi Windows ve iOS örneklerini veriyor. Luma’nın macOS VoiceOver ve tarayıcı erişilebilirliği için ayrı doğrulama gerekiyor. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/supporting-screen-readers-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| ACC01 | Menü düğmelerini ekran okuyucuyla tanımak | Eksik | Ad, rol ve seçili durumunu hem Mac hem tarayıcıda dinle. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/supporting-screen-readers-in-unreal-engine) |
| ACC02 | Özel bir bileşen için erişilebilir açıklama tanımlamak | Eksik | Simgeli bir öğenin amacını görünen metne gerek kalmadan okut. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/supporting-screen-readers-in-unreal-engine) |
| ACC03 | Yerelleştirilmiş konuşma altyazılarını açıp kapatmak | Eksik | Konuşmanın başlangıcında altyazıyı getir, bitişte kaldır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/general-engine-settings-in-the-unreal-engine-project-settings) |
| ACC04 | Dil değişiminde çevrilmiş metin ve yedek dili seçmek | Eksik | Bölgesel çeviri bulunmadığında tanımlı üst dile dön. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/localization-overview-for-unreal-engine) |
| ACC05 | Sayı, tarih ve çoğul biçimlerini etkin dile uyarlamak | Eksik | Aynı görev sayacını farklı dil kurallarında doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/localization-overview-for-unreal-engine) |

### NAV · Yol bulma ve kalabalıklar

Unreal erişilebilir yüzeyleri çarpışma verisinden çıkarır. Luma’da görünen arazi ile yürünebilir alanı ayırıp değişen parçalara yeniden yol hesaplamak gerekir. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| NAV01 | Bir karaktere engelleri aşan rota buldurmak | Eksik | Karakter elle yöneltiliyor. Duvarın arkasındaki hedefe yürünebilir bir yol üret. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine) |
| NAV02 | Boyuta göre geçilebilir yolları seçmek | Eksik | Dar kapıdan geçen küçük karakterle kapıyı dolaşan büyük karakteri karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine) |
| NAV03 | Yüzey maliyetine göre rota seçmek | Eksik | Çamuru pahalı işaretleyince daha uzun taş yolu seçtir. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine) |
| NAV04 | Kopuk yürüyüş bölgelerini özel geçişle bağlamak | Eksik | Tek yönlü atlama noktasından geç ve ters yönde yeni yol ara. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine) |
| NAV05 | Çalışırken değişen engelde rotayı yenilemek | Eksik | Kapı kapanınca etkilenen karoları yenile ve eski rotayı bırak. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine) |
| NAV06 | Karşılaşan karakterlerin birbirini dolaşmasını sağlamak | Eksik | Zıt yönde ilerleyen iki grubun dar geçitte sıkışma süresini ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine) |

### BOT · Oyun içi yapay zekâ ve kararlar

Unreal algı, hedef seçimi ve eylem yürütmeyi ayırır. Luma’da hazır bir uçuş eğrisi karakterin ortamına göre karar verdiğini kanıtlamaz. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/artificial-intelligence-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| BOT01 | Görüş ve işitmeyle hedefi edinip unutmak | Eksik | Ses kesilip görüş kaybolduktan sonra son algının zaman aşımını doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/ai-perception-in-unreal-engine) |
| BOT02 | Ortak karar verisiyle görev değiştirmek | Eksik | Behavior Tree bir Blackboard anahtarı değişince beklemeyi kesip hedefi izlesin. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/behavior-trees-in-unreal-engine) |
| BOT03 | Hiyerarşik durumlarda eşzamanlı görev yürütmek | Eksik | StateTree benzeri bir düzende alt durum değişirken üst durumun izleme işi sürsün. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-state-tree-in-unreal-engine) |
| BOT04 | Çevredeki en uygun noktayı puanla seçmek | Eksik | EQS gibi görünürlüğü ve yol uzunluğunu birlikte değerlendirip erişilemeyen adayı çıkar. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/environment-query-system-overview-in-unreal-engine) |
| BOT05 | Etkileşim yerini tek karaktere ayırmak | Eksik | Smart Objects benzeri düzende iki karakter aynı sandalyeye talip olsun, biri ayrılınca sıra değişsin. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/artificial-intelligence-in-unreal-engine) |
| BOT06 | Karakterin neden durduğunu oyunda incelemek | Eksik | Seçilen karakterin geçerli hedefini, algısını ve karar dalını aynı anda göster. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/ai-debugging-in-unreal-engine) |

### NET · Çok oyunculu oyun ve eşleme

Unreal’da oyun durumunun yetkisi sunucudadır. Deneysel ve isteğe bağlı Iris’i temel ağ desteğiyle bir tutmamak gerekir. Luma’nın kare paketi yerel iletişimi çözüyor. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/networking-overview-for-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| NET01 | Aynı dünyayı bir sunucu ve iki oyuncuyla çalıştırmak | Eksik | İki istemcinin gördüğü nesneleri ve sunucunun kesin durumunu karşılaştır. | [Luma](../../Cargo.toml) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/networking-overview-for-unreal-engine) |
| NET02 | Oyuncusuz bağımsız oyun sunucusu çalıştırmak | Eksik | Pencere ve GPU olmadan oturumu başlatıp dışarıdan katıl. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/networking-overview-for-unreal-engine) |
| NET03 | Sonradan katılan oyuncuya güncel durumu aktarmak | Eksik | Daha önce açılmış kapı yeni istemcide açık başlasın. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/networking-overview-for-unreal-engine) |
| NET04 | Ağ üzerinden yetkili işlem çağırmak | Eksik | RPC çağrısını nesne sahibi ve diğer istemciyle dene, sunucu sonucunu denetle. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/remote-procedure-calls-in-unreal-engine) |
| NET05 | Gönderilen nesneleri oyuncunun bölgesine göre sınırlamak | Eksik | Replication Graph benzeri dağıtımda oyuncu hücre değiştirince alınan nesneleri ve baytları ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/replication-graph-in-unreal-engine) |
| NET06 | Ağ bütçesi dolunca kritik değişikliklere öncelik vermek | Eksik | Düşük bantta yakındaki hareketin gecikmesini uzaktaki süs nesneleriyle karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/introduction-to-iris-in-unreal-engine) |
| NET07 | Oturumu kaydedip başka kameradan oynatmak | Eksik | Kayıtta belirli bir ana atla, nesne konumlarını özgün oturumla karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-the-replay-system-in-unreal-engine) |

### ONLINE · Çevrimiçi hizmetler

Epic, Unreal’ın Online Services eklentisini Beta olarak işaretliyor. Luma önce çevrimdışı oynanışı korumalı ve hesap sağlayıcısını oyun kurallarından ayırmalı. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| ONLINE01 | Oyuncu hesabıyla giriş yapmak | Eksik | Oturum süresi dolunca çevrimdışı ilerlemeyi koru ve tekrar giriş yap. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine) |
| ONLINE02 | Lobiye katılıp birlikte oyun başlatmak | Eksik | Davet, hazır durumu ve bir üyenin ayrılmasını iki hesapla doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine) |
| ONLINE03 | Uygun oyun oturumunu bulup bağlanmak | Eksik | Dolu ve sürümü farklı oturumları ele, uygun olana katıl. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine) |
| ONLINE04 | Kalıcı başarı açmak | Eksik | Aynı koşulu iki kez sağlayınca hesapta tek başarı saklansın. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine) |
| ONLINE05 | Puanı sıralama tablosunda yayımlamak | Eksik | İki oyuncunun farklı puanlarından sonra sıralamayı yeniden oku. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine) |
| ONLINE06 | Oyuncu kaydını başka cihazda sürdürmek | Eksik | Bir cihazda oluşturulan kullanıcı dosyasını aynı hesabın ikinci cihazında okuyup ilerlemeyi karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine) |

### RIGID · Katı cisimler ve temas

Chaos tek bir paket içinde farklı simülasyonlar sunar. Luma’da Rapier’in doğrudan yapabildikleri ile oyunun TypeScript üzerinden çağırabildiklerini ayrı sınamak gerekir. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| RIGID01 | Kutu ve küreleri yerçekimiyle birbirine çarptırmak | Var | Sabit zeminli atölyede 100 km ötede dahi on domino devrildi. | [Luma](../../output/physics/workshop/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine) |
| RIGID02 | Uyuyan cismin desteği kalktığında düşmesini sağlamak | Var | Tek küre ve zemin testinde kaydırma ve desteğin kaldırılması sınandı. | [Luma](../../src/physics/tests.rs) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine) |
| RIGID03 | Çizim hızından bağımsız fizik yürütmek | Var | 120 Hz sabit fizik adımıyla 30, 60 ve 120 Hz sentetik döngüde örneklenen konumlar eşleşti. | [Luma](../../output/physics/workshop/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-sub-stepping-in-unreal-engine) |
| RIGID04 | Kayganlığı ve sıçramayı yüzeye göre belirlemek | Eksik | Oyun kodundan buz ve kauçuk seçip aynı başlangıç hızında durma mesafesini karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physical-materials-in-unreal-engine) |
| RIGID05 | Temas katmanlarını ve engellemeden geçiş olayını tanımlamak | Eksik | Algı bölgesinde yalnız seçilen nesne türünden giriş ve çıkış al. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/collision-in-unreal-engine---overview) |
| RIGID06 | Dünyada verilen iki nokta arasındaki ilk engeli sorgulamak | Kısmi | Ekrandan statik glTF parçası seçiliyor. Genel amaçlı fizik ışını ve şekil taraması eksik. | [Luma](../../output/picking/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/traces-in-unreal-engine---overview) |
| RIGID07 | Kapıyı sınırları olan menteşeye bağlamak | Eksik | İki gövdeyi tek eksende bağla, itildiğinde belirlenen açıda durdur. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-constraints-in-unreal-engine) |
| RIGID08 | İçe alınan modele çarpışma şekli bağlamak | Kısmi | D1 modelinde merkezî sabit kutu aynı düğüme bağlanır. Regent zemini bu yolla çalışır. Kayayı izleyen özel bir şekil ve üçgen yüzeyler açık. | [Luma](../../output/assembly/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/collision-in-unreal-engine---overview) |

### CHAOS · Yıkım ve şekil değiştiren cisimler

Kumaş, kırılma ve karakter fiziği ayrı veri ister. Önce hareketli kemik ile çarpışma şekli arasında doğrulanabilir bir bağlantı kurulmalı. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| CHAOS01 | Karakteri darbe sonrası eklemli fizik hareketine geçirmek | Eksik | Ragdoll başlayınca uzuvların eklem sınırını ve animasyona dönüşü izle. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine) |
| CHAOS02 | Önceden bölünmüş bir duvarı darbeyle kırmak | Eksik | Geometry Collection benzeri yapıda yalnız eşiği aşan bölgeler ayrı gövdelere dönüşsün. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine) |
| CHAOS03 | Kuvveti uzamsal alanla uygulamak | Eksik | Alan içine ve dışına düşen eş kütleli cisimlerin hız değişimini karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine) |
| CHAOS04 | Kumaşı iskelete sabitleyip serbest uçları simüle etmek | Eksik | Omza sabit kumaşın serbest kısmında çarpışmayı ve gerilmeyi kontrol et. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/clothing-tool-in-unreal-engine) |
| CHAOS05 | Yumuşak dokunun çarpışmada biçim değiştirmesini sağlamak | Eksik | Chaos Flesh örneğindeki gibi hacmin basınç altında değişip yük kalkınca toparlanmasını ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine) |

### VEH · Tekerlekli araçlar

Luma üç araçta tek şasiye tekerlek kuvvetlerini uygular. Koptuğunda panel ve tekerlek basit birer fizik gövdesi olur. Görsel katlar ve aşınma parçaya bağlı kalır. Eşlenmiş Chaos deneyi, fiziksel sac deformasyonu, eklemli araçlar ve ağ eşitlemesi açık. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/how-to-set-up-vehicles-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| VEH01 | Tekerlek süspansiyonunu zeminle birlikte çalıştırmak | Var | Vela ve Kora’da tek teker tümseğinde sol yay 58 ve 47,82 mm sıkıştı. Gövde 27,81 ve 22,09 mm yükseldi. Kora’nın 40 bağlantısı teker pozlarını izliyor. Boşta kalan teker kütle, yay ve sönümle açılıyor. | [Luma](../../output/vehicles/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/how-to-set-up-vehicles-in-unreal-engine) |
| VEH02 | Tahrik, direksiyon ve frenle aracı sürmek | Var | Üç araçta 120 Hz fizik, tam gazla sağ ve sol dönüş, fren ve sıfırlama sınandı. R08 hasarı isteğe bağlıdır. R09’da kopan parçalar araçlara, zemine ve birbirine çarpar. Görsel ezikler ve boya izleri kopunca korunur. R10 ile cam çatlayıp kırılır, darbe alan far kararır ve tampon sarkar. R11 basınç kaybını, jantı ve rot sapmasını sürüşle ilişkilendirir. R12 temasın yerine ve süresine göre iki yanda çizik, kapıda göçük, tavanda ezik ve camda açıklık üretir. R13 ile parça başına 12 iz, sac katlanması, astar ve açık metal var. R14 yerel temas ve kalıcı çarpışma hacmi, R15 mekanik arızalar ekler. Üç araç ve 24 düzenlenebilir deney var. | [Luma](../../output/impact/systems/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/how-to-set-up-vehicles-in-unreal-engine) |

### CLIP · İskelet animasyonu ve geçişler

Unreal tek klip, otomatik durum geçişi ve katmanlı oynatımı ayrı araçlarla sunar. Luma’da başarılı bir karışım testi karar sistemini de kanıtlamaz. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-sequences-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| CLIP01 | İskeletli modelin klibini adıyla oynatmak | Var | Turnanın 23.912 köşesinde GPU pozu CPU ile karşılaştırıldı, güneş gölgesi değişti. | [Luma](../../output/animation/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-sequences-in-unreal-engine) |
| CLIP02 | Aynı modeli farklı evre ve hızlarda oynatmak | Var | İkinci turna 0,83 saniyeden 0,91 hızla bağımsız oynuyor. | [Luma](../../output/animation/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-sequences-in-unreal-engine) |
| CLIP03 | Klip değişimini yarıda tersine çevirmek | Var | Turnada geri dönüş anında ölçülen kanat ucu sıçraması 0 m. Hız sürekliliği yaklaşık. | [Luma](../../output/transitions/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-blueprints-in-unreal-engine) |
| CLIP04 | Durum kurallarıyla animasyon seçmek | Var | N03-B iki gezginde hız, etkileşim, çıkış fazı, kesinti ve elle devralmayı sınar. Ayrı yürüme ve durma eşikleri var. Ayak sabitleme yok. | [Luma](../../output/animator/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/state-machines-in-unreal-engine) |
| CLIP05 | Hız ve yöne göre birden çok klibi harmanlamak | Eksik | Blend Space gibi iki boyutlu örneklemede çapraz hareketi ve ara hızları dene. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/blend-spaces-in-unreal-engine) |
| CLIP06 | Klibin belirli anında oyun olayı göndermek | Kısmi | Kanat sesi klibi, Kıyı Nöbeti adımları gerçek mesafeyi izler. Tekil klip işareti ve ayak olayı yok. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-notifies-in-unreal-engine) |
| CLIP07 | Yürürken üst gövdede ayrı bir klip oynatmak | Eksik | El sallama sırasında bacakların önceki yürüyüş ritmini koruduğunu doğrula. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-montage-in-unreal-engine) |
| CLIP08 | Kök kemik hareketiyle karakteri taşımak | Eksik | Uçuş rotasını oyun kodu veriyor. Klibin yer değiştirmesini çarpışmalı yürüyüşe aktarmayı dene. | [Luma](../../game/flight.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/root-motion-in-unreal-engine) |

### RIG · İskelet uyarlama ve hareket seçimi

Unreal’da farklı vücut oranları için kemik zincirleri eşlenir. Luma’da ikinci bir iskeletle sınamadan hazır yürüyüşü genel uyarlama olarak sunmamak gerekir. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/control-rig-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| RIG01 | Ayakları basamağa göre yerleştirmek | Kısmi | Çam Geçidi’nde temas ölçüldü. Ayak uyarlaması belirli bir iskeletle sınırlı. | [Luma](../../output/character/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/pose-warping-in-unreal-engine?lang=en-US) |
| RIG02 | Bir elin erişilebilir hedefi izlemesini sağlamak | Eksik | Hareketli tutamağa uzanan kol için bilek hatasını ve dirsek yönünü izle. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/control-rig-in-unreal-engine) |
| RIG03 | Klibi farklı oranlara sahip iskelete taşımak | Eksik | IK Retargeting ile aynı hareketi kısa ve uzun bacaklı iki karakterde karşılaştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/ik-rig-animation-retargeting-in-unreal-engine) |
| RIG04 | Harekete uygun pozu bir arşivden seçmek | Eksik | Motion Matching benzeri aramada ani dönüşte seçilen giriş pozunu ve ayağın kaymasını ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-matching-in-unreal-engine) |
| RIG05 | Atlama klibini engelin gerçek konumuna uyarlamak | Eksik | Motion Warping gibi farklı uzaklıklarda yaklaşma ve iniş noktasını düzelt. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-warping-in-unreal-engine) |

### AUDIO · Konuma bağlı ses ve karıştırma

Unreal ses kaynağı, dinleyici ve ortam etkilerini ayırır. Luma’nın ölçülen stereo yön ve uzaklık davranışını koruyup oda akustiğini bağımsız sınamak gerekir. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| AUDIO01 | Birden çok ortam sesini bağımsız döndürmek | Var | Rüzgâr 10,25 ve su 9,75 saniyelik döngülerde birlikte çalıyor. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |
| AUDIO02 | Hareketli kaynağı kameraya göre yönlendirmek | Var | Kamera ters dönünce güçlü kanal yer değiştirdi. 6 m’den 30 m’ye giderken düzey yaklaşık 11,1 dB düştü. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |
| AUDIO03 | Klip değişirken bağlı sesi yumuşakça kısmak | Var | İki kuşun kanat sesleri kendi uçuş hızlarına ve geçişlerine bağlı. Ortam sesleri kesilmiyor. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |
| AUDIO04 | Tek kaynağı diğerlerini bozmadan durdurup sürdürmek | Eksik | Genel yaşam döngüsü kurtarması var. Oyun kodundan tek ses denetimi sunulmuyor. | [Luma](../../output/sound/lifecycle/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |
| AUDIO05 | Ses kaynağıyla dinleyici arasındaki duvarı hesaba katmak | Eksik | Araya engel girince seviyeyi ve yüksek frekans kaybını ayrı ölç. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |
| AUDIO06 | İç ve dış mekânın yankısını yumuşak değiştirmek | Eksik | İki hacim arasında yürürken yankı kuyruğunu ve geçişteki seviye farkını izle. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/audio-volumes-in-unreal-engine?lang=en-US) |
| AUDIO07 | Aynı anda çalan seslere öncelik ve sayı sınırı koymak | Eksik | Kapasiteyi aşınca önemli diyalog korunurken uzak efektler geri çekilsin. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |
| AUDIO08 | Konuşma başladığında ortam grubunu otomatik kısmak | Eksik | Konuşma bitince ortamın önceki seviyesine kademeli döndüğünü ölç. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |

### DSP · Üretken ses ve müzik · MetaSounds ve Quartz

MetaSounds işlem düğümleriyle ses üretir. Quartz müziğin zamanlamasını düzenler. Luma’nın çevrimdışı sentezlenmiş kayıtları bu iki işlevi sağlamıyor. [Epic ↗](https://dev.epicgames.com/documentation/en-us/unreal-engine/metasounds-reference-guide-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| DSP01 | Oyun çalışırken parametrelerle ses sentezlemek | Eksik | Rüzgâr hızını değiştirip aynı kaynağın tayfını ve genliğini dinamik değiştir. | [Luma](../../output/sound/README.md) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/metasounds-reference-guide-in-unreal-engine) |
| DSP02 | Tek bir ses tanımını değişik parametrelerle yeniden kullanmak | Eksik | MetaSounds Preset gibi temel tanımı paylaşan iki kuşun çağrı aralığını ayrı ayarla. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/metasounds-reference-guide-in-unreal-engine) |
| DSP03 | Bir ses tetikleyicisini diğerinin sonuna bağlamak | Eksik | Döngünün bitişinde bir sonraki sesin ilk örneğini kesintisiz çalıştır. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/metasounds-reference-guide-in-unreal-engine) |
| DSP04 | Müzik bölümünü ölçü başında değiştirmek | Eksik | Quartz benzeri bir ses saatinde oyun karesi gecikse de müzikal geçişin örnek konumunu koru. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/audio-in-unreal-engine-5) |
| DSP05 | Bir ses grubuna ortak işlem zinciri uygulamak | Eksik | Submix ile yalnız ortam grubuna filtre uygula, konuşma kanalını değişmeden tut. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine) |

## Üretim ve araçlar

### BP · Oyun mantığı · Blueprint ve kod

Native Kod paneli TypeScript dil servisi ve rust-analyzer ile çalışır. Oyunlar aynı sahne ve çiziciyi kullanır. Blueprint benzeri bir araç planlanmıyor. Adım adım hata ayıklama açık. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/overview-of-blueprints-visual-scripting-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| BP01 | Motoru derlemeden temel bir sahne yaz | Var | Yerel Kod panelinde proje dosyaları açık. TS sıcak yenilenir. Rust değişikliğinde oyun yeniden derlenir. Güvenilen projede tamamlama ve tanıma gitme var. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-blueprints-visual-scripting-in-unreal-engine) |
| BP02 | Zıplamayı yalnız zemindeyken tetikle | Var | Giriş örneğinde yükseklik koşulu havada yinelenen tıklamayı reddediyor. | [Luma](../../game/input.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-blueprints-visual-scripting-in-unreal-engine) |
| BP03 | Aynı davranışı parametreli bir şablondan üret | Kısmi | TS işlevleri yeniden kullanılabilir. Editörden ayarlanabilen örnek ve kalıtım sözleşmesi yok. | [Luma](../../ts/entry.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-blueprints-visual-scripting-in-unreal-engine) |
| BP04 | Kod yazmadan olay ve koşul düğümlerini bağla | Eksik | Panelde olay grafiği kurup çalıştırma yok. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-blueprints-visual-scripting-in-unreal-engine) |
| BP05 | Çalışan nesnenin alanlarını türleriyle keşfet | Kısmi | TS tipleri ve Rust’ta son tamamlanmış kareyi okuyan World sorguları var. Canlı alan ve yöntem şeması sunulmuyor. | [Luma](../../src/game.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/reflection-system-in-unreal-engine) |
| BP06 | Oyun mantığını kesme noktasında durdur ve değişkeni izle | Eksik | Yerel betik çalıştırıcısında ortak adımlama arayüzü yok. | [Luma](../../src/script.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/blueprint-debugging-example-in-unreal-engine) |

### MOD · Projeler, modüller ve eklentiler

J06-A native proje merkezinde J01-B araçlarını kullanır. TS ve Rust kendi girişlerinden aynı şemayla çalışır. Motor sürümleri arasında taşıma ve eklenti uyumu açık. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/plugins-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| MOD01 | Motor dosyasına dokunmadan ikinci oyun oluştur | Var | Native merkezden oluşturulan TS ve Rust oyunları bağımsız açıldı, düzenlendi ve iki hedefe paketlendi. Motor örneklerinin kodu salt okunur. | [Luma](../../output/workbench/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-directory-structure) |
| MOD02 | Editörü oyuncu paketinin dışında tut | Var | 3.1 güncellemesi 191 proje dosyasını korudu. Beş Mac ve beş WebGPU oyuncusunun dosya ve lisansları denetlendi. Editör ve MCP araçları oyuncuların dışında. | [Luma](../../output/preview-3/update/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-modules) |
| MOD03 | Derleme sırasında oyun modüllerinin bağımlılıklarını ayır | Var | Kehribar kendi Cargo.toml ve Cargo.lock dosyalarını kullanıyor. WASM bağımlılıkları ve macOS test araçları ayrı tanımlı. | [Luma](../../games/amber/Cargo.toml) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-modules) |
| MOD04 | Bileşeni eklentiyle ekle ve sürüm uyumunu denetle | Eksik | Oyun için sürümlü eklenti tanımı ve açılışta uyum denetimi yok. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/plugins-in-unreal-engine) |
| MOD05 | Bir oyun özelliğini yükle, etkinleştir ve kaldır | Eksik | Sahne değiştirme bağımlılıklarıyla yüklenebilen bir oyun özelliği sunmuyor. | [Luma](../../src/scene.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/API/Plugins/GameFeatures/UGameFeaturesSubsystem) |
| MOD06 | Dış araçla native editöre komut ekle | Eksik | Editörün dışarı açılan komut veya panel kayıt API’si yok. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/plugins-in-unreal-engine) |

### LIVE · Sıcak yenileme · Live Coding

Sıcak yenileme ve durum aktarımı TypeScript oyununa ait. Rust oyunu yeniden derlenip başlatılır. Her iki yolda da eski nesne kimliklerinin yeni oturuma taşınmadığını denetle. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/using-live-coding-to-recompile-unreal-engine-applications-at-runtime)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| LIVE01 | Kaydettiğinde değişen oyun kodunu yeniden hazırla | Var | Geliştirme sırasında oyun paketi izleniyor. | [Luma](../../scripts/bundle.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-live-coding-to-recompile-unreal-engine-applications-at-runtime) |
| LIVE02 | Çalışan oyunun kullanıcı durumunu yenilemede taşı | Var | Açıkça saklanan JSON alanları taşınır. Genel bellek görüntüsü alınmıyor. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-live-coding-to-recompile-unreal-engine-applications-at-runtime) |
| LIVE03 | Bozuk yeni betikte son çalışan oyunu koru | Var | Mac’te yeni komutlar doğrulanmadan eski bağlam değişmiyor. | [Luma](../../src/script.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-live-coding-to-recompile-unreal-engine-applications-at-runtime) |
| LIVE04 | Başarılı yenilemede eski seçimi yeni nesneye uygulama | Var | Otomobil örneğinde eski isabetin düşürülmesi test ediliyor. | [Luma](../../src/script.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-live-coding-to-recompile-unreal-engine-applications-at-runtime) |
| LIVE05 | Çalışırken yerel motor fonksiyonunu değiştir | Eksik | J05-B bağımsız Rust oyun kodunu da motordaki değişiklikler gibi yeniden derlemeyi gerektiriyor. | [Luma](../../roadmap/RUST-GAME.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-live-coding-to-recompile-unreal-engine-applications-at-runtime) |
| LIVE06 | Değişen durum şemasını eski projeye güvenli taşı | Eksik | Luma için ek test. Eski veriyi taşı, uyuşmazlıkta son sağlam duruma dön. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/versioning-of-assets-and-packages-in-unreal-engine) |

### RDG · Çizim geçişleri · Render Dependency Graph

Geçiş bağımlılıklarını bilmek kullanılmayan işi eleme ve geçici belleği paylaşma olanağı verir. Önce mevcut sırada gereksiz işi ölçelim. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/render-dependency-graph-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| RDG01 | Bir çizim yolunu iki GPU arka ucunda çalıştır | Var | Ortak wgpu hattı Metal ve WebGPU’da eşlenmiş karelerle sınandı. | [Luma](../../output/platform/index.html) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/graphics-programming-overview-for-unreal-engine) |
| RDG02 | Kullanılmayan geçişi o karede atla | Kısmi | Bazı geçişler koşullu. Tüketiciden otomatik geriye izleme yok. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/render-dependency-graph-in-unreal-engine) |
| RDG03 | Kaynak okuma ve yazma sırasından çizim planı üret | Eksik | Geçiş sırası motor kodunda açıkça belirleniyor. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/render-dependency-graph-in-unreal-engine) |
| RDG04 | Ömrü çakışmayan geçici çizim hedeflerini aynı belleğe yerleştir | Belirsiz | Sürücüden bağımsız gerçek tepe bellek ve kaynak ömrü ölçümü yok. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/render-dependency-graph-in-unreal-engine) |
| RDG05 | Hesap ile çizimin paralel yürüdüğünü doğrula | Belirsiz | GPU süre aralıklarının örtüşmesi tek başına paralellik kanıtı sağlamıyor. | [Luma](../../output/reflection-cost/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/render-dependency-graph-in-unreal-engine) |
| RDG06 | Geçiş bazında GPU zamanlarını kaydet | Var | Desteklenen bağdaştırıcıda zaman sorguları ayrı turda çalışıyor. | [Luma](../../src/profile.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/render-dependency-graph-in-unreal-engine) |
| RDG07 | Geçişlerin bağımlılıklarını yakalanan karede gez | Eksik | Profilde süreler var. Kaynak bağlantılarını gösteren grafik yok. | [Luma](../../output/gpu-profile.html) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/render-dependency-graph-in-unreal-engine) |

### TRACE · Kare, bellek ve takılmalar · Unreal Insights

Bir zaman penceresi bekleme içerebilir. Oyun adımı, gönderim ve gerçek sunum kayıtlarını ilişkilendirip ölçülemeyen aralıkları saklayalım. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/unreal-insights-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| TRACE01 | Canlı oyunda kare süresi dağılımını kaydet | Var | H15 gerçek editör sunumlarını, düzenleme, stüdyo ve sürüş evrelerini ve 75 saniyelik uzun turu ayrı inceler. Beklemede tutulan görüntü FPS sayılmaz. | [Luma](../../output/handling/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-insights-in-unreal-engine) |
| TRACE02 | Isınma ve ilk görünür kareyi ayır | Var | Açılış ve ölçüm aralıkları ayrı kaydedildi. | [Luma](../../output/live/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-insights-in-unreal-engine) |
| TRACE03 | Anlık CPU ve GPU maliyetini çalışan oyunda göster | Kısmi | Panel ve profil dosyaları var. Tam zaman çizelgesi ayrı inceleniyor. | [Luma](../../output/editor.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/stat-commands-in-unreal-engine) |
| TRACE04 | Bir takılmayı sunumdan oyun adımına geri izle | Kısmi | H16 Metal’de giriş örneği, gövde pozu, yüzey beklemesi, GPU komutları ve ekrandaki kareyi bağlar. Chrome’da aynı eşleme ve uzun duraksamaların giderildiğine ilişkin kanıt eksik. | [Luma](../../output/handling/h16/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-insights-in-unreal-engine) |
| TRACE05 | İş parçacıklarında bekleme nedenini ve çağrı zincirini izle | Eksik | Ölçüm noktaları belirli oyun ve çizim adımlarıyla sınırlı. | [Luma](../../src/live.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/timing-insights-in-unreal-engine) |
| TRACE06 | Büyüyen belleği ayıran koda kadar izle | Kısmi | Q03-B her yüklenen modelin geometri ve doku baytlarını ayrı bildiriyor. Süreç belleği, ayırma çağrısı, kaynak ömrü ve sürücünün tepe tüketimi birlikte izlenmiyor. | [Luma](../../output/models/results.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/memory-insights-in-unreal-engine) |
| TRACE07 | Bölge yüklemesini karedeki beklemeyle ilişkilendir | Kısmi | GI geçiş kaydı ve vadi dosya deneyi ayrı tutuluyor. Birleşik iz eksik. | [Luma](../../output/regions/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-insights-in-unreal-engine) |
| TRACE08 | Kayıttaki ölçüm eksiklerini gerçek sıfırdan ayır | Var | Eksik GPU örnekleri ve Metal sunum zamanı ayrı ele alınıyor. | [Luma](../../output/reflection-cost/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-insights-in-unreal-engine) |

### PSO · İlk kullanım · PSO ve derleme

Geç hazır olan bir çizim hattı takılma yaratabilir. Hazır olana dek nesneyi gizlemek kalite riski taşır. Önce soğuk açılışta nedenini ayıralım. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/pso-precaching-for-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| PSO01 | Çizim hattını sahne kullanmadan önce hazırla | Kısmi | WGSL düzenleri kodda belirleniyor. Her varyantın ilk çizim öncesi hazır olduğu ölçülmedi. | [Luma](../../src/pipeline.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/pso-precaching-for-unreal-engine) |
| PSO02 | İlk kullanımda atlanan veya geç kalan varyantları say | Eksik | Hazırlık ve ilk kullanım işaretleri aynı anahtarla izlenmiyor. | [Luma](../../src/profile.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/pso-precaching-for-unreal-engine) |
| PSO03 | Oturumlar arasında derlenmiş hattı yeniden kullan | Belirsiz | Sürücü önbelleğinin etkisini ayıran soğuk ve sıcak deney yok. | [Luma](../../src/pipeline.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/pso-precaching-for-unreal-engine) |
| PSO04 | Ön ısıtma işini kare bütçesine ve belleğe göre sırala | Eksik | Oyun için önceliklendirme ve sınır deneyi yok. | [Luma](../../src/renderer.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/pso-precaching-for-unreal-engine) |
| PSO05 | Gezilen varyantları hedef grafik API’sine özel önbellekte paketle | Eksik | Hedefe göre kayıt, birleştirme ve sürüm yönetimi yok. | [Luma](../../scripts/package-macos.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/manually-creating-bundled-pso-caches-in-unreal-engine) |

### COOK · Varlık hazırlama, önbellek ve dağıtım

İki dilin paketleyicisi açık varlık listesi, glTF yan dosyaları ve lisans bildirimlerini birleştirir. Tüm oyun durumlarının kullandığı ana varlıkları otomatik bulma ve temiz cihaz deneyi açık. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/build-operations-cooking-packaging-deploying-and-running-projects-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| COOK01 | Oyun ve varlıklarını yerel Mac uygulamasına paketle | Var | Önizleme 3.1 arşivindeki beş oyun yerel imzayla açıldı. MetalFX kapalı ve açık 24 gerçek kare denendi. Önceki J01 deneyi iki uygulamayı proje klasörleri silindikten sonra da açtı. | [Luma](../../output/preview-3/update/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/build-operations-cooking-packaging-deploying-and-running-projects-in-unreal-engine) |
| COOK02 | Seçilen sahnelerin bağımlılığındaki varlıkları paketle | Kısmi | J01-B Game.json listesinden kullanılan glTF tamponlarını ve dokuları buluyor. TS tanısı gözlenen eksik seçimi bildirir. Oyun dalları için ana varlıklar elle seçilir. | [Luma](../../scripts/projects/resources.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/packaging-your-project) |
| COOK03 | Hedefe göre içerik dönüştür ve tekrar üret | Kısmi | Vadi gibi örneklerin özel üreticileri var. Q03-B özgün model ve yan dosyaları özetleriyle denetliyor. Q07’deki genel dönüştürme yolu henüz öneri. | [Luma](../../output/models/sources.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/build-operations-cooking-packaging-deploying-and-running-projects-in-unreal-engine) |
| COOK04 | Türetilmiş içeriği değişiklik anahtarıyla ekipçe paylaş | Eksik | Sürüm ve girdilerle yönetilen ortak içerik önbelleği yok. | [Luma](../../scripts/bundle.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/using-derived-data-cache-in-unreal-engine) |
| COOK05 | İlk kurulum ile sonradan gelecek içerikleri böl | Kısmi | Vadide ayrı bölge dosyaları var. Genel kurulum paketi bağımlılıkları eksik. | [Luma](../../output/streaming/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/preparing-assets-for-chunking-in-unreal-engine) |
| COOK06 | Yalnız değişen parçalarla güncelleme yayımla | Eksik | Taban sürümden fark paketi ve geri dönüş sınanmadı. | [Luma](../../scripts/package-macos.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/how-to-create-a-patch-in-unreal-engine) |
| COOK07 | Derlemeyi komutla tekrarla ve hedeflere ayır | Var | J07 tek Git kaydından editörü ve beş oyunu oluşturuyor. J01’in Metal ve WebGPU hedef seçimi korunur. Sürüm, imza ve dosya özetleri doğrulanır. Aynı baytların tekrar üretilmesi ölçülmedi. | [Luma](../../scripts/preview/build.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-automation-tool-overview-for-unreal-engine) |
| COOK08 | İşleri bağımlılıklarına göre dağıtılmış derleme makinelerine gönder | Eksik | Yeniden başlatılabilir uzak iş grafiği yok. | [Luma](../../package.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/buildgraph-for-unreal-engine) |
| COOK09 | Hazırlanan paketi temiz cihazda yayın koşullarıyla doğrula | Belirsiz | Üç önizlemeyi ve 3.1 güncellemesini aynı M3 Pro’da ayrı dizinlere açtık. Temiz ikinci Mac, Developer ID, noter onayı ve dış dağıtım doğrulanmadı. | [Luma](../../output/preview-3/update/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/build-operations-cooking-packaging-deploying-and-running-projects-in-unreal-engine) |

### QA · Otomatik doğrulama ve hata raporu

Tekil testlerle paketlenmiş oyunun gerçekten başlamasını ayrı ölçelim. Eşleşen ekran görüntüsünde bile hareket ve ses için ek kayıt gerekir. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/automation-test-framework-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| QA01 | Oyun sözleşmesini görüntü açmadan sına | Var | TS paketleri ile tipli Rust komutlarının sonuçları başlangıçta ve 100 km’de karşılaştırılıyor. Geçersiz komutların durumu bozmaması da sınanıyor. | [Luma](../../src/game/tests.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/automation-test-framework-in-unreal-engine) |
| QA02 | Aynı girdiyi iki hedefte tekrar oynat | Var | Belirlenmiş hareket örnekleri iki hedefte karşılaştırıldı. | [Luma](../../output/input/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/automation-test-framework-in-unreal-engine) |
| QA03 | Ekran görüntüsü farkını toleransla denetle | Var | Sabit ve hareketli kareler için piksel farkları raporlanıyor. | [Luma](../../scripts/check-platform.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/screenshot-comparison-tool-in-unreal-engine) |
| QA04 | Paketlenmiş uygulamayı açıp otomatik sonuç al | Kısmi | J07 aynı arşivin Mac uygulamalarını, WebGPU girişlerini ve tanı sonuçlarını denetliyor. İkinci Mac kabulü ertelendi. | [Luma](../../scripts/preview/accept.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gauntlet-automation-framework-overview-in-unreal-engine) |
| QA05 | Birden fazla oyuncu ve sunucu sürecini tek testte çalıştır | Eksik | Çok süreçli oyun oturumu kurulmuyor. | [Luma](../../package.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/gauntlet-automation-framework-overview-in-unreal-engine) |
| QA06 | Çökme kaydını doğru sürüm ve simgelerle çöz | Eksik | Oyun sürümü, simge deposu ve çökme raporu iş akışı yok. | [Luma](../../scripts/package-macos.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/crash-reporting-in-unreal-engine) |
| QA07 | GPU kaybında son geçerli çizim adımını kurtar | Belirsiz | Canlı GPU profili kayıp cihazdan sonra okunabilirliği kanıtlamıyor. | [Luma](../../src/profile.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/dealing-with-a-gpu-crash-when-using-unreal-engine) |

### PORT · Mac, web ve diğer platformlar

Epic’in Mac özellik tablosu cihaz ve olgunluğa göre değişir. 5.9 web hedefi deneyseldir. Luma’nın her iddiasında cihaz, yol ve kalite ayarını belirtelim. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/macos-development-requirements-for-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| PORT01 | Apple Silicon üzerinde yerel uygulamayı Metal ile çalıştır | Var | M3 Pro’da Çam Geçidi, 1080p Quality. H12-B ile Metal 51,01 → 52,52 FPS. İki çift tur J05 öncesinde kaydedildi. | [Luma](../../output/reflection-contribution/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/macos-development-requirements-for-unreal-engine) |
| PORT02 | M1’de açılış ve tam kalite kare bütçesini doğrula | Belirsiz | D06 için gerçek M1 MacBook kaydı ertelendi. | [Luma](../../ROADMAP.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/macos-development-requirements-for-unreal-engine) |
| PORT03 | Tarayıcıda yerel olarak WebAssembly ve WebGPU ile çalıştır | Var | Chrome’da Çam Geçidi, 1080p Quality. H12-B deneyi 51,86 → 51,24 FPS verdi. WebGPU’da H11 korundu. Ölçüm J05 öncesine ait. | [Luma](../../output/reflection-contribution/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/packaging-your-project-for-webassembly) |
| PORT04 | Aynı içeriğin iki platformdaki görüntüsünü karşılaştır | Var | İki hedefteki altı sahne için örnekler ve sapmalar yayımlandı. | [Luma](../../output/capabilities/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/packaging-your-project-for-webassembly) |
| PORT05 | Desteklenmeyen GPU özelliğinde davranışı açıkça seç | Kısmi | Zaman sorgusu yoksa onsuz başlatılır. WebGPU API’si yoksa J07 beş oyun bağlantısını kapatıp nedenini açıklar. Ayrıntılı adaptör ve özellik tablosu eksik. | [Luma](../../output/preview-3/update/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/setting-up-device-profiles-in-unreal-engine) |
| PORT06 | Donanım sınıfına özgü kalite profili tanımla | Eksik | Projeye özgü genel profil ve geçiş doğrulaması yok. Quality korunmalı. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/scalability-reference-for-unreal-engine) |
| PORT07 | Mobilde maliyeti özellik bazında denetle | Eksik | Telefon donanımı için ayrı çizim ve dağıtım profili yok. | [Luma](../../src/lib.rs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/mobile-feature-levels-and-rendering-modes-in-unreal-engine) |
| PORT08 | Başlıkta iki gözlü etkileşimli oturum aç | Eksik | OpenXR oturumu ve takip girdisi yok. | [Luma](../../Cargo.toml) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/openxr-prerequisites-in-unreal-engine) |
| PORT09 | Uzak makinede çizip tarayıcıdan kontrol et | Eksik | Pixel Streaming benzeri video ve uzak girdi oturumu yok. | [Luma](../../web/app.js) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/overview-of-pixel-streaming-in-unreal-engine) |

### MCP · Ajanlar ve editör otomasyonu · Unreal MCP

Epic 5.9 deneysel MCP araçları sunuyor. Luma’da aynı kareyi salt okunur inceleme çalışıyor. Geri alınabilen değişiklik AI04 kararı gerektiriyor. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| MCP01 | Desteklenen oyun tarifini kodla üret ve doğrula | Kısmi | Üç ajan beşer örnekte beklenen paketi üretti. Serbest görev ve ilk görüntüye kadar süre açık. | [Luma](../../output/v2/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/run-external-ai-agents-in-the-unreal-assistant-panel-in-unreal-engine) |
| MCP02 | Editörde dış ajanla çalışma oturumu aç | Eksik | Panelde istemci veya konuşma oturumu yok. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/run-external-ai-agents-in-the-unreal-assistant-panel-in-unreal-engine) |
| MCP03 | Yerel MCP istemcisinden sunulan araçları keşfet | Var | Resmî stdio istemcisi dört salt okunur araç ve oturum kaynağı buldu. Eski initialize bağlantısı da sınandı. | [Luma](../../scripts/mcp/scope.test.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor) |
| MCP04 | Canlı sahnenin nesnelerini ajanla sorgula | Var | AI03 tek paylaşımda küpten küreye değişen seçimi, nesne kimliklerini, model girdilerini ve hataları okudu. Önceki kare ve oturum ayrıldı. | [Luma](../../output/mcp/README.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor) |
| MCP05 | Ajanla görüntü ve kare süresi iste | Var | İsteğe bağlı Metal görünümü ile aynı karenin CPU gönderim süresi ve gerçek güncelleme aralığı okundu. İki hedefin AI02 kayıtlarında son çizim ve istek ayrı ölçüldü. | [Luma](../../output/mcp/review.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor) |
| MCP06 | Oyun girdisini ajan aracından gönderip sonucu izle | Kısmi | Önceden belirlenmiş test tekrarları var. Etkileşimli ajan aracı eksik. | [Luma](../../scripts/replay-picking.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor) |
| MCP07 | Özel bir araç grubunu editöre kaydet | Eksik | Yerel araca tür, yetki ve sonuç tanımı verme yolu yok. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor) |
| MCP08 | Editörden bir varlık grubunu betikle değiştir | Eksik | Dışarıdan editör oturumuna bağlanan toplu düzenleme aracı yok. | [Luma](../../roadmap/UI.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/scripting-the-unreal-editor-using-python) |
| MCP09 | Bir düzenlemeyi işlem olarak uygula ve geri al | Eksik | AI04 için eski revizyonu reddetme ve kullanıcı düzenini koruma testleri de gerekli. | [Luma](../../roadmap/V2.md) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/scripting-the-unreal-editor-using-python) |

### LOC · Çeviri üretimi ve teslimi

Metnin oyunda dil değiştirmesi ile çeviri ekibinin yeni içeriği güvenle güncellemesi farklı sorunlar. [Epic ↗](https://dev.epicgames.com/documentation/unreal-engine/localization-tools-in-unreal-engine)

| Kod | İş | Luma | Sınır veya kabul deneyi | İncele |
|---|---|---|---|---|
| LOC01 | Projeden çevrilecek metinleri anahtarlarıyla topla | Eksik | Oyun metni ve kararlı anahtar tanımlama yolu yok. | [Luma](../../ts/engine.ts) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/localization-tools-in-unreal-engine) |
| LOC02 | Çevirileri dışa aktar ve geri al | Eksik | Dosya değişimini yöneten derleme adımı yok. | [Luma](../../package.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/localization-tools-in-unreal-engine) |
| LOC03 | Eksik çevirileri dil başına raporla | Eksik | Kaynak ve hedef kapsamını denetleyen komut yok. | [Luma](../../package.json) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/localization-tools-in-unreal-engine) |
| LOC04 | Dile özgü ses ve görselleri paketle | Eksik | Paketleyici kültüre göre varlık seçmiyor. | [Luma](../../scripts/package-macos.mjs) · [Epic](https://dev.epicgames.com/documentation/unreal-engine/localizing-content-in-unreal-engine) |
