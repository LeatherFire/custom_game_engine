# R11 · Lastik, jant ve rot

30 Aralık 2026 · [Araç ayarları, TypeScript ve Rust](../../../roadmap/VEHICLES.md#r11--lastik-jant-ve-rot) · [Sürüş ve çizim](../../../ARCHITECTURE.md#r11--teker-hasarı) · [Önceki gövde hasarı](../fracture/README.md)

**Regent LX** veya **Sürüş Pisti** projesinde `impact` belgesini açıp **Oynat** seçin. Yaklaşık 50 km/sa hızla bariyere girin. Tam gaz çarpışırsanız teker kopabilir. **Teker** satırındaki **!** hasarı, **×** kopmayı gösterir. Numara seçmek o tekerin basıncını, jant hasarını ve rot sapmasını gösterir. Kamera listesinden **Teker → Yandan** ile lastiğin yere basan bölümünü inceleyin. **Ortala** standart kamera açısına döner. **Aracı sıfırla** veya varsayılan **R** aracı onarır.

![Regent LX, editörde yan görünüm ve ön sol tekerin canlı değerleri](editor-regent.png)

[Editörde Vela GT](editor-coupe.png) · [Editörde Kora 4×4](editor-kora.png) · [Sıfırlanmış Regent LX](regent-wheel-reset.png)

## Darbe sonrası

Apple M3 Pro, Metal. Aynı sahnede tek ön darbe, motor çalışıyor, kaput ayrılmış, dört teker yerde. Yaklaşma sırasında gaz 13,9 m/s civarında bırakıldı. İlk darbeden 76 oyun güncellemesi sonra sol ve sağ ön tekerlerin değerleri aşağıda. Basınç kalan paydır. Jant sütunu hasar payıdır. Rotta sağa sapma pozitif. İki arka teker de üç araçta sağlam kaldı.

| Araç | Kalan basınç sol / sağ | Jant hasarı sol / sağ | Rot sol / sağ | Ön poyra yüksekliği, önce → sonra |
|---|---:|---:|---:|---:|
| [Regent LX](regent-alignment.png) | %0 / %0 | %58,9 / %53,4 | −3,95° / +3,63° | 371 → 295 / 295 mm |
| [Vela GT](coupe-alignment.png) | %0 / %0 | %54,2 / %55,9 | −3,68° / +3,78° | 384 → 305 / 305 mm |
| [Kora 4×4](kora-alignment.png) | %5,3 / %0 | %26,1 / %46,0 | −2,06° / +3,21° | 472 → 380 / 375 mm |

| Aynı darbeden sonra, ön sol | R10 · 63d896a | R11 |
|---|---|---|
| Regent LX | ![Önceki Regent](old-regent-wheel.png) | ![Regent, inmiş lastik](regent-wheel.png) |
| Vela GT | ![Önceki Vela](old-coupe-wheel.png) | ![Vela, eğilen jant](coupe-wheel.png) |
| Kora 4×4 | ![Önceki Kora](old-kora-wheel.png) | ![Kora, ezilen yanak](kora-wheel.png) |

Sağ teker karşılaştırmaları [Regent önce](old-regent-right.png) ve [sonra](regent-right.png), [Vela önce](old-coupe-right.png) ve [sonra](coupe-right.png), [Kora önce](old-kora-right.png) ve [sonra](kora-right.png). Regent’in sağında kopan kaput görüşün bir kısmını kapatıyor.

1280 × 720 yakın çekimlerde aynı kamera uzaklığı poyrayı takip ediyor. Duraklatılmış karede zamansal birikim için 16 çizim yapıldı. Yalnız bu inceleme görüntülerinde bariyer ve yol işaretlerinin çizimi gizlendi. Fizik yüzeyleri ve serbest parçalar korundu. Native editör kayıtları 2112 × 1528 boyutunda ve engel görünür. Kora’nın ilk süspansiyon açısı bariyerle örtüştü. Yandan görünüm üç araç için elle seçilebiliyor. Darbe kamera seçimini değiştirmiyor.

[Altı görüntü çiftinin ölçümü](pixels.json) 8 bit RGB kanallarını karşılaştırır. Sağlam çekimlerde kanal başına ortalama mutlak fark 0,001’in altında. Darbe sonrası farklar gövdenin alçalmasını, parçaları ve arka planı da içerir. Piksel sayısı hasar yüzdesini ölçmez. [Fizik ve oyun kayıtları](runs.json) basınç değişimini, ilk teması, duruşu ve onarımı ayrı verir.

## Sürüş etkisi

[Kontrollü deneyde](../../../src/physics/vehicle/tests/tyres.rs) sabit duran varsayılan aracın tek ön köşesine 0,52 şiddetinde yerel hasar uygulandı. İlk çarpışma itişi olmadan %80 gaz ve düz direksiyonla 360 fizik adımı, yani üç saniye sürüldü. Rot hatası sağda +5,278°, solda −5,278° oldu.

| Temas | Sol hasarda yana kayma | Sağ hasarda yana kayma | Sağlam hız → hasarlı hız |
|---|---:|---:|---:|
| Işın | −1,259 m | +1,259 m | 14,240 → 11,844 m/s |
| Küre | −1,221 m | +1,221 m | 14,218 → 11,860 m/s |

Onarımdan sonra sağa veya sola sapma 0,1 m altında, sağlam araçla hız farkı 0,1 m/s altında. Ayrı bir duvar deneyinde 100 km uzakta 30, 60 ve 120 Hz oyun güncellemeleri aynı ön tekerleri etkiledi. Havada temas kuvveti üretilmedi. Küçük yan darbeler aynı köşede birikebildi.

[Metal geometri deneyi](../../../src/renderer/fracture_test.rs) 400 mm yarıçaplı örnekte çeyrek tur arayla iki yönde 319,3 mm taban uzaklığı ölçtü. Yanak noktası 90 → 109,7 mm dışa açıldı. Jantta örneklenen nokta 255 → 214,4 mm içe girdi. Jant izi tekerle dönerken taban yere bakıyor.

Bu yaklaşık model şasi darbesini kullanır. Bağımsız lastik yan çarpıştırıcısı, çiviyle delinme, gerçek hava akışı veya metal gerilim hesabı yok. Tam basınç kaybı yaklaşık üçte bir saniyede gerçekleşir. Etkin yarıçap en çok %20,5 küçülür. Jant izi için her modelin kendi yarıçapı ve genişliği kullanılır. Özel jant çaplarında görünümü ayrıca inceleyin. Kopan teker önceki [R09 serbest parça](../dents/README.md) davranışına geçer.

## İkinci temas

Geliştirme sırasında WebGPU’da 14,30 m/s eşdeğerindeki ön darbe kaputu ayırdı. Ardından 4,43 m/s değerindeki hafif temas toplam hasarı %55,4’ten %60,1’e çıkardı ve sağ ön tekeri de kopardı. İlk darbenin birikmiş hasarı bu ikinci kopma için tek başına yetiyordu.

[İkinci temas testi](../../../src/physics/vehicle/tests/tyres.rs) aynı durumu sabit adımla tekrar ediyor. Artık tek başına kopma eşiğini geçemeyen darbe, bir tekeri ayırmak için o tekerin yerel hasar eşiğine ulaşmalı. İlk düzenlemede iki aksın ortasına gelen güçlü yan darbe de engellendi. [R08 yön testi](../../../src/physics/vehicle/tests.rs) bunu yakaladı. Yeterince güçlü tek darbe ile patlama eski kopma davranışını koruyor. Teker hasarı kapalıyken karoser hasarı ve motor arızası çalışmaya devam ediyor.

## WebGPU

Chrome’da paketlenen oyunlar 1152 × 720 boyutunda, normal sürüş girdileriyle çalıştı. Her denemede oyun motorundan okunan yük, tutuş, basınç, jant ve yön değerleri incelendi. Altı sürüşte de ön lastikler basınç kaybetti, arka lastikler sağlam kaldı ve araç onarılınca yeniden hızlandı. Web ve sabit adımlı Metal deneylerinde giriş zamanları değişebildiğinden sonuçlar bire bir aynı olmayabilir. Örneğin Kora’da baskın darbenin yatay merkezi Metal’de şasi merkezinden 111 mm sağda, TypeScript WebGPU’da merkeze 1 mm’den yakın. Sol önde Metal’de %5,3 basınç kaldı, web denemesinde iki ön teker de tamamen indi. Bu koşular platform farkını tek başına ölçemez.

| Oyun | Regent LX | Vela GT | Kora 4×4 |
|---|---|---|---|
| TypeScript | [Yan](ts-regent.png) · [Karşı yan](ts-regent-opposite.png) | [Yan](ts-coupe.png) | [Yan](ts-kora.png) |
| Rust | [Yan](rust-regent.png) · [Karşı yan](rust-regent-opposite.png) | [Yan](rust-coupe.png) | [Yan](rust-kora.png) |

Kopan kaput Rust’ta ilk açıdan, TypeScript’te karşı açıdan Regent’in ön tekerini örttü. İkinci açı için kamera aynı aracın çevresinde döndürüldü. Parçayı silmeden iki açı da saklandı.

## Kare süresi

M3 Pro, Metal, 1920 × 1080, Regent LX. R10 ve R11 altı kez eşleştirildi. Her çiftte ilk çalışan sürüm değişti. Aynı oyun, girdiler, kalite ve kamera kullanıldı. Her sürüşte darbe öncesi 48–111 ve ilk darbeden sonraki 1–64 güncellemeleri sekizer karelik gruplar halinde ölçüldü. Oyun adımı 1/30 saniye, fizik adımı 1/120 saniye. Her grubun başında ve sonunda Metal kuyruğu beklendi. Oyun, fizik, çizim ve çevrimdışı ses işleme ölçüme dahil. Editör paneli, görüntü okuma, dosyaya yazma ve ekran sunumu hariç.

| Eş | Sürüş önce | Sürüş R11 | Darbe sonrası önce | Darbe sonrası R11 |
|---|---:|---:|---:|---:|
| 1 | 22,42 | 22,13 | 26,18 | 21,86 |
| 2 | 18,04 | 18,08 | 23,49 | 19,72 |
| 3 | 19,37 | 44,71 | 19,25 | 26,35 |
| 4 | 20,15 | 22,80 | 21,66 | 22,40 |
| 5 | 17,63 | 16,96 | 21,49 | 21,04 |
| 6 | 18,78 | 21,46 | 19,69 | 19,47 |
| Ortalama | 19,40 | 24,36 | 21,96 | 21,81 |
| Ortanca grup | 18,69 | 19,44 | 21,02 | 20,62 |
| En yavaş grup | 29,55 | 104,00 | 36,36 | 56,10 |

Süreler milisaniye/kare. Her sütun 48 grup, toplam 384 kare. Darbe öncesi kamera ve hareket aynı. Darbe 336. güncellemede gerçekleşti. Sonrasında araç alçaldığı için takip kamerasının göz ve hedef farkları en çok 42,7 mm, görüş açısı farkı 0,0036° oldu. [Süreler ve konumlar](times.json) ile [araç kayıtları](runs.json) aynı sürümlere ait. Ön denemede iki ikili aynı sağlam sürüş izini üretti. Bu denemeyi dışarıda bıraktık. Denetim artık hem darbe kaydını hem de her iki sürümün son şasi yüksekliğini ayrı yakın çekimle eşleştiriyor.

**Darbe sonrası ortanca grup 21,02 → 20,62 ms, öncesi 18,69 → 19,44 ms.** Üçüncü çiftte R11’in darbe öncesi bir grubunda 104 ms/kare görüldü. Bu sıçrama ortalamayı da etkiliyor. Bütün gruplar tabloda tutuldu. Tekil karelerin süresi veya gecikmenin nedeni bu ölçümden ayrıştırılamaz. Mac şebekeye bağlıydı, pil %80 ve şarj olmuyordu. Adaptör gücü, arka plan yükü ve termal sınırlar ölçülmedi. Bu tur canlı FPS, M1 veya UE5 karşılaştırması sağlamaz. [H16](../../../roadmap/VEHICLES.md#h16--uzun-sürüşlerde-kesintisiz-sunum) sunum aralıklarını ayrı ölçmek için açık.

## Tekrarlama

1. `cargo test --locked --release --lib tyres -- --nocapture --test-threads=1` ve `cargo test --locked --release --lib fracture_gpu -- --ignored --nocapture --test-threads=1` çalıştırın. [Vites koruması](../../../src/physics/vehicle/driveline.rs) dahil tam denetim için `cargo test --locked --release --lib -- --test-threads=1` kullanın.
2. Ayrı proje dizinleri ve ağır darbe kontrolü için `npm run test:impact -- DENEY` kullanın. Bu kayıtta var olan yalıtılmış Regent ve pist test projelerini kullandık. Dört projede de `node luma.mjs package --platform web` ile güncel oyuncuyu hazırladık. Eski paketleri karıştırmayın.
3. İki TS projesi için ayrı ayrı `LUMA_VEHICLE_TEST_PROJECT=PROJE LUMA_VEHICLE_CAPTURE=DENEY/editor cargo test --locked --release --features editor,diagnostics,audio-check --bin luma-engine impact_preview_with_metal -- --ignored --nocapture --test-threads=1` çalıştırın. Dizinler mutlak olmalı. Komut hem ağır hem orta darbeyi sınar. Panelin dar görünümü için aynı özelliklerle `--bin luma-engine live_wheel_picker -- --test-threads=1` filtresini kullanın.
4. Dört web paketinde `node scripts/vehicles/impact-web.mjs PROJE DENEY/ts-web-regent --wheel` çalıştırın. Dizin adında dil için `ts` veya `rust`, proje için `regent` veya `circuit` yazın. Ağır darbe kayıtlarından ayrı bir DENEY dizini seçin.
5. R10 için 63d896a kaydının ayrı kopyasına yalnız [ölçüm programının](../../../examples/impact_check.rs) bu sürümünü alın. İki kaynakta da `cargo build --release --locked --features editor,diagnostics,audio-check --example impact_check` çalıştırın. İkilileri ayrı saklayın. Proje kökünde eski ve yeni ikiliyi `impact_check DENEY/old-regent regent --wheel` ve `impact_check DENEY/new-regent regent --wheel` olarak çağırın. Pist için `regent` yerine `coupe` ve `kora` kullanın.
6. Regent projesinde her çift için `impact_check DENEY/before1 regent --wheel-bench` ve `impact_check DENEY/after1 regent --wheel-bench` çalıştırın. 1’den 6’ya kadar sırayı çift sayılarda değiştirin. Tek çifti incelemek için `node scripts/vehicles/dent-times.mjs --wheel DENEY/before1 DENEY/after1` kullanın.
7. `node scripts/vehicles/wheel-record.mjs DENEY YENI_DIZIN` ile yayımlanacak veriyi ayırın. Görselleri inceleyip bu klasöre aldıktan sonra `node scripts/vehicles/wheel-report.mjs --reviewed --pixels DENEY` ile karşılaştırın. Depodaki görüntüleri ve özetleri değişiklik yapmadan denetlemek için `node scripts/vehicles/wheel-report.mjs` yeterlidir.

Buradaki Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma logoları kaldırdı, boyayı, malzemeleri ve çamurlukları değiştirdi, hareketli yürüyen aksamı, lambaları ve aerodinamik parçaları ekledi. [Değişiklikler ve atıf](../../../assets/vehicles/LICENSE.md). Vela ve Kora için R08’de ayrılan yüzeyler bu çekimlerde aynı modelleri kullanır. Ham çalışma dosyaları ve kullanıcı referansları dağıtıma dahil değildir.
