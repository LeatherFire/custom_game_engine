# Sürüş Pisti · Kora 4×4 ve Vela GT

[Ses ve lambalar](#ses-ve-lambalar) · [Canlı ölçüm](#canlı-ölçüm) · [Regent LX stüdyosu](index.html#regent)

29 Aralık 2026 · [Aracı ayarla veya sür](../../scripts/vehicles/README.md) · [Blender kaynakları](../../scripts/vehicles/README.md#blenderda-açma) · [B, P1 ve parça bağlantısı](../../roadmap/VEHICLES.md) · [Lisanslar](../../assets/vehicles/LICENSE.md)

[![Kora 4×4, Luma Metal](kora-hero.png)](studio.mp4)

**[Stüdyo filmi · 32 sn](studio.mp4)** · **[Sürüş filmi · 27 sn](circuit.mp4)** · **[Süspansiyon · 20 sn](travel.mp4)** · **[Çevrimdışı inceleme](index.html)** · **[Regent LX · 2001](regent/README.md)**

Galeriyi yerel kopyada tarayıcıyla aç. Depoyu Git LFS içeriği olmadan indirdiysen önce `git lfs pull --include="output/vehicles/**"` çalıştır. Galeride model, editör ve pist görüntüleri arasında geçebilir, üç aracın ölçümlerini karşılaştırabilirsin. Beş film Luma'nın Metal karelerinden oluşuyor. İki stüdyo filmi ve süspansiyon 1920 × 1080 ve sessiz. Pist ve [Regent LX](regent/regent.mp4) 1280 × 720 ve stereo ses içerir. Filmler saniyede 30 kare oynar. Canlı çalışma süreleri ayrıca ölçüldü. [Stüdyo kamerası](../../examples/support/reel.rs) ve [sürüş girdileri](../../examples/vehicle_check.rs) kayıt sırasında tekrarlandı.

## Editörde aç

**Proje Merkezi → Hazır sahneler → Sürüş Pisti** ile aç. Yeni bir kopya için **Yeni proje → Sürüş Pisti → Sahneyi düzenle / main** yolunu izle. Sol şeritte Vela, sağda Kora var. Üstteki **Stüdyo** ile seçili aracı tek başına incele. **Durdur** ile piste dön. **Oynat** ile sür. W gaz, S fren ve otomatik geri vites, A ve D direksiyon, sol ok fren, sağ ok el freni. **Araç** düğmesi araç değiştirir. **Takip → Teker** ile yay ve kolları yolda izle. **Ortala** bakış ve yakınlığı geri getirir. Gazı tutarak [fareyle çevreye bakabilirsin](../handling/README.md). **Girdiler** ekranında atamaları değiştir.

[![Sürüş Pisti düzenlenirken](tuning.png)](circuit.png)

| Metal, 2560 × 1440 | Ön | Arka | Yakından | Ayrıntı |
|---|---|---|---|---|
| Kora 4×4 | [Gövde](kora-hero.png) | [Soğutma ve egzoz](kora-back.png) | [Süspansiyon](kora-shock.png) | [Tam direksiyon](kora-lock.png) |
| Vela GT | [Gövde](coupe-hero.png) | [Kanat ve difüzör](coupe-back.png) | [Frenler](coupe-rim.png) | [Arka panel](coupe-tail.png) |

[![Vela GT, Luma Metal](coupe-hero.png)](coupe-back.png)

**Native stüdyo** gerçek proje araçlarını ve kaydedilmemiş ayarlarını ayrı bir geçici sahneye alır. Yedi spot, zemin ve sabit frenle aynı fizik dünyası türü kullanılır. [Panel testi](../../src/editor/level/tests.rs) üst çubuktan stüdyoyu açtı, otomobilleri değiştirdi, tekerleri yönlendirdi. Çıkışta kamera, seçim ve kayıt öncesi belge korundu.

| Editör | Ön | Arka | Yan | Üst | Jant | Yakından |
|---|---|---|---|---|---|---|
| Kora · TR | [01](studio-kora-0.png) | [02](studio-kora-1.png) | [03](studio-kora-2.png) | [04](studio-kora-3.png) | [05](studio-kora-4.png) | [Süspansiyon](studio-kora-5.png) |
| Vela · EN | [01](studio-coupe-0.png) | [02](studio-coupe-1.png) | [03](studio-coupe-2.png) | [04](studio-coupe-3.png) | [05](studio-coupe-4.png) | [Poyra](studio-coupe-5.png) |

**[Pist testi](editor.json)** bir bağlantıyı değiştirdi. Belgede tek satır değişti. Geri alma ve yineleme çalıştı. Eksik bağlantı modeli reddedildi. 518 kontrollü güncellemede Kora 102,83 km/sa hıza çıktı. Tutuş çarpanı 0,3977'ye indi, araç havalandı, yere indi ve ABS devreye girdi. Durdurunca düzenleme görünümü geri geldi. Panelde görünen çevrimdışı süreler canlı hız hesabına girmedi.

[![Kora'nın arka tekeri pistte](kora-rear-wheel.png)](kora-front-wheel.png)

[Ön teker](kora-front-wheel.png) · [Temas ve yük](telemetry.png) · [Uçuş](flight.png) · [Kaput](kora-hood.png) · [Üstten](overhead.png) · [Vela kaput](coupe-hood.png) · [Dış çekim](coupe-exterior.png)

## Editörde bağlantı ölçümü

| Denge konumunda | Hareket hâlinde |
|---|---|
| [![Kora stüdyoda](studio-measure.png)](studio-measure.png) | [![Kora pistte](wheel-measure.png)](wheel-measure.png) |

**Stüdyo → Süspansiyon → 04 → Süspansiyonu ölç → 09 / kora-spring** ile sağ arkadaki yayı seç. Pistte aynı ölçüye **Oynat → Takip → Teker** ile ulaş. Turuncu A şasiye, mavi B poyraya bağlıdır. Beyaz çizgi tekerin iki hareket sınırını, yeşil nokta o anda çizilen merkezi gösterir. Bu kılavuz oyuna ve MCP görüntüsüne eklenmez.

Duran Kora'da uçlar arası 793,4 mm. Pistte 40 karelik kontrol aralığında 615,0–781,3 mm ölçüldü. [Metal testi](../../src/editor/level/tests.rs) yay modelinin konum, dönüş ve ölçeğinden hareketli ucun nerede olması gerektiğini ayrı hesapladı. Her ölçümde kılavuzla fark 0,01 mm altındaydı. Kılavuz çizilen ara pozu izler, fizik değerleri son tamamlanan adımı gösterir.

## Sağ arka süspansiyon

[Süspansiyon filmi](travel.mp4) beş saniye boyunca her fizik adımını kaydeder. 600 ayrı Metal karesi, saniyede 30 kare oynatıldığında 20 saniye sürer. [Galeride](index.html) Kora'yı seç, **Süspansiyon · ¼ hız** düğmesine bas. Grafikte aşağı yön tekerin açılmasıdır. Kesik çizgi yüklü denge konumunu gösterir. Oklarla birer fizik adımı ilerle. [Ham veri](travel.json) · [Kayıt kodu](../../examples/support/suspension.rs) · [Denetim](../../scripts/vehicles/travel.mjs)

| Galerideki kare | İleri hız | Dengeye göre sıkışma | İki bağlantı arası | Sağ arka yükü | Yük taşıyan teker |
|---|---:|---:|---:|---:|---:|
| 118 · Tümsek | 96,6 km/sa | +189 mm | 610 mm | 10.535 N | 4 |
| 293 · Kalkış | 98,2 km/sa | +21 mm | 773 mm | 0 N | 0 |
| 460 · Sağ arka yeniden yüklendi | 94,0 km/sa | −126 mm | 917 mm | 31.296 N | 4 |

İlk kayıtta teker rampanın kenarını geçince bir fizik adımında 215 mm aşağı iniyordu. [İlk ölçüm](before-travel.json) ile aynı girdilerde, düzeltilmiş [dikey harekette](../../src/physics/vehicle/suspension.rs) bu fark 7 mm. Tüm filmde en hızlı açılma 14 mm/adım. İki kayıt aynı konumdan başlar, yoldaki kuvvetler değiştiği için rampadan ayrılma anları farklıdır. Karşılaştırma her kayıtta rampadan sonraki ilk yüksüz adımdır. Ani yukarı sıkışmalar lastik esnemesi olmadan küreyle çözülüyor. Ortalama veya en büyük açılma değerinden genel bir konfor sonucu çıkarılamaz.

164 ardışık adımda dört lastiğin tamamı havada. İlk tekerin yük almasıyla sağ arkanın yük alması arasında üç adım var. Gidiş boyunca amortisör bağlantıları arasındaki mesafe 610–928 mm. Bu değer piston stroku değildir. İki uçtan bağımsız hesaplanan uzaklıkla kayıttaki uzunluk farkı tam milimetreye yuvarlama sonrası 1 mm altında. Yük varken küre merkezinin temas noktası ve normalden hesaplanan konumla farkı 0,01 mm altında. Bu son kontrol fizik modelinin kendi tutarlılığını sınar. Lastik dişlerini veya esnemeyi ölçmez.

## Parçalar ve açıklıklar

<!-- inventory -->

| [Kaynak geometri](models.json) | Kora 4×4 | Vela GT |
|---|---:|---:|
| Araç başına model dosyası | 16 | 8 |
| Model örneği | 54 | 16 |
| İki noktaya bağlanan parça | 40 | 4 |
| Kurulu araçta üçgen | 694.250 | 450.569 |
| Tekil dosyaların toplamı | 16.168.280 bayt | 10.988.652 bayt |
| Taranan teker durumu | 560 | 256 |
| Nominal direksiyon sınırı | ±39° | ±35° |
| Düşey hareket aralığı | −264 … +189 mm | −118 … +58 mm |

İki araç yarım aks modelini paylaşır. Toplam 23 farklı araç dosyası var. Üçgen sayısı tekerlerin ve kolların tekrarını içerir. Bir kameranın kare başına çizdiği üçgen sayısı ayrıca ölçülmelidir.

[Pist, çarpışma sahnesi ve araçlardaki 50 GLB](inspection.json) toplam 61.668.052 bayt. Khronos glTF Validator 2.0.0-dev.3.10 hata, uyarı, bilgi veya ipucu üretmedi. Luma tüm dosyaları kabul etti. [Ek denetim](../../scripts/vehicles/inspect.mjs) 87 normal haritalı bölümde 244.272 teğet çerçevesini ve kalınlık kullanan camın malzemesini sınadı.

<!-- /inventory -->

[Blender taraması](../../roadmap/VEHICLES.md#tekerlek-ile-model-arasındaki-bağlantı) seçilen örneklerde istenmeyen kesişme bulmadı. Kora amortisörünün uçları arasında 581–1087 mm ölçüldü. Montaj yüzeyleri, ortak mafsallar ve milin kendi kovanının içine girmesi beklenen temaslar. Taramalar sürekli hareket boyunca açıklık garantisi vermez.

[Parça denetimi](../impact/README.md#parçalara-ayrılan-modelin-görünümü) bölünmüş gövdeyi kaynak modelle aynı açılarda karşılaştırır.

## Sürüş deneyleri

[32 koşu ve girdi özetleri](physics.json) · [Deney düzeni](../../scripts/vehicles/physics.mjs) · [Fizik](../../src/physics/vehicle.rs)

Her araca 16 senaryo uygulandı. Rapier f64 adımı 1/120 saniye, kayıt örneklemesi 30 Hz. Aynı girdiler yerel Rust ve Node üzerinde WASM için 30, 60 ve 120 Hz güncellemede tekrarlandı. Bir geçişte 10.590 örnek karşılaştırıldı. Bu verilerde güncelleme sıklıkları aynı izleri üretti. İki hedef arasındaki en büyük konum ve hız farkı 0 m ve 0 m/s. Başka donanım, derleme veya ağ oturumunda aynı sonucu garanti etmez.

| Benzetim | Vela GT | Kora 4×4 |
|---|---:|---:|
| 0–100 km/sa | 4,367 sn | 7,200 sn |
| 80 km/sa civarından duruş, kuru | 23,828 m | 28,969 m |
| Aynı fren, düşük tutuş | 55,216 m | 63,489 m |
| Kuru, küre yerine ışın | 23,846 m | 29,061 m |
| Tek teker tümseğinde sol ön sıkışma | 58,000 mm | 47,818 mm |
| Aynı aralıkta sağ ön sıkışma | −5,894 mm | −15,025 mm |
| Gövdenin yükselmesi | 27,811 mm | 22,089 mm |
| Ardışık tümseklerde hareket aralığı | 79,601 mm | 223,885 mm |
| Rampa ve inişte hareket aralığı | 134,552 mm | 330,856 mm |
| Rampada dört tekerin boşta kaldığı kesintisiz süre | 1,200 sn | 1,367 sn |
| Dönüş açısı, normal / el freni | 44,03° / 75,72° | 36,32° / 45,95° |
| Açık / sınırlı / kilitli diferansiyelde ilerleme | 3,05 / 6,78 / 11,06 m | 3,14 / 5,30 / 9,64 m |
| Otomatik turda en büyük çizgi hatası | 0,55 m | 0,95 m |

- Duruş, 80 km/sa eşiğinden sonraki ilk örnekten hız 0,04 m/s altına düşene kadar ölçüldü. Başlangıç 80,07–80,34 km/sa, tutuş değerleri 1 ve 0,41. Her iki otomobilde ABS devreye girdi.
- Dönüşe 60 km/sa civarında girildi. 37 örnek yarım direksiyon, ikinci koşuda son 22 örnek el freni kullanıldı. Diferansiyelde 68 örnek boyunca gaz %80, çekiş kontrolü kapalı, solda tutuş 0,11 ve sağda 1. Kilitli tekerlerle araç daha çok ilerledi ve daha çok yana kaydı.
- 12° eğimde frenli duruş ile buzda kayma, duvar çarpışması, geri vites ve çakıl içeren tam tur da sınandı. Havadaki örneklerde lastik yükü ve iki yöndeki temas kuvvetleri sıfırdı.

## Oyun, tanı ve paketler

<!-- delivery -->

| Deney | TypeScript | Rust |
|---|---|---|
| Mac ve web | [Paket raporu](ts-package.json) | [Paket raporu](rust-package.json) |
| Metal, 820 kontrollü güncelleme | [Sürüş](ts-metal.json) · [Vela](ts-metal-coupe.png) · [Kora](ts-metal-jump.png) | [Sürüş](rust-metal.json) · [Vela](rust-metal-coupe.png) · [Kora](rust-metal-jump.png) |
| Chrome 159, 960 × 600 | [1.129 kare](ts-web.json) · [Teker](ts-web-wheel.png) · [Uçuş](ts-web-jump.png) | [925 kare](rust-web.json) · [Teker](rust-web-wheel.png) · [Uçuş](rust-web-jump.png) |
| Elle vites değiştirme | [Sıra](ts-manual.json) · [Geri](ts-manual-reverse.png) | [Sıra](rust-manual.json) · [İkinci](rust-manual-second.png) |

Paketlerdeki ana belge 300 düğüm ve 151.424 bayt içeriyor. Ayrı [çarpışma sahnesi](../impact/README.md) ve 56 varlık dâhil her dilde 63 kaynak dosyası karşılaştırıldı. [AI02](ts-package.json) iki hedefte 23 araç dosyası ve 70 araç parçası buldu.

**Sabit girişle Metal.** [Yerel deney](../../examples/vehicle_check.rs) JavaScriptCore oyunuyla Rust sürümünü ayrı çalıştırır. 28 konum örneğinin en büyük farkı 0 m. Vela 111,31, Kora 102,83 km/sa hız gördü. Kora 1,37 sn havada kaldı.

<!-- /delivery -->

İki Mac uygulamasında yerel imza ve 24 karelik açılış denendi. Developer ID ve noter onayı yok. Kayıt dışı taslak, geliştirme kodu, MCP ve tanı araçları dağıtıma girmedi.

**Etkileşimli WebGPU.** [Tarayıcı deneyi](../../scripts/vehicles/browser.mjs) dağıtım oyuncusuna klavye ve tıklama gönderir. Sürüş, ABS, araç değişimi, beş kamera, sağ şerit, iniş, fren ve sıfırlama çalıştı. [Manuel deney](../../scripts/vehicles/manual.mjs) otomatik vitesi kapatıp 1 → 2 → 1 → N → R → 1 geçişini iki dilde de sınadı. Tarayıcı zamanlaması değişkendir.

**Tanı.** TS için [Metal](ai02-metal.png) ve [WebGPU](ai02-web.png) kareleri kaydedildi. [MCP](mcp.json) her iki hedefte 300 düğüm ve dört tekeri de temas eden iki aracı okudu. Salt okunur erişim korunuyor. Rust tanısı derleme düzeyinde.

## Ses ve lambalar

**R05.** [Pist filminde](circuit.mp4) 0–9. saniyelerde Vela'nın hızlanmasını ve frenini, 10. saniyeden sonra Kora'nın motorunu dinle. [Kira kaydında](audio.json) tümseklerde sekiz ayrı darbe var. Araç 589. karede havalanıyor. Sonraki darbe 630. karede, yani inişte. Film numaraları on hazırlık karesi çıkarıldıktan sonra sıfırdan başlıyor. Bu sesler [motor devri, yük, kayma ve süspansiyon](../../roadmap/VEHICLES.md#r05--devir-ve-tutuşa-bağlı-araç-sesi) ile sürülüyor. Kaynaklar [sentezlenmiş döngüler ve darbe](../../scripts/vehicles/audio.mjs).

<!-- mix -->

| 48 kHz stereo | TypeScript | Rust |
|---|---:|---:|
| [Çevrimdışı karışım](../../scripts/vehicles/mix.mjs), tepe | 0,644932 | 0,644932 |
| Aynı 810 karede ortalama güç, dBFS | −20,92 | −20,92 |
| Web Audio, stereo farkı olan blok / tüm bloklar | [684 / 686](ts-web.json) | [767 / 769](rust-web.json) |
| Web Audio, tepe | 0,6452 | 0,6179 |

Sabit girdide sol ve sağ kanalların TS ve Rust arasındaki RMS farkı 5,37 × 10⁻⁹.

<!-- /mix -->

Tarayıcı ilk etkileşimden sonra altı kaynağı kullandı. Blok sayısı, içerik ve tepe değerleri gerçek zamanlı sürüşle değişir. Donanım çıkışı veya kulaklık gecikmesi ölçülmedi.

**R06.** Aynı modelin iki örneğinden yalnız soldaki araca komut verildi. Soldaki ve sağdaki sayılar, ilk duruma göre değişen piksel sayısı. [Renk eşikleri](../../scripts/vehicles/lamps.mjs) araçların bulunduğu 225–600. satırlara uygulanıyor. Yerdeki yansımalar ayrı. Ortam, yansıma ve bir önceki kare küçük farklar bırakabiliyor.

<!-- lamps -->

| İki örnek | Fren, kırmızı | Geri vites, beyaz | İkisi birlikte | Sıfırlama |
|---|---:|---:|---|---|
| [Vela · Metal](coupe-lamps.json) | [14.979 / 130](coupe-lamps-brake.png) | [261 / 0](coupe-lamps-reverse.png) | [Fren + geri](coupe-lamps-both.png) | [D1](coupe-lamps-reset.png) |
| [Vela · WebGPU](coupe-web-lamps.json) | [15.231 / 106](coupe-web-lamps-brake.png) | [267 / 1](coupe-web-lamps-reverse.png) | [Fren + geri](coupe-web-lamps-both.png) | [D1](coupe-web-lamps-reset.png) |
| [Kora · Metal](kora-lamps.json) | [5.764 / 69](kora-lamps-brake.png) | [286 / 0](kora-lamps-reverse.png) | [Fren + geri](kora-lamps-both.png) | [D1](kora-lamps-reset.png) |
| [Kora · WebGPU](kora-web-lamps.json) | [5.912 / 61](kora-web-lamps-brake.png) | [294 / 0](kora-web-lamps-reverse.png) | [Fren + geri](kora-web-lamps-both.png) | [D1](kora-web-lamps-reset.png) |

<!-- /lamps -->

Malzeme emisyonu araç örneğine bağlı. Freni bırakmak geri vites lambasını söndürmez. Sağdaki araç geri vitese geçmedi. Sıfırlama iki komutu da bıraktı. Arka lambalara ayrı bir ışık konisi eklenmedi. [Regent deneyi](regent/README.md#ön-cam-ve-arka-lambalar) üçüncü bir modelde ve üçüncü stopta aynı bağlantıyı kullanıyor.

## Canlı ölçüm

[Canlı deney](../../scripts/vehicles/live.mjs) 1440 × 900 TS oyuncusunda Kora'yı takip kamerasından izler. Başlangıç çizgisiyle 184 m eşiğini geçen ilk güncellemeler arasını ölçer. Tekerlerin havalanıp tekrar yere değmesi gerekir. Fren ve son duruş süre hesabına girmez. Panel, kare üretimi ve ekran okuması kapalıdır. Her satırda iki koşu var. Tabloda **saniyedeki oyun güncellemesi** ve parantez içinde **95. yüzdelik aralık**, ms cinsinden verildi.

| Aynı pist bölümü | Apple M3 Pro · Metal | Chrome 159 · WebGPU | Ham aralıklar |
|---|---:|---:|---|
| İlk süspansiyon | 42,03 (74,39) · 44,82 (66,75) | 32,43 (77,4) · 39,29 (70,3) | [1](before-live-1.json) · [2](before-live-2.json) |
| Dikey hareket düzeltmesi | 32,34 (82,67) · 49,65 (49,84) | 35,46 (68,7) · 35,60 (71,1) | [1](live-1.json) · [2](live-2.json) |
| Güncel çevre, ses ve lambalar eklenmeden önce | 30,25 (83,30) · 37,65 (74,33) | 37,84 (69,9) · 31,68 (80,4) | [1](quiet-live-1.json) · [2](quiet-live-2.json) |
| Ses ve lamba bağlantıları açık | 24,23 (83,42) · 33,48 (74,83) | 46,20 (48,6) · 40,31 (58,2) | [1](sound-live-1.json) · [2](sound-live-2.json) |

<!-- impact-live -->

| Parçalar ve hasar | Metal | WebGPU | Ham aralıklar |
|---|---:|---:|---|
| Koşu 1 | 56,45 (25,20) | 55,65 (20,70) | [Kayıt](impact-live-1.json) |
| Koşu 2 | 55,46 (25,22) | 25,93 (158,00) | [Kayıt](impact-live-2.json) |

<!-- /impact-live -->

İlk iki satırda yalnız belge özeti var. Sonraki denemelerde varlıkların özeti de saklandı. Parça ayrımı ve takip kamerası değiştiği için son iki koşu aynı sürümde kendi aralarında karşılaştırılmalı. Cihaz adaptördeydi. Diğer uygulamalar, derleyici ve termal durum sabitlenmedi. İki tekrarda bile süreler değişti. Sesin, yeni modellerin veya kameranın tek başına süreye etkisi bu ölçümden çıkarılamaz. 120 Hz fizik, saniyede 30 görüntü içeren video ve ekranın gerçek sunum sıklığı ayrı değerlerdir. M1 MacBook, sürekli 60 FPS ve eşlenmiş Chaos karşılaştırması açık.

## Tekrarlama

[Kurulum ve araç ayarlarını](../../scripts/vehicles/README.md) izleyerek `npm run test:vehicles -- --movie` çalıştır. Yeni dizindeki iki projeyi ve `proof` klasörünü incele. Canlı süre için `CALISMA` değişkenini bu dizine ayarla. Her çalışmada yeni bir çıkış yolu kullan.

```sh
LUMA_LIVE_FRAMES=1500 npm run vehicle:live -- "$CALISMA/ts" "$CALISMA/proof/impact-live-1.json"
LUMA_LIVE_FRAMES=1500 npm run vehicle:live -- "$CALISMA/ts" "$CALISMA/proof/impact-live-2.json"
node scripts/vehicles/report.mjs
node scripts/vehicles/pixels.mjs
npm run test:vehicle-gallery
```

Son üç denetim depodaki kanıtları okur. Piksel deneyi [Regent kadranını](regent/README.md#koltuğa-bağlı-kamera), ön camı ve üç modeldeki lamba değişimlerini yeniden ölçer. Özel ses tamponları, ara oyun paketleri ve kişisel proje yolları kayıtların dışında kalır.
