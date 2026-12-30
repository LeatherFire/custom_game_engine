# R09 · Kaporta, kopan parçalar ve temas

Regent LX veya Sürüş Pisti açıkken **⌘O → impact → Enter → Oynat**. Yaklaşık 50 km/sa ile bariyere çarptığında motor çalışırken hasarı görebilirsin. Ortadaki turuncu şeritte tam gazla ilerlersen ağır hasarı da deneyebilirsin. **Sıfırla** gövdeyi onarır ve serbest parçaları temizler.

![Regent LX kaputu ayrılırken ön kenardaki ezik ve boya aşınması](regent-panel.png)

[Regent LX · orta hızda kaputun ayrılması](regent-partial.mp4) · [Ağır çarpışma ve sıfırlama](regent.mp4) · [Önceki hasar deneyi](../README.md) · [Kendi aracını ayarlama](../../../roadmap/VEHICLES.md#r09--ezikler-ve-enkaz-teması)

## Aynı engele orta hızla çarpışma

| Regent LX | Önce · cdb86af | R09 |
|---|---|---|
| Ayrılan kaput | [Düz panel](original-panel.png) | [Bükülmüş kenar ve çizikler](regent-panel.png) |
| Gövde | [Sağlam tampon](original-front.png) | [İçe çöken ızgara, tampon ve plaka](regent-front.png) |

[Metal çekimleri](../../../examples/impact_check.rs) gerçek oyundaki darbeden sonra durdurulan anları gösterir. Kaput kamerası kopan parçayı izlediği için iki sürümün bakış yönü farklıdır. Önden incelemede yalnız görüntüyü örten engel ve işaretleri gizledik. Engel fizikte ve videoda duruyor. Her yakın planda 16 örnek biriktirdik. Araçlar ve ortak model dosyaları değişmedi.

| Araç | Ayrılan kaput | Gövde | Orta darbe | Ağır darbe | WebGPU ağır darbe |
|---|---|---|---:|---:|---|
| Regent LX | [17. kare](regent-panel.png) | [Ön](regent-front.png) | %55,6 | 26,052 m/sn | [TS](ts-regent.png) · [Rust](rust-regent.png) |
| Vela GT | [10. kare](coupe-panel.png) | [Ön](coupe-front.png) | %55,7 | 36,583 m/sn | [TS](ts-coupe.png) · [Rust](rust-coupe.png) |
| Kora 4×4 | [17. kare](kora-panel.png) | [Ön](kora-front.png) | %48,3 | 29,025 m/sn | [TS](ts-kora.png) · [Rust](rust-kora.png) |

Yüzde, aracın biriken hasarıdır. Ağır darbe sütununda fizik adımındaki normal itkinin kütleye oranı bulunur. Orta darbede tek parça koptu ve motor çalıştı. Ağır darbede dört parça koptu ve motor durdu. [Kayıtlar](runs.json) ayrıca editörde Oynat, WebGPU’da iki dilde paket, duman ve yeniden sürüşü kapsar. Metal yakın planları 1280 × 720, WebGPU görüntüleri 1152 × 720. Orta darbe filmi 447 kare, ağır darbe filmi 386 kare. İkisi de 1280 × 720. Çevrimdışı 30 kare/sn çekim canlı hız ölçümü değildir.

## Parçalar nasıl davranıyor?

- Darbe şasi ve yakındaki panellerde iki bölgeye kadar iz bırakır. Kopan panel ayrıca en ince ekseni boyunca bükülür. Kaput, kapı ve tekerleğin izi parçanın hareketini izler. Hasarı açan özel araçlar aynı yolu kullanır. [Görsel işlem](../../../src/shaders/dents.wgsl) için ayrı bir hasarlı model gerekmez.
- [Temas deneylerinde](../../../src/physics/vehicle/tests/debris.rs) kaput kendi aracına ve başka bir araca çarptı. Serbest parçalar birbirine itki verdi. 120 m/sn hızla fırlatılan 10 cm kalınlığındaki panel 4 cm kalınlığındaki engeli geçmedi. Süspansiyon düz paneli yol saymadı. Takılı tekerlek, şasinin altındaki uyuyan paneli itti.
- İlk denemede Vela’nın kaput ve tamponunu birlikte saran kutu şasinin altına sıkıştı. Orta darbede şasi 445 mm yükseldi. Derin ve yatay kapağın çıkışını yukarı yönelttik. Yalnızca sahibiyle ilk örtüşmesi bitene kadar, en çok 40 fizik adımı boyunca bu çiftin temasını erteliyoruz. Son denemede Vela’nın darbe öncesine göre en büyük yükselişi orta darbede 1,1 mm, ağır darbede 0 mm oldu. Ölçüm her iki deneyde de darbeden bir kare önce başlar ve sıfırlamadan hemen önce biter.
- Araç başına en fazla altı parça için yuvarlatılmış kutu veya silindir kullanılır. Görsel bükülme temas şeklini değiştirmez. Küçük çıkıntılarda kısa örtüşme görülebilir. Regent’in kaputu ayrılırken aynaya değdiği açıda bunu gözledik. Alçak parça itişi hareketli teker başına bir isabetle sınırlıdır. Hasar araçla birlikte sıfırlanır.

## Metal kare süreleri

30 Aralık 2026, Apple M3 Pro, 1920 × 1080. Regent LX aynı başlangıçtan aynı girdiyle 275. karede çarpıyor. [Kayıttaki](times.json) her koşuda çarpışma öncesi 48–111. karelerle darbe sonrası ilk 64 kareyi sekizerli gruplar halinde ölçtük. Her grubun başında ve sonunda Metal kuyruğunun bitmesini bekledik. Süreler kare başına milisaniye. Oyun, fizik, ses karışımı ve çizim dahil. Editör, sunum bekleme, görüntü okuma ve film kodlama hariç. İki sürümde aynı çözünürlük ve varsayılan takip kamerası kullanıldı. Sırayı her çiftte ters çevirdik. Adaptör bağlıydı. Diğer uygulamaların yükünü sabitlemedik.

| Eş | Sürüş önce | Sürüş R09 | Enkaz önce | Enkaz R09 |
|---|---:|---:|---:|---:|
| 1 | 14,22 | 13,20 | 15,47 | 17,07 |
| 2 | 13,53 | 60,05 | 14,93 | 14,52 |
| 3 | 13,64 | 29,43 | 15,13 | 14,74 |
| 4 | 12,84 | 14,30 | 21,95 | 13,83 |
| 5 | 18,06 | 14,23 | 13,98 | 16,86 |
| 6 | 12,61 | 13,01 | 13,61 | 13,66 |
| Ortalama | 14,15 | 24,04 | 15,84 | 15,11 |
| Ortanca grup | 13,31 | 13,96 | 14,42 | 14,30 |
| En yavaş grup | 48,20 | 69,98 | 50,92 | 25,46 |

Her sütun 48 adet sekiz karelik grubu içerir. Ortalama tüm örnekleri içerir. Her grubun sonundaki göz, hedef ve görüş açısı iki sürümde aynı çıktı. Hasardan sonra ortanca grup 14,42 ms’den 14,30 ms’ye geldi. Sürüş sırasında iki R09 koşusunda uzun beklemeler vardı. Önceki sürümde de sıçramalar görüldü. İlk prototipteki tekil 51,29 ms sürüş sonucu ayrı bir denemeye aittir. Bu verilerden hızlanma, takılmaların nedeni veya canlı FPS sonucu çıkarmıyoruz. M1 ve UE5 karşılaştırması yapılmadı.

## Tekrarlama

1. `cargo test --locked --release --lib -- --test-threads=1` ve `npm run test:impact -- YENI_DIZIN` ile başla. Deney yeni proje kopyaları oluşturur.
2. Dizinin `regent-ts` klasöründe araç kimliği `regent`, `circuit-ts` klasöründe `coupe` ve `kora` için derlenen `target/release/examples/impact_check` ikilisini `CIKTI_DIZINI ARAC --detail` ile çalıştır. Çıktıları deney dizininin altında `detail-regent`, `detail-coupe` ve `detail-kora` olarak adlandır. Regent için ayrıca `CIKTI_DIZINI regent --partial-movie` ile yeni bir klasörde çekim yap. Bu klasörün `impact.mp4` dosyasını `partial-regent` altına kopyala. Sürüş ve hasar kaydı yakın planla eşleşmeli. Tüm yolları mutlak ver.
3. Karşılaştırma için cdb86af kaynaklarının ayrı kopyasında yalnız [aynı çekim koşucusunu](../../../examples/impact_check.rs) kullan. Her iki kopyada `cargo build --release --locked --features editor,diagnostics,audio-check --example impact_check` çalıştır. Regent’in eski yakın planını `original` altına kaydet. İki ikiliyi aynı Regent projesinde `regent --bench` ile sırayla çalıştır. Çıktılar `before1` ve `after1` ile başlar, altıncı çiftle biter. Çiftleri `node scripts/vehicles/dent-times.mjs ESKI YENI` ile denetle.
4. `node scripts/vehicles/dent-record.mjs DENEY YENI_KAYIT` yalnız seçilen kanıtları alır. Özgün R08 dizinini koru. Yeni kayıtları ve filmi incele. Onaylanan dosyalar bu dizine alındığında `node scripts/vehicles/dent-report.mjs --reviewed` ile özetleri güncelle. Kayıtlı kanıt için `node scripts/vehicles/dent-report.mjs` yeterlidir. `--video` ekleyerek ffmpeg ve ffprobe ile ses ve kareleri denetle.

Buradaki Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma logoları kaldırdı, boyayı, malzemeleri ve çamurlukları değiştirdi, hareketli yürüyen aksamı, lambaları ve aerodinamik parçaları ekledi. [Değişiklikler ve atıf](../../../assets/vehicles/LICENSE.md). Vela ve Kora için R08’de ayrılan yüzeyler bu çekimlerde aynı modelleri kullanır. Ham çalışma dosyaları ve kullanıcı referansları dağıtıma dahil değildir.
