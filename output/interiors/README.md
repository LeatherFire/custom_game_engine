# I01 · Bahçe Salonu ve Plak Odası

27 Aralık 2026 · M3 Pro · macOS 26.6 · Chrome 159 WebGPU · 1920×1080

[Karar ve kapsam](../../roadmap/INTERIORS.md) · [Odaların TS kaynağı](../../game/interiors.ts) · [Model üretimi](../../scripts/interiors/models.mjs) · [Ölçüm](results.json) · [Envanter](inventory.json) · [Bağımsız proje](project/test.json)

| Gün ışığı | Sıcak yerel ışık |
|---|---|
| [![Bahçe Salonu](../../docs/images/loft.jpg)](metal-loft.png) | [![Plak Odası](../../docs/images/listening.jpg)](metal-listening.png) |
| [Sehpa ve koltuk, Metal](metal-loft-detail.png) · [WebGPU](web-loft-detail.png) | [Pikap ve alıcı, Metal](metal-listening-detail.png) · [WebGPU](web-listening-detail.png) |
| [Geniş açı, WebGPU](web-loft.png) | [Geniş açı, WebGPU](web-listening.png) |

## Ne ölçüldü?

Bu kayıt L08 ışıklarıyla, L09 eklenmeden önce alındı. Güneşin kademeli gölgeleri ve mevcut DDGI, SSGI, yansımalar, sis, TAA ile malzeme yolu kullanıldı. Sahneye özel çizim kuralı yok. Her odada ilk anda verilen komutlar kamera çıkarıldığında birebir aynı. Güneşli salonda 40 nesne ve 16 farklı model var. 19’u pencereden görünen çamlar. İkinci odada güneş şiddeti sıfır, 24 nesne, beş nokta ve on iki spot var. Pikap ses çalmıyor.

| Görünüm | Metal ortanca / p95 ms | WebGPU ortanca / p95 ms | RGB MAE, 0–255 |
|---|---:|---:|---:|
| Salon | 17,42 / 35,10 | 24,55 / 58,50 | 0,0337 |
| Sehpa | 15,02 / 42,32 | 12,70 / 18,10 | 0,0300 |
| Plak Odası | 18,56 / 51,21 | 14,90 / 35,60 | 0,0595 |
| Pikap | 12,73 / 37,23 | 21,25 / 49,80 | 0,0653 |

İlk karşılaştırma 32. karede. Sonraki 120 karede işlem başlangıcından kuyruk tamamlanana kadar geçen duvar süresi [Metal](metal.tsv) ve [WebGPU](web.tsv) için ayrı kaydedildi. Mac ekran dışı bir hedefe çizer. Chrome tarayıcının kare çağrısı içinden zamanlar. Kuyruğun tamamlandığını bildirme, CPU ve komut gönderimi dahildir. Ekrana sunum aralığı, yalnız GPU süresi veya sürekli FPS ölçülmedi. Ekran kopyası, editör, profil paneli ve tarayıcı kare beklemesi ölçüm dışındadır. Aynı makinede Blender çalışıyordu. Güç kaynağı ve rakip yük tüm turda sabitlenmedi. Aralarındaki fark bir hız sıralaması kurmaya elverişli değil.

Kare başına sabit 1/60 saniye simülasyon zamanı. Sonraki adımda 17 yerel ışık komutla kaldırıldı, 32 kare daha ilerletildi. Geniş açıda ortalama RGB kanal değeri Metal’de 49,34’ten 4,09’a, WebGPU’da 49,34’ten 4,09’a indi. [Metal](metal-listening-off.png) ve [WebGPU](web-listening-off.png) görüntülerinde şeritler, aplikler ve alıcının aydınlık yüzeyleri hâlâ seçiliyor. [Pikapta](metal-listening-detail-off.png) ve [tarayıcıdaki aynı açıda](web-listening-detail-off.png) alıcının göstergeleri görünür. Pozlama uyarlaması nedeniyle bu fark fotometrik bir ölçüm sayılmaz.

