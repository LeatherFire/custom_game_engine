# Regent LX · 2001

[Galeride incele](../index.html#regent) · [Kendi projende aç](../../../scripts/vehicles/sedan/README.md) · [Kora ve Vela ile karşılaştır](../README.md) · [Kaynaklar ve kullanım koşulları](../../../assets/vehicles/LICENSE.md)

Gümüş renkli, dört kapılı sedanı kullanıcının verdiği on bir açıdan modelledik. Yan görünüş aks ve kapı yerlerini, üst kesit motor, kabin ve bagajın birbirine göre konumunu belirledi. Izgara referanslar arasında değişiyor. Önden görünüşteki yatay lameller varsayılan. Petek sürümü de model olarak geliyor. Ölçüler ve sürüş ayarları bu örnek için seçildi. Gerçek bir otomobilin üretici verisi veya test kaydı sayılmamalı.

[![Regent LX, Luma stüdyosunda](metal-hero.png)](showcase.mp4)

**[Stüdyo turu · 36 sn](showcase.mp4)** · **[Sesli sürüş · 27 sn](regent.mp4)**

[Stüdyo](../../../examples/support/showcase.rs) 1920 × 1080, [sürüş](../../../examples/regent_check.rs) 1280 × 720. İkisi de saniyede 30 ayrı Metal karesiyle kaydedildi. Stüdyo sessizdir. Sürüşte 48 kHz stereo ses aynı zaman çizelgesinden hesaplandı. Galerideki Blender karşılıkları bu filmlere eklenmedi.

**Proje Merkezi → Hazır sahneler → Regent LX** ile damalı alanı aç. Oynat modunda 3B alanı sol tuşla sürükle. **Ortala** bakışı ve yakınlığı, **Aracı sıfırla** aracı başlangıç durumuna döndürür.

**Editörde** sahne ağacından **Regent LX / 2001** seç. **Stüdyo** düğmesi aracı yakından incelemeye alır. **Motor**, **Bagaj**, **Kabin**, **Kesit → Plan** ve **Çıplak şasi** aynı belgeden gelir. **Durdur** ile damalı alana dön. **Oynat → Sürücü → Gövde panelleri** ile kaputu hareket ettir. Sıfırlama otomobili kapalı gövdeyle başlangıç noktasına getirir. Deneme açıklıkları proje dosyasına yazılmaz.

## Damalı alan

[Galeride aç](../index.html#regent-grid) · [Metal](ts-metal-start.png) · [WebGPU](ts-web-start.png) · [Editör](editor-track.png) · [Sürüş](regent.mp4)

Başlangıçta dört nesne var. Sahne ağacından Regent'i, kamerayı, güneşi veya zemini seçebilirsin. Pist binaları, bariyerler ve rampalar bu belgede ve dağıtım paketinde yok. [Özgün desen](../../../scripts/vehicles/checker.mjs) 2 m genişlikte kareler ve 1 m aralıklı ince çizgilerden oluşuyor. 8.192 × 8.192 m alan iki üçgen, bir malzeme ve gömülü 512 × 512 PNG kullanıyor. [Zemin dosyası](grid-inspection.json) 5.244 bayt. Tek sabit çarpışma kutusu karelerin tamamını kaplıyor.

**Güneş → Ayrıntılar → Sahne sisi** ile havayı değiştir. Galeride **Alan** bölümünün ilk iki açısında **Sis kapalı** ve **Sis açık** arasında geçiş yapabilirsin. Sonraki on çekimde aynı düğmeler Metal ve WebGPU kayıtlarını karşılaştırır. [Aynı sahneyi](../../../scripts/vehicles/compare-grid.mjs) aynı kamera, ışık, araç ve pozlamayla 2.560 × 1.440 çözünürlükte Metal üzerinde kaydettik. Her açı için 32 kare bekledik. **Devral** kontrolünde `fog` anahtarını kaldırdık. **Kapalı** seçildiğinde `fog: false` ile hem hacimsel sis hem basit sis atlanıyor. Gökyüzü, bulutlar, cam geçirgenliği ve yansımalar korunuyor.

| Yeni projede sis kapalı | Önceki atmosfer ayarı |
| --- | --- |
| [![Ön üç çeyrek](clear-front.png)](clear-front.png) | [![Aynı açı, sisli](fog-front.png)](fog-front.png) |
| [Yan görünüm](clear-profile.png) | [Aynı açı, sisli](fog-profile.png) |

## Model bütçesi

<!-- inventory -->

| [Dosya envanteri](models.json) | GLB | Boyut | Parça örneği | Teker bağlantısı | Üçgen |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yatay ızgara | 28 | 44.638.904 bayt | 64 | 38 | 1.230.442 |

<!-- /inventory -->

Aynı parça dört köşede varsa üçgenleri dört kez, dosyayı bir kez saydık. Bu sayılar tam ayrıntılı kaynak modele ait. Çizim geçişleri, görünürlük ve sadeleştirme bu sayıya dahil değil. Bu yakın çekim bütçesidir. Yoğun trafikte aynı otomobilin onlarca kopyasının maliyetini ölçmedik.

Petek ızgarayla birlikte [29 dosya](inspection.json) hem Khronos 2.0.0-dev.3.10 hem Luma denetiminden geçti. Hata ve uyarı yok. Dört dosyadaki yedi `IMAGE_NPOT_DIMENSIONS` bilgi kaydı 1536 × 576, 768 × 384 ve 384 × 384 boyutlu dokulara ait. Kamera kayıtları araç üzerinde görünen göstergeleri ve plakaları da içeriyor.

## Boyut ve hareket sınaması

[Üretim kaydı](../../../scripts/vehicles/regent-source.json) ile [tarama kodunda](../../../scripts/vehicles/sedan/fit.py) hangi parçaların karşılaştırıldığını inceleyebilirsin. Tablodaki konumlar geometrik örneklerdir. Ara konumların tamamı ve temas kuvvetleri hakkında sonuç vermezler.

| İnceleme | Örnekler | Bulgu |
| --- | --- | --- |
| Lastik zarfı ve bağlantılar | Her önde 31 açı × 11 yükseklik, her arkada 11 yükseklik | 704 konumda kesişme yok. İç teker uç açısı 34,36°. Yay uzunluğu 382,8–582,7 mm. |
| Kapılar, kaput ve bagaj | Altı parçada %0–100 arası birer puanlık adımlar. Her kapı için bitişik kapı ayrıca 18 konumda | Kapalı ve açık uçlar dahil 606 konumda taranan çiftlerde kesişme yok. |
| Direksiyon simidi ve ibre | Simit için 145, ibre için 61 konum | Taranan sabit parçalara temas yok. |
| Sabit yüzeyler | İki ayna ayağı, ön ve arka çamurluk kaplamaları, silecek milleri ve kolları | Altı parça çiftinde görünür yüzeylerle üçgen kesişmesi yok. |
| Vites işareti | R, N, D | Üç ayrı işaret konumu. Her ileri vites D kullanıyor. |

İlk taramada beşer puanlık adımlar kapı fitili, ayna tabanı ve kaput kilidi yakınındaki kesişmeleri atlıyordu. Menteşelere sabit pim, burç ve hareketli kol eklendi. Bagaj kolları arka rafın altındaki iki yuvaya giriyor. Kapı ağızları, kaput kilidinin karşılığı ve cam dibindeki parçalar yeniden biçimlendirildi. Blender denetimi dışa aktarmadan önce modelin üçgenleri üzerinde çalışır.

Kapılar ve kapaklar görüntüde menteşe çevresinde döner. Bariyerler aracın ana çarpışma gövdesine etki eder. Açık kapıya ait ayrı bir fizik gövdesi yok. Aynalar gösterim yüzeyidir. Yakıt, sıcaklık, kilometre sayacı ve vites kolu sabittir.

| Görünüm | Luma · Metal | Blender · Cycles |
| --- | --- | --- |
| Kapalı | [Ön çapraz](metal-hero.png) · [Arka çapraz](metal-back.png) | [Ön çapraz](blender-hero.png) · [Arka çapraz](blender-back.png) |
| Altı panel açık | [Gövde](metal-open.png) · [Motor](metal-bay.png) · [Bagaj](metal-luggage.png) | [Gövde](blender-open.png) · [Motor](blender-bay.png) · [Bagaj](blender-luggage.png) |
| İç mekân | [Kabin](metal-room.png) · [Kadran](metal-dial.png) · [Kapı](metal-door.png) | [Kabin](blender-room.png) · [Kadran](blender-dial.png) · [Kapı](blender-door.png) |
| Taşıyıcılar | [Üst kesit](metal-plan.png) · [Şasi](metal-chassis.png) · [Jant](metal-rim.png) | [Üst kesit](blender-plan.png) · [Şasi](blender-chassis.png) · [Jant](blender-rim.png) |

## Sürüş fiziği

1.810 kg, 381 N·m, dört ileri otomatik, arkadan itişli ve açık diferansiyelli ayar kullanıldı. [16 deneydeki sayılar](physics.json) ve [aynı girdileri üreten kod](../../../scripts/vehicles/physics.mjs) birlikte saklanıyor. Teker başına küre taraması kullanıldı. Işınla frenleme ve farklı diferansiyeller ayrı kontrol koşularıdır.

| Deney | Ölçülen değer |
| --- | ---: |
| 0–100 km/sa | 9,967 sn |
| Kuru zeminde 80,132 km/sa → duruş | 28,723 m |
| Düşük tutuşta 80,005 km/sa → duruş | 66,518 m |
| Kuru zeminde, ışınla 80,132 km/sa → duruş | 28,764 m |
| Tek teker tümseği, ön sol ve sağ sıkışma | +67,22 ve −4,38 mm |
| Yaklaşık 60 km/sa girişle yön değişimi, normal ve el frenli | 39,87° ve 55,68° |
| Rampada dört tekerin havada olduğu kesintisiz süre | 1,20 sn |
| Farklı sağ ve sol tutuşta ilerleme, açık / sınırlı / kilitli diferansiyel | 1,36 / 2,43 / 5,29 m |
| Otomatik tur, en büyük hat sapması | 54,7 sn, 0,87 m |

Hızlanma ve düz frenleme damalı alanı kullanır. [Yalnızca rampa ve otomatik tur](../../../scripts/vehicles/verify-regent.mjs) için aynı araç bileşenini Sürüş Pisti'ne taşıdık. `physics.json` içinde `circuitSha256` dağıtılan alanı, `obstaclesSha256` sınama pistini tanımlar. Eğim, tek teker tümseği ve diferansiyel gibi sınamalar kendi düzeneklerinde çalışır.

Her adım 1/120 sn. 30, 60 ve 120 Hz güncellemelerle aynı girdiler yerel Rust ve Node üzerinde WASM'da tekrarlandı. 30 Hz'de kaydedilen **6.000 örnekte** ölçülen en büyük konum ve hız farkı sıfırdı. Bu deney çizim süresini ölçmez. Frenlemelerde ABS açık, kuru yüzey tutuş çarpanı 1 ve düşük tutuş 0,41. Duruş eşiği 0,04 m/s. Rampada ön tekerler 133 ms, arkalar 200 ms içinde tam açıldı. Bu fizik ayarları bir gerçek araç veya eşlenmiş Chaos Vehicles doğrulaması oluşturmaz.

## Sürücü ve panel deneyi

[Metal kayıt kodu](../../../examples/regent_check.rs) aracın gövde pozunu çıkarıp gerçek sahne nesnelerinin yerel dönüşlerini ve işaret konumunu ölçer. Tek bir ekran görüntüsünden değer okunmaz. **0,5** komutu kaputta **28,5°**, **1** komutu **57°** hedefler. Tam açık durumda bagaj 76°, ön kapılar 65°, arka kapılar 63° yol alır. İki tarafta dönüş yönü zıttır. [WebGPU deneyi](../../../scripts/vehicles/browser.mjs) ise dağıtım paketinde klavye ve fare kullanır. Aynı kamera ve aynı açıklık çekmecesiyle, arayüz dışındaki 640 × 308 pikselde üç renk kanalının toplam mutlak farkı 108'i geçen pikselleri sayar.

- [Damalı alan](editor-track.png) · [Stüdyo](editor-body.png) · [Tüm paneller](editor-open.png) · [Tek kapı ve kesit](editor-section-door.png)
- [Motor](editor-bay.png) · [Kabin](editor-room.png) · [Bagaj](editor-trunk.png) · [Plan](editor-plan.png) · [Şasi](editor-chassis.png)
- [Lambalar](editor-lamps.png) · [Sürüşte yarım açık kaput](editor-live-hood.png) · [Sürücü koltuğu](editor-driver.png)

[Editör sınaması](../../../src/editor/level/tests/panels.rs) çizilen menteşe açılarını, sıfırlamayı ve durdurunca asıl sahneye dönüşü denetler. Kayıt sırasında pencerede görülen FPS sayacı canlı oyun hızı ölçümü için kullanılamaz.

<!-- instruments -->

[Metal TS](ts-metal.json) ve [Metal Rust](rust-metal.json) koşularının her biri 820 kare sürdü. TS kaydında en yüksek hız 104,64 km/sa, en büyük simit açısı 122,37°, ibrenin son fizik hızına göre en büyük açı farkı 0,3327°.

<!-- /instruments -->

Gösterge panosunda mil/saat, arayüzde km/saat okunur. Açılma komutu verilen gerçek modellere bakıldığında 74. karede kaput 28,50°, 121. karede altı parça birden tam açık. 160. karede hepsi kapalı. [Geri vites](ts-metal-driver-r.png), [dönüş](ts-metal-turn.png), [hızlanma](ts-metal-speed.png) ve [fren](ts-metal-brake.png) kayıtları aynı sürüşten.

## Koltuğa bağlı kamera

Önceki sürümde oyun bir sonraki gövde konumunu hız ve kare süresinden tahmin ediyordu. `scene.camera({ vehicle, position, target })` ve `Commands::vehicle_camera` göz ile hedefi aracın yerel uzayında saklar. [Motor](../../../src/scene/camera_mount.rs) gövdenin çizileceği konum ve dönüşü fizik adımından sonra kullanır. Böylece aynı araçtaki cam, direksiyon, göstergeler ve kamera birlikte hareket eder. Direksiyona göre bakış sabitken yol ve ufuk süspansiyona göre eğilir.

Metal sürüşünde göz ile hedefi her dilde **184 kabin karesinde** çizilen şasiye geri dönüştürdük. En büyük konum farkı iki dilde de göz için 0,001 mm, hedef için 0,002 mm altında kaldı. Bunlar oyun içi koordinat farklarıdır. Native editörde 106 kare boyunca sırasıyla 1/47, 1/30, 1/21 ve 1/29 sn aralıklar kullanıldı. 0,02 mm göz sınırı aşıldığında test başarısız olur. [Duraklatma testi](../../../src/scene/camera_mount.rs) tek seferlik kamera bağlantısının serbest inceleme sonrası geri gelmesini ve bu sırada verilen yeni dünya kamerasının önceliğini denetler.

[WebGPU piksel deneyi](../../../scripts/vehicles/dial.mjs) 960 × 600 görüntüde direksiyon göbeğindeki amblemin parlak alanının merkezini ölçer. Amblem, ibre ve vites işaretini aynı görüntüden ayrı renk ve konum eşikleriyle seçer. Aşağıda ilk iki sütun, duruş ve düz hızlanma görüntüleri arasındaki iki boyutlu merkez uzaklığıdır. İki koşuda da hız 18 m/s eşiğini geçtiğinde hızlanma karesi istendi. Önceki iki kare eski pistte ayrı bir sürüşten geldi. Zaman ve ışık koşulları değişti. Aşağıdaki değişken adım deneyi üç kamerayı aynı damalı alanda eşleştirir. Parlama ve kenar yumuşatma merkezin kesirli piksel kadar değişmesine yol açabilir.

<!-- camera -->

| Paket | [Önce](old-camera.json) | Şasi bağlantısıyla | İbrenin ekseni | D ve R arası | Değişken adımda en büyük sapma |
| --- | ---: | ---: | ---: | ---: | ---: |
| [TypeScript](ts-web.json) | [43,58 px](old-camera-ts-speed.png) | [0,18 px](ts-web-speed.png) | −26,11° → 52,45° | [14,46 px](ts-web-driver-r.png) | [1,032 px](ts-seat.json) |
| [Rust](rust-web.json) | [42,60 px](old-camera-rust-speed.png) | [0,37 px](rust-web-speed.png) | −25,53° → 52,50° | [14,46 px](rust-web-driver-r.png) | [1,685 px](rust-seat.json) |

<!-- /camera -->

### Aynı hızda ve aynı zaman aralıklarıyla

[Çevrimdışı galeride](../index.html#regent-seat) hız eğrisi üzerinde gez. Önceki TS hesabı solda, yeni iki kadran yanında. Görüntülerin altındaki değerler amblemin kendi ilk karesine göre kaymasıdır. Göstergeye tıklarsan tüm kareler tek sayfada açılır.

[Önceki tahmini](../../../scripts/vehicles/predict.mjs) yeniden çalıştırmak için TS paketini geçici bir dizine kopyaladık. Yalnız kabin kamerasının hesabı değişti. Oyun betiği dışındaki tüm dağıtım dosyalarının aynı kaldığını denetledik. [Tahmin](predicted-seat.json) ve [şasi](ts-seat.json) kayıtlarının `inputs.rest` değerleri bu dosyaların ortak özetidir. Her ölçümde ileri konumu, hızı, vitesi, ABS durumunu ve o ana kadarki kare aralıklarını karşılaştırdık.

<!-- replay -->

| Kamera | Görünen kare | Ortanca sapma | En büyük sapma | En yüksek hızda | İlk ABS örneğinde |
| --- | ---: | ---: | ---: | ---: | ---: |
| [TS · Önceki tahmin](predicted-seat.png) | 22 / 32 | 4,545 px | 26,461 px | Görünmüyor | 4,383 px |
| [TS · Şasi](ts-seat.png) | 32 / 32 | 0,408 px | 1,032 px | 0,411 px | 0,865 px |
| [Rust · Şasi](rust-seat.png) | 32 / 32 | 0,611 px | 1,685 px | 0,563 px | 1,118 px |

<!-- /replay -->

Önceki yöntemde koltuk bazı kesitlerde direksiyon göbeğini kapatıyor. Kumaştaki ve paneldeki parlak piksellerin amblemle karışmasını önlemek için 96 kesiti ayrı inceledik. [Piksel denetimi](../../../scripts/vehicles/dial.mjs) düz sürüşte önce aydınlık satır gruplarını ayırır. Yatay amblem için 25–66 piksel genişlik, 7–22 piksel yükseklik ve ikiden büyük en-boy oranı arar. Konumun ilk görüntüyle aynı olması gerekmez. [Ölçüm](../../../scripts/vehicles/seat.mjs) amblem bölgesinde 41–649 parlak piksel ve aynı kesitte vites işaretinde en az 3 kırmızı piksel ister. Gösterge görünmüyorsa o kesitte kayma hesaplamaz. Ortanca ve en büyük değer yalnız görüntüsü okunabilen örnekleri kapsar. Şasiye bağlı iki kamera da 32 kesitin tamamında okunabildi. [Karşılaştırma](../../../scripts/vehicles/seat.mjs) her durakta önceki ve yeni TS sürüşünün vites ve ABS durumunu, aynı kare aralıklarını, 0,001 m altındaki konum ve 0,001 m/sn altındaki hız farklarını doğrular.

<!-- peak-shift -->

Eski tahminle en büyük ölçülebilen kayma 7,04 saniyede, 77,8 km/sa hızda görüldü. Aynı anda şasiye bağlı TS kamerasında 0,403 px ve Rust kamerasında 1,055 px kayma ölçtük.

<!-- /peak-shift -->

[Değişken adım deneyinde](../../../scripts/vehicles/seat.mjs) iki dağıtım paketini aynı tuşlarla kullandık. Test ısınma sırasında kare başına 1/60 saniye ilerler. Sonra yalnız tarayıcının oyuncuya sunduğu kare zamanlarını değiştirir. 0–100 ms arasındaki 13 aralığın sırasını kaydırarak 403 kare ilerlettik. Sürüşün 9,68 saniyesinde hız 97,95 km/sa oldu. Sonraki 3,96 saniyede ABS etkinleşti ve araç durdu. İlk konum dahil 32 durakta 140 × 208 piksel kadran alanını kaydettik. Ölçümler bu 32 örnekle sınırlıdır. Bu deney canlı süre ölçmez. Koordinatlar ve adım dizileri JSON'da, kesitler soldan sağa ve yukarıdan aşağıya sırayla [önceki hesap](predicted-seat.png), [TS](ts-seat.png) ve [Rust](rust-seat.png) görüntülerinde.

[![Hızlanma ve frende ibre ile direksiyon göbeğinin 32 konumu](ts-seat.png)](rust-seat.png)

Ayrı bir Rust sürüşünde direksiyon [düz konumdan](wheel-neutral.png) [yaklaşık yarım tura](wheel-inverted.png) geldi. Amblem kanatları tekrar yatay göründüğü için ilk otomatik sınama bunu hareketsiz saydı. [Düzeltilen denetim](../../../scripts/vehicles/dial.mjs) kanatların eksenini ve amblemin merkezini birlikte kullanır. [Modelde](../../../scripts/vehicles/sedan/console.py) işaret dönme ekseninden 11 mm yukarıda, göbek yüzü eksen boyunca 21 mm önde. Pikselden geçen ışının bu düzlemle kesişimi yaklaşık 172° dönüş verdi. Düğmeler de yer değiştirdi. Bu görüntüden tam tur sayısı çıkarılamaz.

Normal tarayıcı oturumlarında ikinci vites, geri vites, direksiyon ve ABS denendi. [Kapalı duruma](ts-web-closed.png) göre değişen piksel sayısını üç panel durumunda ölçtük. Son sütunlar, ilk etkileşimden sonra 48 kHz ses çıkışındaki etkin blokları ve sol ile sağ sinyalin ayrıştığı blokları gösteriyor.

<!-- browser -->

| Paket | Kare | En yüksek hız | Yarım kaput | Tümü açık | Yeniden kapalı | Sesli blok / toplam | Stereo farkı olan blok |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [TypeScript](ts-web.json) | 1.156 | 65,73 km/sa | [25.611](ts-web-half.png) | [48.414](ts-web-open.png) | [8](ts-web-shut.png) | 431 / 433 | 325 |
| [Rust](rust-web.json) | 1.107 | 66,86 km/sa | [25.646](rust-web-half.png) | [48.358](rust-web-open.png) | [12](rust-web-shut.png) | 412 / 413 | 319 |

<!-- /browser -->

## Ön cam ve arka lambalar

Önceki pistte ilk camda hacim kullanınca sabit koltuktan bakarken gökyüzünde [koyu bir şerit](before-glass.png) oluştu. Otomobilin camını tek katmanlı geçirgen yüzey olarak hazırladık. (615, 198) noktasından başlayan 331 × 92 piksel bölgede tüm kanalları 100'ün altında kalan piksel sayısı ilk görüntüde 3.121, [damalı alanda](regent-driver.png) sıfır. Arka plan ve aydınlatma da değiştiği için bu iki görüntü tek başına cam değişikliğinin etkisini ölçmez. [Bu kontrol](windshield.json) yalnız sabit görüşteki şeridi sınar. Sürüşte cam üzerinde yansımalar görülebilir.

İlk [kapalı](before-off.png) ve [frenli](before-brake.png) çiftte kırmızı lensin merkezi beyaza dönüyordu. Aynı fren girişinde sol yarıda beyaz artış ölçütünü geçen piksel sayısı 5.681'di. Lens dokusu ve emisyonu ayarlandı. Şimdi her iki hedefte de yalnız frenle bu sayı sıfır. Aşağıdaki her hücrede önce komut verilen araç, sonra aynı modeli kullanan ikinci araç var.

<!-- lamps -->

| Hedef | Fren, kırmızı | Fren, beyaz | Geri, beyaz | Fren ve geri, kırmızı | Fren ve geri, beyaz |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Metal](regent-lamps.json) | [8.009 / 18](regent-lamps-brake.png) | 0 / 0 | [2.550 / 1](regent-lamps-reverse.png) | [8.138 / 40](regent-lamps-both.png) | 2.566 / 2 |
| [WebGPU](regent-web-lamps.json) | [8.035 / 23](regent-web-lamps-brake.png) | 0 / 0 | [2.574 / 0](regent-web-lamps-reverse.png) | [8.118 / 44](regent-web-lamps-both.png) | 2.571 / 0 |

<!-- /lamps -->

[Ölçüm](../../../scripts/vehicles/lamps.mjs) y = 225…600 bandında kapalı duruma göre artışı sayar. Giriş verilmeyen tarafta da yansımalar birkaç pikseli değiştirebilir. Yerdeki yansıma ayrı sayılır. [Metal](regent-lamps-reset.png) ve [WebGPU](regent-web-lamps-reset.png) sıfırlamasından sonra komut verilen araçta sayılan renk değişimleri sıfır. WebGPU kontrol aracında iki kırmızı piksel eşik üzerinde kaldı. Lambalar malzeme emisyonunu değiştirir. Arkaya ayrı bir aydınlatma konisi çizilmez.

Kayıtlı cam, lamba, kaput, ibre ve amblem ölçümlerini oyunları başlatmadan tekrarlamak için depoda FFmpeg ile `node scripts/vehicles/pixels.mjs` çalıştır. Bu komut orijinal PNG'leri kullanır.

## Paketler, tanı ve ses

<!-- package -->

[TS](ts-package.json) ve [Rust](rust-package.json) projelerinde `main` aynı 4 düğümlü, 27.411 baytlık belgeydi. İki hedefe de ana sahneyle birlikte [çarpışma sahnesini](../../impact/README.md) koyduk. 34 varlık ve yan dosyalarla birlikte 41 kaynak dosyasını paketlerle karşılaştırdık.

[Sesli sürüşte](regent.mp4) ilk 10 kareden sonra 810 kare ve kanal başına 1.296.000 örnek alındı. [Kira karışımının](audio.json) tepe değeri TS’de 0,464825, Rust’ta 0,464825. Diller arası örnek farkının kareli ortalama kökü 3,18 × 10⁻⁹. Metal sürüşünde 59 noktada TS ve Rust konum farkı 0 m.

<!-- /package -->

Ayrı bir deneme belgesi, editör, MCP ve geliştirme kayıtları paketlere girmedi. İki Mac uygulaması da yerel imzayla doğrulandı ve 24 kare çalıştı. Bunlar Developer ID ve noter onayı değildir.

- TypeScript AI02 kareleri [Metal](ai02-metal.png) ve [WebGPU](ai02-web.png) için 28 araç dosyasının 64 örneğini içeriyor. [Salt okunur MCP](mcp.json) 4 düğüm, tek araç ve dört temas bildirdi. Rust AI02 derlemeyi denetler. Rust'ta gerçek oyun ayrıca [Metal](rust-metal-driver.png) ve [WebGPU](rust-web-driver.png) oyuncularında çalıştırıldı.
- Kayıt sırasında rölanti, yük ve lastik katmanları kullanıldı. Bu rotada iniş darbesi yok. Darbe sesini [Kora'nın rampasında](../README.md#ses-ve-lambalar) ayrıca kontrol ettik.
- [TypeScript](ts-web.json) ve [Rust](rust-web.json) WebGPU kayıtlarındaki ses sayıları yazılım çıkışını ölçüyor. Fiziksel hoparlörleri ayrıca sınamadık.

## Canlı ölçüm

[Metal](../../../examples/vehicle_live.rs) normal Rust penceresinde, [WebGPU](../../../scripts/vehicles/live.mjs) TypeScript dağıtımında Chrome 159 ile çalıştı. M3 Pro, 1440 × 900, takip kamerası, Quality, araç sesi ve lambalar açık. Performans paneli kapalı, kare üretimi kapalı. 90 ısınma karesinden sonra gaz verildi. Z = 0 ile −140 m arasında geçen güncelleme aralıkları sayıldı. Dört lastik de temas etti. Araçlar −150 m sonrasında fren yaptı. Duruş ayrıca denetlendi.

<!-- timing -->

| Deneme | Aralık | Süre | Güncelleme/sn | Ortanca | p95 | 33,33 ms üzeri | Hız |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Metal 1 · Açık hava](live-1.json) | 164 | 10,241 sn | 16,01 | 41,54 ms | 192,31 ms | 86 | 98,69 km/sa |
| [Metal 1 · Sisli](fog-live-1.json) | 626 | 7,950 sn | 78,74 | 16,21 ms | 17,00 ms | 0 | 98,39 km/sa |
| [Metal 2 · Açık hava](live-2.json) | 627 | 7,946 sn | 78,90 | 16,08 ms | 17,07 ms | 0 | 98,39 km/sa |
| [Metal 2 · Sisli](fog-live-2.json) | 146 | 10,755 sn | 13,58 | 50,07 ms | 212,52 ms | 93 | 98,32 km/sa |
| [WebGPU 1 · Açık hava](live-1.json) | 477 | 7,950 sn | 60,00 | 16,70 ms | 17,60 ms | 0 | 98,39 km/sa |
| [WebGPU 1 · Sisli](fog-live-1.json) | 475 | 7,950 sn | 59,75 | 16,70 ms | 17,20 ms | 1 | 98,39 km/sa |
| [WebGPU 2 · Açık hava](live-2.json) | 477 | 7,949 sn | 60,01 | 16,70 ms | 17,50 ms | 0 | 98,39 km/sa |
| [WebGPU 2 · Sisli](fog-live-2.json) | 477 | 7,950 sn | 60,00 | 16,70 ms | 17,50 ms | 0 | 98,39 km/sa |

<!-- /timing -->

Koşular arasında kare süreleri belirgin biçimde değişti. İki tekrar sisin maliyetini sistemdeki diğer yüklerden ayırmaya yetmiyor. [Editör ölçümü](../../handling/README.md) oynatma, stüdyo ve hareketsiz düzenlemeyi ayrı değerlendirir.

[Kontrol 1](fog-live-1.json) ve [Kontrol 2](fog-live-2.json) aynı damalı alanın sis ayarını devralan kopyasında çalıştı. İki sürümde de varlık özetleri aynı. İlk çiftte sissiz, ikinci çiftte sisli koşu önce çalıştı. M3 Pro adaptöre bağlıydı. Başka uygulamalar açıktı, sistem yükü ve güç sınırı sabitlenmedi. Tek başına araç modelinin maliyetini bu sayılardan çıkaramayız. Zamanlar ekran sunum sıklığı, 120 Hz fizik adımı ve çevrimdışı videonun 30 kare/sn değerinden ayrı tutulmalı. Sabit 60 FPS, M1 ve eşlenmiş UE5 karşılaştırması açık.

## Tekrarlama

[Model ve proje kılavuzundan](../../../scripts/vehicles/sedan/README.md) başla. `npm run test:sedan -- --movie` yeni bir çalışma dizini açar. Stüdyo ve TS sürüş filmlerini, iki dilin sayısal kayıtlarını, WebGPU kadran kesitlerini ve editör karelerini orada incele. Canlı ölçüm için `CALISMA` değişkenine bu yeni çalışma dizininin yolunu ver. Karşılaştırma komutu aynı TS projesinin bir kontrol kopyasını oluşturur ve iki sırayla ölçer. Önceden kaydedilmiş sürelerin üzerine yazmaz.

```sh
LUMA_LIVE_FRAMES=1500 node scripts/vehicles/compare-grid.mjs "$CALISMA"
node scripts/vehicles/report-regent.mjs
node scripts/vehicles/pixels.mjs
npm run test:vehicle-gallery
```

Son üç komut kaynakları doğrular, PNG görüntülerinden ölçümleri yeniden çıkarır ve galeride üç kaydın 32 ölçüm noktasını eşler. Çalışma dizinindeki özel ses tamponları, kişisel yollar, proje kimlikleri ve ara paketler yayımlanmaz.
