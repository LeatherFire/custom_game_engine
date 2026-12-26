# J06-A · Luma Editor proje merkezi

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · [Kullanım](../../GUIDE.tr.md#proje-merkezi) · [Tasarım ve sınırlar](../../roadmap/PROJECTS.md#j06--c-seçeneği-native-proje-yöneticisi) · [Deney kaydı](review.json)

`npm run editor` ile açılan pencere proje listesi boşken doğrudan şablonları ve hazır sahneleri gösterir. **Yeni proje** için ⌘N, mevcut oyun klasörünü seçmek için merkezde ⌘O, bir sahneden geri dönmek için ⌘⇧P kullan.

![Yeni kullanıcı için açılış, şablonlar ve hazır sahneler](welcome-2560.png)

| Yeni oyun | Hazır sahneler |
| --- | --- |
| ![Fener Rotası ve Rust](create-2560.png) | ![İngilizce sahneler](scenes-2560.png) |

## Paketlenmiş editör

`npm run editor:app` ile hazırlanan **Luma Editor.app** yerel imza denetimini geçti. LaunchServices ile ayrı bir örnek başlatıldı ve kapatıldı. Aşağıdaki görüntülerde aynı uygulama iki deneme projesinin bulunduğu listeyi okur. Yeni açılışta önce güven sorulur.

| Türkçe | English |
| --- | --- |
| ![Son projeler ve şablonlar](final-tr.png) | ![Recent projects and templates](final-en.png) |

[Önizleme 2 deneyi](../preview-2/README.md) editörü arşivden açtı. Türkçe ve İngilizce proje listelerine ek olarak paketteki `Engine` ile beş ayrı proje oluşturdu. Mevcut bir liste bulunursa paket o listeyi korur. Oyun eklemek için `Games` içindeki girişlerden birini **Proje aç** ile seçin.

## İki oyun, aynı araçlar

Kuzey Işığı TypeScript, Bakır Ada Rust ile hazırlandı. Her ikisinde **İlk Işık** şablonu kullanıldı. Deney, gerçek editör denetleyicisini ve [proje işlerini](../../src/editor/projects/tests.rs) çağırır. Ayrı egui testi şablona, sahneye, güven düğmesine ve son proje satırlarına gerçek işaretçi olayları verir. Sistem klasör seçicisi ve Finder’da elle kullanım bu testin dışında kalır.

1. Yeni proje oluştururken hedefi dolduran başka işlem denendi. Diğer dosya korundu. Ayrı bir oluşturma iptal edildi ve yarım proje kalmadı.
2. [Proje listesi deneyi](../../src/editor/projects/tests.rs) sabitlenmiş bir oyun taşındığında kimliği sınar. Sabitleme korunur. Konum değiştiğinde güven ve MetalFX seçimi sıfırlanır. Listeden çıkarma oyunun kendisini korur. Bilerek boş bırakılan liste ile ilk kurulum ayrı tutulur.
3. Oyun içindeki `luma.mjs` geçici olarak çalıştırılırsa hata verecek bir dosyayla değiştirildi. Merkez seçili motorun J01 araçlarını kullandı. İki Mac oturumu ve iki WebGPU sunucusu çalıştırılıp durduruldu. İkinci güvenilmeyen bir proje seçildiğinde ilk oyunun izni kullanılmadı.
4. **İkisi → Tanı al** dört rapor üretti. [TypeScript Metal](ai02-metal.png) ve [WebGPU](ai02-web.png) karelerinin özetleri, ilgili denemenin raporlarıyla eşleşti. [Rust sonucu](rust-check.png) iki hedefte de Cargo durumunu gösterir. Bozuk veya önceki denemeden kalan görüntü [önizleme denetiminde](../../src/editor/projects/preview.rs) reddedilir.
5. **Paketle** iki yerel imzalı Mac uygulaması ve iki bağımsız web dizini üretti. İmzalar denetlendi. Ardından asıl `luma.mjs` geri yüklendi ve aynı kaynaklar CLI ile paketlendi. Karşılaştırma, Mac imzası dahil her paketin dosya listesini ve dosya özetlerini kapsar. Oyun kaynağı, bildirim ve yerel çalıştırıcı korundu.
6. Chrome, üretilen WebGPU paketlerinde D tuşuna basınca küre yer değiştirdi. Mac oyuncularında [MetalFX](../metalfx/README.md) kapalı ve açık denendi. Her iki dilde de kapalıyken 24 gerçek kare sunuldu. Açıkken 24 gerçek kareye 21 ara kare katıldı. Oyunun güncelleme sayısı yine 24’tü. İki dilde de geliştirme komutuyla 24 gerçek ve 22 ara kare elde edildi. İlk iki gerçek görüntü ve hareket geçmişi sıfırlandığında gereken ek görüntüler doğrudan çizilir. Buradaki 45 veya 46 sunum isteğinin ekrana varışı sayılmadı. Metal zamanları H14’te ayrı ölçüldü.

![TypeScript oyununda aynı denemeye ait iki hedefin görüntüsü](ts-frames.png)

| Chrome WebGPU | Başlangıç | D tuşu |
| --- | --- | --- |
| TypeScript | ![Kuzey Işığı](ts-start.png) | ![Kuzey Işığı hareket](ts-move.png) |
| Rust | ![Bakır Ada](rust-start.png) | ![Bakır Ada hareket](rust-move.png) |

## Uyum ve kapsam

- CLI ve editör aynı `Game.json` şemasını kullanır. [Proje testleri](../../scripts/projects/hub.test.mjs) ortak ad ve kimlikle üretilen dosyaları, özel motor yolunu, yanlış sürümü, kaynak değişimini ve şablonların desteklediği dilleri sınar. Yerel tanı ve editör kaynakları oyuncuların dışında kalır.
- [Fener Rotası](../ui/README.md) da `npm run test:ui` ile yeniden denendi. Dört dağıtım, iki AI02 raporu ve 192 süre örneği doğrulandı. 20 görüntüde TypeScript ve Rust için menü, açık tema, kaydırma, ilerleme ve mola ekranlarını inceledik. Metal’de %150 ve %200 ölçekler, WebGPU’da dar görünüm çalıştı. Bu test MetalFX kapalıyken çalışır.
- Aynı Rust kurulumunda Cargo’nun açıkça bildirdiği varsayılan yollarla terminalin örtük yolları farklı derleyici seçenekleri üretiyordu. [Dağıtım araçları](../../scripts/projects/distribution.mjs) bu varsayılanları birleştirir. Farklı araç sürümleri veya makineler arasında birebir derleme garantisi yok.
- Bu sürüm bağımsız oyunun klasörünü yönetir. Kodunuzu `src/main.ts` veya `src/lib.rs` içinde açın. [Yerleştirme](../placement/README.md) ve [dönüşümler](../editing/README.md) hazır editör sahnelerinde saklanır. Genel bir bağımsız sahne yazma biçimi veya motor indirme servisi yok.
- [J01 komut satırı deneyi](../../scripts/projects/verify.mjs) de bu sürümle tekrarlandı. Sekiz görüntüde iki bağımsız oyunun başlangıç ve hareket karelerini, TypeScript oyununda eksik doku sorunu ile düzeltilmiş modeli Metal ve WebGPU’da inceledik. İki hedefte de `TS2322` hatasından sonra önceki kayıt korundu. Geçerli bir yenileme yeni değeri yazabildi. Rust’ın `E0308` hatası düzeltmeden sonra kalktı. İki imzalı oyuncu da 24 kareyi tamamladı.
- [J01’in ikinci Mac ve Finder doğrulaması](../projects/README.md#j07-ile-ikinci-cihaz-hazırlığı) kullanıcının isteğiyle ertelendi. Bu ölçümler aynı cihazda yapıldı.

## Tekrarlama

```sh
npm run build
npm run test:hub
node scripts/projects/verify-hub.mjs --check
```

İlk komut editörün örneklerini hazırlar. İkincisi Apple Silicon, Chrome, Playwright CLI, Node, npm, Rust ve wasm-bindgen ile yeni bir `.tools/j06/verify-*` dizininde çalışır. Son komut yalnız arşivlenmiş sonuçları kontrol eder. Gerçek oyunların klasör listesini, kişisel ayarları ve derleme dizinlerini Git’e ekleme.

Car Concept · Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH. Renk, UV, malzeme ve dokular Luma için uyarlandı. Logolar kaldırıldı. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [Otomobil](../../assets/car/LICENSE.md) · [Ortam ve diğer varlıklar](../../assets/LICENSE.md) · [Kıyı Nöbeti](../trail/README.md)
