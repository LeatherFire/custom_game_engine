# İç mekânlar ve yerel gölgeler

## I01 · İki farklı aydınlatma koşulu

Kullanıcı B’yi seçti. Gün ışığı alan bir yaşam alanını ve bağımsız armatürlerin aydınlattığı ikinci bir odayı kur. Her odaya iki kamerayla bak. Aynı nesnelerin farklı konumları, gün ışığında ve lamba ışığında aynı malzemeler çalışmalı. Kaynaklar ve üretim kodu depoda kalmalı. Yerleşimi, ışığı ve malzemeyi incelemek için motorun normal yollarını kullan. Model yerleştirme ve tek adımda geri alma editörde de çalışmalı.

## İki Oda · Bağımsız proje

[Proje merkezinde](PROJECTS.md#j06--c-seçeneği-native-proje-yöneticisi) veya `npm run room:demo -- "../İki Oda" --lang rust` ile oluştur. TypeScript için `--lang ts` kullan. [Şablon](../scripts/interiors/create.mjs) iki odanın 64 model yerleşimini, dört kamerasını ve 18 ışığını projeye taşır. Her iki oyunda da yönü değişen güneş, lamba gücü ve gölge ayrı denenebilir. Bir sonraki oda yüklenirken önceki odanın modelleri ve ışıkları kaldırılır. Hazır sahne düzenlemeleri bu oyuna yazılmaz.

`npm run test:room -- --both` ile [deneyi](../scripts/interiors/verify.mjs) tekrarla. TypeScript için MCP’den okunan iki tanı karesini, Rust için Cargo derlemesini ve her iki dilde üretilen gerçek Mac ve WebGPU oyuncularını ayrı denetle. [İki dilde Metal karşılaştırması](../output/preview-3/rooms/README.md) için aynı oyuna on iki adımda aynı girişleri ver. Işıkların silindiğini ve gölge atlasında doğru yüzlerin tutulduğunu iki dilde karşılaştır.

## L09 · Yerel ışık gölgeleri

İlk Plak Odası denemesinde ışıklar mobilyaları aydınlattı. L08’de lambayla yüzey arasına giren nesne ışığı kesmiyordu. Bu nedenle kullanıcı L09 için **B** ve oyun API’si için **P1** seçti.

| Seçenek | Sonuç |
| --- | --- |
| A | Yalnız spot ışıkları. Bir spot için tek görünüm yeterli. Masa lambası gibi her yöne ışık veren kaynakların gölgeleri eksik kalır. |
| B · onaylandı | Spot ve nokta ışıkları için Metal ve WebGPU’da ortak gölge atlası. Değişmeyen yüzler tekrar kullanılır. Güneşin kademeli haritaları ayrı kalır. |
| C | Bu adımı ertele. I01 görüntülerini ve ölçümlerini mevcut ışık sistemiyle sakla. |

P1 ile `scene.pointLight` ve `scene.spotLight` için isteğe bağlı `shadow: true` kullanılır. Rust ve native editörde aynı tercih bulunur. Eski oyunlar ve kayıtlar gölgeyi kendiliğinden açmaz. P2 yalnız editörde bir deney olarak değerlendirildi. GI yöntemi korunur.

[I01 arşivinde](../output/interiors/README.md) 17 lamba var. L09’da Plak Odası’nın ayaklı lambasının yandan yayılan ve aşağı düşen ışığı iki kaynakla temsil edildi. Tavan ışıklarının çıkışı metal gövdenin dışına alındı. Yeni 18 kaynağın ikisi nokta, dördü spot olmak üzere altısı gölge üretiyor. İki kaydı karşılaştırırken parlaklık farkını yalnız gölgeye bağlama. [L09 deneyi](../output/local-shadows/README.md) aynı 18 kaynakta yalnız gölge seçimini değiştirdi.

[Uygulama](../src/renderer/local_shadow.rs) 16 yüz saklar. Yeni bir gölge sistemi eklemek yerine güneşin opak, maske, bitki ve animasyon yollarını, derinlik doku dizisini ve karşılaştırma örnekleyicisini paylaştık. Nokta ışığında eksik bir yüz görüntüde ani kopma yaratır. Altı yüz sığmıyorsa ışığın tamamı gölgesiz kalır ve AI02 gerekçesini bildirir. Daha sonra gelen spotlar boşluğu kullanabilir. Aydınlatma için 64 kaynak sınırı ayrı kalır. Kameraya göre en yakın küme değişmedikçe ışık kimliği tahsisi kararlı tutar.

Bu seçim dar bir ışık konisinde iyi ayrıntı verir. Çok geniş konilerde aynı 512 × 512 alan daha geniş bir yüzeyi temsil eder. Yerel filtre engel uzaklığına göre büyümez. Hareketli çok sayıda lamba, geçirgen gölge ve daha büyük odalarda bellek ile çözünürlük tercihi için ayrı kanıt gerekir. Sanal sayfalama veya yeni bir GI yöntemi onaylanmadı.
