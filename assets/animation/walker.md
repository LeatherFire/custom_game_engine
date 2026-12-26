# Geçit · U04

[Geçit](walker.glb) için kapüşonlu montu, vizörü, kayışları, matarayı, botları ve yürüyüşü [üreticide](../../scripts/walker.mjs) oluşturduk. Dış model, doku veya hareket kaydı kullanmadık. Üretim ve bağımsız okuma [depodaki](../../package.json) MIT lisanslı Three.js ile çalışır.

Orijin ayakların arasındaki zeminde. +Y yukarı, +Z ileri, X enine eksen. Ölçü birimi metre. Duruşta boy 1,778–1,782 m. Omuz, dirsek, diz ve bilek çevresindeki kumaş birden çok eklemi izler. Çantanın üst gövdeye göre hafif bir salınımı vardır.

Tek ağ ve 17 eklemli bir iskelet kullanılır. 12.847 köşe, 24.496 üçgen ve dört opak PBR malzemesi bulunur. Kumaş, deri ve kauçuk, metal aksam ve vizörün yüzey özellikleri ayrıdır. Renkler doğrusal `COLOR_0` içinde saklanır. 2.778 köşede iki eklemin ağırlığı etkindir.

## Hareket

| Klip | Süre | Kanal başına anahtar | Hareket |
|---|---:|---:|---|
| Idle | 4 sn | 81 | Nefes, omuz hareketi ve hafif bakış dönüşü |
| Walk | 1 sn | 101 | Her biri 0,80 m olan iki adım, yerinde |
| Wave | 1 sn | 61 | Yerinde sağ elle selam verme |

Üç klipte de başlangıç ve bitiş anahtarları aynıdır. Gerçek yatay mesafeyi 1,60 m’ye bölüp kesir kısmını alarak yürüyüş fazı elde edilir. Sabit hızda 1,60 m/sn bir çevrime karşılık gelir. Sol botun topuk teması faz 0’da, sağınki 0,5’te başlar. Her bot kendi çevriminin ilk %60’ında destek verir. Topuğun ardından taban oturur, burun itişi başlar ve bacak öne salınır. İki bağlantılı ters kinematik, kalça ve ayak bileği konumundan dizi çözer. Kolun salınımı karşı bacakla eşleşir.

[Zemine uyarlama](../../src/skin/footing.rs) bu iskelete özeldir. Kalça, diz ve bot için palet sırası sağda 5, 6, 7 ve solda 11, 12, 13’tür. Bağlama pozunda sağ X −0,093 m, sol X +0,093 m. Kalça, diz ve bilek Y değerleri sırasıyla 0,988 m, 0,544 m ve 0,098 m. Tabanın topuk ucu Z −0,088 m, burun Z +0,192 m. Bot eklemi zemin köküne bağlıdır. Geçiş sırasında burun etrafında dönerek tabanın zemine girmesini sınırlar. İskelet değiştiğinde bu değerleri ve Rust testlerini birlikte güncelle.

## Denetim

Depo kökünde `node scripts/walker.mjs` dosyayı yeniler. `node scripts/walker.mjs --check` aynı baytları ürettiğini doğrular ve GLB’yi GLTFLoader ile yeniden açar. Normalleri, ağırlıkları, başlangıç pozunu, klip sürelerini ve döngü uçlarını kontrol eder.

Düz zeminde 201 yürüyüş örneğinde, beklenen yatay hareket eklendiğinde destek noktasının ilk temasına göre en büyük yatay sapması 0,058 mm, en büyük zemin kesişimi 0,009 mm’nin altındaydı. İki yönde 20’şer başlangıç fazında, 0,25 saniyelik geçişleri 120 Hz ile örneklediğimizde en büyük kesişim 0,244 mm’nin altındaydı. Bunlar dışa aktarılan modelin ölçümleridir. Oyun içi hız değişimleri, dönüş, basamak ve eğimli zemin ayrıca sınanır.
