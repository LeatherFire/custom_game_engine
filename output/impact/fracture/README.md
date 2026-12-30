# R10 · Cam, far ve tampon hasarı

30 Aralık 2026 · [Model hazırlama](../../../roadmap/VEHICLES.md#r10--kırılan-camlar-hasarlı-farlar-ve-gevşeyen-tamponlar) · [Teknik notlar](../../../ARCHITECTURE.md#r10--cam-far-ve-tampon) · [R09 ezik ve enkaz teması](../dents/README.md) · [Regent LX çarpışma videosu](regent.mp4)

Regent LX veya Sürüş Pisti projesinde **⌘O → impact → Enter → Oynat** yolunu izleyin. Ortadaki çizgili bariyere yaklaşık 50 km/sa hızla çarpın. Fareyle öne dönün. Regent’te **C** ile sürücü koltuğuna kadar kameraları değiştirin. **R** aracı onarır ve enkazı kaldırır. Bu tuşlar örneklerin başlangıç ayarlarıdır.

## Aynı çarpışma, iki sürüm

Apple M3 Pro, Metal, 1280 × 720. Solda c83d96f, sağda R10. Her ikisinde de kaput kopmuş ve motor çalışıyor.

| R09 | R10 |
|---|---|
| ![Sağlam kalan ön cam](old-regent-glass.png) | ![Regent camında kırık merkezi ve ince çatlaklar](regent-glass.png) |
| ![Işığı geçiren far](old-regent-lamp.png) | ![Çatlamış, kararmış far](regent-lamp.png) |
| ![Yalnız ezilen tampon](old-regent-bumper.png) | ![Çamurlukta tutunup ortada sarkan tampon](regent-bumper.png) |

| Araç | Darbe öncesi hız | Hasar | Cam | Far | Tampon |
|---|---:|---:|---|---|---|
| Regent LX | 50,2 km/sa | %55,6 | [Önce](old-regent-glass.png) · [Sonra](regent-glass.png) | [Önce](old-regent-lamp.png) · [Sonra](regent-lamp.png) | [Önce](old-regent-bumper.png) · [Sonra](regent-bumper.png) |
| Vela GT | 50,2 km/sa | %55,7 | [Önce](old-coupe-glass.png) · [Sonra](coupe-glass.png) | [Önce](old-coupe-lamp.png) · [Sonra](coupe-lamp.png) | [Önce](old-coupe-bumper.png) · [Sonra](coupe-bumper.png) |
| Kora 4×4 | 50,0 km/sa | %48,3 | [Önce](old-kora-glass.png) · [Sonra](kora-glass.png) | [Önce](old-kora-lamp.png) · [Sonra](kora-lamp.png) | [Önce](old-kora-bumper.png) · [Sonra](kora-bumper.png) |

[Çekim aracı](../../../examples/impact_check.rs) 35. karede ve darbeden 76 kare sonra oyun saatini durduruyor. Her açı için 16 örnek çiziliyor. Yalnız inceleme kameralarını örten bariyer ve işaretler gizleniyor. Fizik, araç parçaları ve duman korunuyor. Vela’nın farı kopan kaputun üzerinde. Kora’nın kopan ön parçası camın üstüne geliyor. Bir bölümü ışık vermeye devam eden dış LED ve tavandaki sağlam ışık sırası görülebiliyor.

[Dokuz çiftte](pixels.json) darbe öncesi hiçbir pikselin renk kanalı farkı 10/255’i geçmedi. Darbeden sonra merkezdeki 640 × 360 alanda bu eşiği 18.480 ile 119.453 arasında piksel geçti. Bu sayı yakın plandaki bütün değişiklikleri içerir. Yalnız kırık alanını ölçmez. Eski ve yeni sürümde sürüş, darbe ve sıfırlama izleri aynı çıktı. [Video](regent.mp4) normal sahnede bariyeri gösterir. 447 kare, saniyede 30 kare ve 48 kHz stereo motor karışımı çevrimdışı kaydedildi.

## Ağır darbe ve sıfırlama

[Editör ve oyun kayıtları](runs.json) ilk darbeyi, motorun devre dışı kaldığı anı ve sıfırlama sonrasını içerir. Native editörde Metal ile üç araç, Chrome WebGPU’da hem TypeScript hem Rust ile üçer araç denendi. Ağır darbede dört parça ayrıldı. Sıfırlama sonrasında araçlar yeniden hızlandı. WebGPU’da dört tekerlek de tekrar yere temas etti.

| WebGPU · 1152 × 720 | Regent LX | Kabinde kırık | Onarımdan sonra | Vela GT | Kora 4×4 |
|---|---|---|---|---|---|
| TypeScript | [Darbe](ts-regent.png) | [Ön cam](ts-cabin-broken.png) | [Ön cam](ts-cabin-reset.png) | [Darbe](ts-coupe.png) | [Darbe](ts-kora.png) |
| Rust | [Darbe](rust-regent.png) | [Ön cam](rust-cabin-broken.png) | [Ön cam](rust-cabin-reset.png) | [Darbe](rust-coupe.png) | [Darbe](rust-kora.png) |

Kabin çekiminde alevler çatlağın merkezini örtüyor. Arkadan takip kamerası ön optiği göstermiyor. Dokuz dış yakın planı Metal’de inceledik. WebGPU için aynı açılarda piksel eşitliği ölçülmedi.

## Ayrı yüzey deneyi

[Metal okuma testi](../../../src/renderer/fracture_test.rs) çizimdeki WGSL işlevlerine iki metre genişliğinde bir araç için bilinen noktalar verir. Sol ön köşe darbesinde far ışığı kayıp katsayısı solda 1, sağda 0 çıktı. Merkezden önden darbede 1024 örnekte iz şiddeti 0,60 iken 132 örnekte çatlak çizgisi vardı, delik yoktu. Şiddet 1,00 olduğunda 51 örnek açıklığın içinde kaldı. Arka camda etkilenen örnek sayısı sıfırdı. Bu şiddetler aracın toplam hasar göstergesinden ayrıdır.

Ön ve arka alt uçta sınanan orta nokta 113,9 mm aşağı ve 45,6 mm dışarı kaydı. Yan darbe ve üst yüzeyde bu ek kayma sıfırdı. Salınım testi 120 Hz’de 90 adımın ardından kalıcı şeklin sabit kaldığını denetler. Tampon ayrı bir gövdeye dönüşmez. Kırık cam çevreye fiziksel parçalar saçmaz. Eşikler ve sayılar test düzeneğine aittir. Farklı modellerde sonuç ağ yoğunluğuna, malzeme adına ve araç oranlarına bağlıdır.

## Süre

[Altı çift Metal ölçümü](times.json) aynı Regent projesinde 1920 × 1080 tam çözünürlükle alındı. Sıra her çiftte tersine döndü. İlk üç çiftle son üç çift arasında editör ve WebGPU testleri çalıştı. Her koşuda normal sürüşte ve ağır darbeden hemen sonra 64’er kare ölçüldü. Sekiz karelik her grubun başında ve sonunda GPU kuyruğu beklendi. Oyun güncellemesi, fizik ve çizim dahil. Ekrana sunum, panel, görüntü okuma ve PNG yazımı hariç. Oyun sabit 1/30 saniyelik adımlarla ilerledi. Bu süreler canlı editör FPS’i vermez.

| Eş | Sürüş önce | Sürüş R10 | Enkaz önce | Enkaz R10 |
|---|---:|---:|---:|---:|
| 1 | 17,35 | 16,98 | 18,28 | 17,60 |
| 2 | 67,42 | 16,49 | 16,56 | 21,33 |
| 3 | 17,26 | 16,01 | 15,65 | 19,31 |
| 4 | 14,47 | 12,98 | 16,35 | 14,38 |
| 5 | 14,23 | 13,23 | 15,06 | 15,88 |
| 6 | 13,38 | 12,87 | 14,91 | 16,01 |
| Ortalama | 24,02 | 14,76 | 16,13 | 17,42 |
| Ortanca grup | 15,41 | 14,11 | 15,65 | 16,28 |
| En yavaş grup | 97,45 | 20,75 | 23,77 | 49,74 |

Tablo ms/kare cinsindendir. Tüm koşular adaptör bağlıyken yapıldı. Arka plan yükü ve güç sınırı denetlenmedi. Kameranın örneklenen konumu, hedefi ve görüş açısı aynı kaldı. Darbe öncesindeki ikinci eski koşuda çok uzun beklemeler vardı. Bu nedenle sağlam araçta hız kazanımı sonucu çıkarmıyoruz. Darbe sonrası altı koşunun dördü daha yavaş. Grup ortancası 15,65’ten 16,28 ms’ye, ortalama 16,13’ten 17,42 ms’ye çıktı. En yavaş R10 grubunda kare başına 49,74 ms görüldü. Ek geçiş veya fizik gövdesi yok. Hasarlı yüzeylerin çizimi ek hesap yapıyor. Bu test tek başına uzun beklemelerin nedenini ayırmıyor.

## Tekrarlama

1. Apple Silicon üzerinde `cargo test --locked --release --lib -- --test-threads=1` ve ardından `cargo test --locked --release --lib fracture_gpu -- --ignored --nocapture --test-threads=1` çalıştır. Bu kayıtta ilk komut 331 test geçirdi, 43 özel donanım veya ayrı çalışma gerektiren testi atladı. İkinci komut Metal yüzey testini ayrıca çalıştırdı.
2. Yeni bir deney dizininde `npm run test:impact -- DENEY` ile örnekleri oluştur. Bu turda [aynı sınamanın](../../../scripts/vehicles/verify-impact.mjs) oluşturduğu temiz R09 proje kopyaları kullanıldı. TS ve Rust için her projede `node luma.mjs package --platform web` tekrar çalıştırıldı. [Web deneyi](../../../scripts/vehicles/impact-web.mjs) ve `impact_preview_with_metal` yeniden çalıştı. Editör paketi `npm run editor:app` ile yenilendi. Proje merkezinin yanı sıra her iki projenin ana ve çarpışma sahneleri açıldı.
3. c83d96f’nin ayrı bir kopyasında yalnız [çekim aracını](../../../examples/impact_check.rs) güncelle. Eski ve yeni kaynaklarda `cargo build --release --locked --features editor,diagnostics,audio-check --example impact_check` çalıştır. İki ikiliyi ayrı yerlerde tut. Aşağıdaki çıktı yollarında mutlak dizin kullan.
4. Her iki ikiliyi aynı TypeScript projesinden çalıştır. `regent-ts` için araç kimliği `regent`, `circuit-ts` için `coupe` ve `kora`. Her araçta eskisiyle `impact_check DENEY/old-ARAC ARAC --detail`, yenisiyle `impact_check DENEY/detail-ARAC ARAC --detail` çalıştır. Yenisinde ayrıca `impact_check DENEY/partial-regent regent --partial-movie` ile filmi çek.
5. Aynı Regent projesinde `impact_check DENEY/before1 regent --bench` ve `impact_check DENEY/after1 regent --bench` ile başla. Her çiftte eski ve yeni sırasını ters çevirerek altıya kadar tekrarla. Başka GPU deneyiyle çakıştırma.
6. `node scripts/vehicles/fracture-record.mjs DENEY YENI_DIZIN` ile karşılaştırmayı çıkar. Görüntüleri ve filmi inceledikten sonra seçilen dosyaları bu klasöre al. `node scripts/vehicles/fracture-report.mjs --reviewed --video --pixels DENEY` özgün çiftlerden piksel farkını tekrar hesaplar ve dosya özetlerini yeniler. Mevcut kaydı denetlemek için yalnızca `node scripts/vehicles/fracture-report.mjs --video` yeterlidir.

Buradaki Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma logoları kaldırdı, boyayı, malzemeleri ve çamurlukları değiştirdi, hareketli yürüyen aksamı, lambaları ve aerodinamik parçaları ekledi. [Değişiklikler ve atıf](../../../assets/vehicles/LICENSE.md). Vela ve Kora için R08’de ayrılan yüzeyler bu çekimlerde aynı modelleri kullanır. Ham çalışma dosyaları ve kullanıcı referansları dağıtıma dahil değildir.