Kareler incelendi. Salonda dokuma, battaniye kıvrımı, seramik ve gölgeler okunuyor. Plak Odası’nda ahşap, kumaş, plak olukları ve pirinç ayrılıyor. Kitap, pikap ve koltuk zemine beklendiği gibi yerel gölge düşürmüyor. [L09](../../roadmap/INTERIORS.md#l09--yerel-ışık-gölgeleri) için karşılaştırma noktası bu. Hareketli ışık, ışık sızıntısı, hava koşulları ve başka bir cihaz bu sabit kamera testinden çıkarılamaz.

## Yeniden kullanılabilir içerik

- 29 GLB ve 11 malzeme takımı için 33 paylaşılan PNG üretildi. [Khronos doğrulayıcısı](https://github.com/KhronosGroup/glTF-Validator) 2.0.0-dev.3.10 ve Luma Q03 bu 29 modelde hata ya da uyarı bulmadı. 195 bilgi notu dış URI ve ikinin kuvveti olmayan resim boyutlarını bildiriyor. Normal haritalı her parça için teğetler de dışarı verildi.
- Sehpa, kilim ve rafların üstüne gelen nesnelerde 32 yükseklik farkı 0,01 mm altında kaldı. Dikey model sınırları ve raf düzeylerini karşılaştıran bir denetimdir. Her temas noktasının yüzeye çarptığını ya da arka plandaki tüm bitkilerin oturduğunu kanıtlamaz.
- [Editörde Türkçe salon](loft-tr.png) ve [İngilizce salon](loft-en.png), [Türkçe Plak Odası](listening-tr.png) ve [İngilizce Plak Odası](listening-en.png). İki sahnede de seçili koltuğun kaynağı ⌘B ile bulundu. Bir zeytin ağacı ve bir hoparlör 23,7 cm taşındı. Aynı dosyanın diğer örneği korunup hareket geri alındı. Görüntüdeki anlık FPS karşılaştırma verisi değildir.
- İlk denemede 27 parça ve 11 mevcut modelin küçük resimleri otomatik kadrajla Metal’de çizildi. [Editör güncellemesi](../studio/outliner/README.md) iki boş oda için içeriden görünüm ekleyerek [40 önizlemeye](../../src/editor/previews/models.jpg) ulaştı. Boyut ve üçgen sayısı örnek dosyadan gelir. Kaynak içeriği geliştirme denetiminde özetlerle doğrulanır. Oturumda kart seçimi yol ve dosya boyutuna bakar. Aynı boyda değiştirilmiş bir örneğin kartını yeniden üretmek gerekir.
- [Özgün modeller, yüzeyler ve baskılar](../../assets/interiors/LICENSE.md) · [Poly Haven çam dokuları, CC0](../../assets/nature/LICENSE.md) · [Kartta uyarlanmış Car Concept](../../assets/car/LICENSE.md), Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Tekrarlama

```sh
npm run test:interiors
npm run test:room
node scripts/interiors/report.mjs --check --pixels
node scripts/atelier.mjs --check
node scripts/editor-cards.mjs --check
```

Node 25, macOS, Rust, wasm-bindgen, Chrome WebGPU, Playwright CLI ve FFmpeg kullanıldı. Komutlar yeni çıktıları `output/playwright/i01-*/` altında tutar. Var olan sonuçların SHA-256 kayıtları `npm run check` içinde denetlenir. Piksel hesaplarını yeniden yapmak için `--pixels` kullan. Cam atölyesinin ortak üretim kodu ayrıldıktan sonra 22.831.304 baytı aynı kaldı.

### İki Oda · Dağıtım deneyi

`npm run room:demo -- "../İki Oda"` iki mekânı tek bağımsız TypeScript projesinde açar. Oyun 28 özgün model ve dışarıdaki çamı kullanır. Bağımsız plak dizisi editör paletinde ek bir parçadır. J01, 33 PNG dâhil 68 kaynak ve bildirim dosyasını iki pakette de doğruladı. Yerel imzalı Mac uygulaması 24 gerçek kare çizdi. Bu denemede ara kare kapalıydı.

- [AI02 Metal](project/metal.png) ve [AI02 web](project/web.png) üzerinde aynı 32. kareye ait 40 nesne ve 16 model kaydı, dört düğmenin sınırları ve bir `WIND_NAME_DEPENDENT` uyarısı MCP üzerinden okundu. Uyarı pencerenin dışındaki çamın adındandır.
- Paketli web oyununda bir Playwright testi bu düğme konumlarını kullanarak [gündüz](project/first.png), [akşam](project/evening.png), [yakın](project/detail.png), [lambalar kapalı](project/dark.png), [arayüz kapalı](project/clean.png) ve [tıklamayla geri](project/restored.png) durumlarını denedi. [Salona dönüş](project/return.png), [ilk bakış](project/wide.png) ve [az güneş](project/dim.png) de sınandı. Tıklamayı tarayıcı deneyi yaptı. MCP’nin yazma veya oyun başlatma yetkisi yok.
- İlk canlı turda dönüşten 32 kare sonra sağdaki ölçüm alanında ortalama RGB 89,93 iken ilk açılışta 108,70 idi. Canlı pozlama saniyeye göre ilerliyor. Deneyde en az 3,2 saniye ve 32 kare geçtikten sonra fark 103,98 ile 103,10’a indi. Sıfır güneş dolgu ışığını da söndürdüğü için oyuncu düğmesi güneşi %17’ye kısıyor. Lamba deneyi tüm doğrudan yerel ışıkların tamamen kapanmasını hâlâ sınar.
- İki hedefteki tanı kareleri ve uygulama açılışı doğrulandı. Düğme turu yalnız paketlenmiş Chrome oyununda yürütüldü. [Makine çıktısı](project/test.json) ölçüm alanları, kaynak özeti ve kontrolleri içerir.
