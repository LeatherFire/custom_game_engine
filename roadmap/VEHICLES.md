# R03 · Araçlar

28 Aralık 2026 · Kullanıcı B, P1, yol otomobili ve arazi aracı bulunan düzenlenebilir test pisti seçti. Hedef [Chaos Vehicles](https://dev.epicgames.com/documentation/unreal-engine/chaos-vehicles) seviyesinde sürüş fiziği, ayar ve hata incelemesi. Eşleştirilmiş ölçüm olmadan eşdeğerlik sonucu çıkarılamaz.

| Yaklaşım | Karar |
|---|---|
| A · Rapier’in hazır ışınlı denetleyicisi | Temel yay ve sürtünme için uygun. Hacim taraması ve birleşik kayma için çekirdeği değiştirmek gerekir. |
| **B · Rapier f64 ile özel araç kuvvetleri** | Mevcut dünyada 120 Hz sabit adım. Her tekerin teması, sıkışması, hızı ve kuvveti bağımsız. Gövdeyi aynı çözücü çarpıştırır. |
| C · Tekerler ayrı katı cisimler | Eklemlere doğrudan kuvvet etki edebilir. Daha çok kısıt ve yakınsama deneyi gerekir. |

**P1** ile UI07 belgesinde Araç bileşeni veya kodda `scene.vehicle(...)` kullanılır. `scene.load('main').vehicle('id')` kalıcı kimliği bulur. Sürüş, sıfırlama ve telemetri iki dilde aynı fizik dünyasına bağlanır. Giriş, oyun kuralı ve kamera oyuna aittir.

## Doğrulama

- [Teker ve aktarma düzeni](https://dev.epicgames.com/documentation/unreal-engine/how-to-set-up-vehicles-in-unreal-engine) için boyut, kütle merkezi, teker konumu, süspansiyon, fren, tork eğrisi, vites, diferansiyel ve yönlendirme ayarlarını fiziksel birimlerle denetle. Lastik kuvveti zemin ve düşey yüke bağlı kalsın. Havadaki araç gazla ileri itilemesin.
- [Epic’in fizik inceleme araçları](https://dev.epicgames.com/documentation/unreal-engine/vehicle-debug-commands-in-unreal-engine) gibi tek tekerin temasını, sıkışmasını, kaymasını ve kuvvetini incele. Sabit eylemlerle 30, 60 ve 120 kare/s sunumda, farklı tutuşta ve engelde ölç. Çarpışma, yeniden başlatma ve sahneden çıkarma iz bırakmasın.
- [Sürüş örnekleri](https://dev.epicgames.com/documentation/unreal-engine/vehicle-template-in-unreal-engine) gibi yol ve arazi davranışlarını aynı pistte dene. TS ve Rust, Metal ve WebGPU, editör ve bağımsız paketler ayrı kanıt gerektirir.
- [Chaos Modular Vehicles](https://dev.epicgames.com/documentation/unreal-engine/chaos-modular-vehicles-overview) ile sunulan parçalanabilirlik ve ağ benzetimi ayrı bir karşılaştırmadır. Klasik tekerlekli araç kabulü bunları doğrulamaz.

## Varlıklar

[Epic motor sözleşmesi](https://www.unrealengine.com/en-US/eula/unreal) örnekleri ayrı tanımlar. [İçerik sözleşmesindeki](https://www.unrealengine.com/en-US/eula/content) Unreal ile sınırlı içerik koşulu her dosyaya otomatik olarak genellenemez. Luma deposuna Epic kodu veya modeli alınmaz. Mevcut [Car Concept uyarlaması](../assets/car/LICENSE.md) CC BY 4.0 kaynak ve değişiklik bildirimiyle kullanılır. [Vela GT](../assets/vehicles/LICENSE.md) bu gövdeyi yeni çamurluklar, hava kanalları, kanat, egzozlar, jant, lastik, disk ve kaliperlerle kullanır. Kora 4×4 ile pistin modelleri ve yüzeyleri Luma için üretildi. Blender çalışma dosyaları yerelde yeniden üretilebilir. Oyuncular yalnız GLB ve bağlama değerlerini okur.

## Tekerlek ile model arasındaki bağlantı

Kullanıcı **B** seçti. Tek GLB içinde eklem adlarına bağlı A yaklaşımı, az dosyada kolay önizleme sağlar. B'de kol, mil, yay ve amortisörün iki bölümü ayrı modeldir. Tasarımcı bunları Blender'a dönmeden değiştirebilir. Aynı parça bir kere yüklenir. Daha fazla dosya ve ayrı çizilen nesne gerekir.

Teker, poyra ve bağlantılar aynı fizik adımının önceki ve güncel konumlarından çizilir. Jant yuvarlanır, kaliper yalnız yönlenir. Bağlantı iki ucu arasında +Y boyunca uzar veya uçlardan birine sabitlenir. Poyra ofseti gerekiyorsa direksiyonla döner. [Dört tekerdeki yerleşim](../scripts/vehicles/kora.json) ile [düzenleme adımlarını](../scripts/vehicles/README.md) birlikte kullan.

- Tekerlerin sayısı, çapı, direksiyon sınırı, sıkışma, açılma veya bağlantı noktaları değişince Blender içindeki taramayı yeniden çalıştır. Kora'da 560, Vela'da 256 örnek konum kullanılır. Raporlar [Kora](../scripts/vehicles/kora-source.json) ve [Vela](../scripts/vehicles/vela-source.json) dosyalarındadır.
- Tarama, yuvarlatılmış lastik zarfı ve üçgenlerin kesişimini arar. Kora'da karşılıklı hareket eden bağlantıları, taşıyıcıyı ve amortisörün çevresini de inceler. Birbirine oturan yataklar, ortak mafsallar, yayı taşıyan parçalar ve üst mafsalın montaj yuvası bu teste dahil edilmez. Çarpışmasız örnekler bütün ara konumlar için bir ispat değildir.
- Araç kuvveti, lastik ve süspansiyon modelinden gelir. Görsel bağlantılar ek kütle veya kısıt üretmez. Hasar, kopma, şasi burulması veya bağımsız kol ataleti için eklemli fizik ayrıca değerlendirilir.

### Yerden ayrılma

İlk taramada zemin görülmeyince teker alt sınıra geçiyordu. Hızlı bir düşüşte zemin görünse bile yay ona yetişemeyebilir. [Dikey çözüm](../src/physics/vehicle/suspension.rs) tekerin önceki hızını korur, serbest hareketi hesaplar ve zeminin izin verdiği konuma sınırlar. Sıkışma ve açılma farklı hızlarda sönümlenir. Yük pozitife dönene kadar çekiş ve temas bildirimi sıfırdır. 85 mm'lik boşluk ve başlangıç durumuna dönme her iki taramada da sınanır. [Kora kaydı](../output/vehicles/travel.json) görüntünün her karesinde aynı adımdaki temasları, sağ arka tekerin yükünü ve bağlantılar arasındaki mesafeyi verir.

## Sonuç ve açık kararlar

[R03 ölçümleri](../output/vehicles/README.md) konfigürasyonu, sürüşü ve model yerleşimini ayrı değerlendirir. İki projenin ana pisti 300 düğümlüdür. [R08](../output/impact/README.md) ile ayrılabilir gövde modelleri ve ikinci bir çarpışma sahnesi geldi. [Varlık sayımı](../output/vehicles/inspection.json) iki sahnenin kullandığı tekil dosyaları içerir. İki araç için 32 koşu, 10.590 örnek ve 30/60/120 Hz güncelleme denendi. [Stüdyo](../output/vehicles/index.html) görsellerinin motor içindeki karşılığı seçili aracın kendi bileşenini kullanan geçici bir proje belgesidir. Projede kaydedilmiş pistin ışıklarını değiştirmez.

### R04 · Eşlenmiş araç karşılaştırması

Kullanıcı UE5 karşılaştırmasını tekrar açtığında, R03 için eşlenmiş araç deneyi yap. Boyut, kütle, ağırlık merkezi, yük, tork eğrisi, vites, lastik yarıçapı, zemin, zaman adımı ve sürüş girdilerini kaydet. Deneyi iki motorun ortak veriyle kurulabilen alt kümesinde çalıştır. Direksiyon, fren mesafesi, teker yükü, kayma, yere oturma ve iki hedefte süreleri ayrı karşılaştır. Otomobilin yüzey kalitesini aynı odak ve ışıkta yakın çekimlerle değerlendir. R03'teki özgün modeller, iki oyun dili ve açık dağıtım koşulları korunur. Epic örneğinin dosyaları depoya konmaz. Yeni veri olmadan bu deney bekler.

### R05 · Devir ve tutuşa bağlı araç sesi

**A onaylandı.** `audio` araç bileşeninin içindedir. Rölanti ve yük döngülerini krank devri sürer. Lastik kaymasında gerçek yük ve tutuş, darbede ani sıkışma ve yeniden temas kullanılır. Havadaki teker yeni kayma veya darbe üretmez. B, genel bir ses denetleyicisini oyuna açacaktı. C yalnız sessiz araçları koruyacaktı. A ile eski araçlarda `audio` bulunmayabilir. S01 kanallarını, S02 duraklatma ve cihaz yaşam döngüsünü kullanır.

[İki dilde örnek](../scripts/vehicles/README.md#ses-ve-lambalar) ve [karışım deneyi](../scripts/vehicles/mix.mjs) aynı devir aralığını, ses katmanlarını ve tek araçtan duyulan değişimi inceler. 48 kHz çevrimdışı karışımı, Chrome çıkış tamponlarını ve canlı süreyi ayrı raporla. Kaynaklar özgün [ses üreticisinden](../scripts/vehicles/audio.mjs) gelir. Fiziksel motor veya kabin kaydı kullanılmaz.

### R06 · Fren ve geri vites lambaları

**A onaylandı.** `lamps` ile ışık veren glTF malzeme adlarını şasi ve paneller üzerinde eşle. On ve off çarpanları yalnız kendi araç örneklerine aittir. Ayak freni ve takılı geri vites ayrı okunur. B seçeneğindeki sabit davranış bağlantı vermeyen projelerde sürer. Yeni GI, gölge veya ışık türü eklenmez.

[Metal](../examples/support/lamps.rs) ve [WebGPU](../scripts/vehicles/lamps.mjs) deneyi aynı gövdeyi iki kez kurar. Soldaki sürücüye fren, geri, ikisi ve sıfırlama uygula. Sağdaki sürücünün vitese ve lamba değişimine katılmadığını denetle. Görüntünün altındaki zemin değişimini gövde ölçümünden ayır. Kırmızı veya beyaz piksel sayısı ışık şiddeti birimi değildir.

### R07 · Regent LX 2001

**Açılır parçalar A, göstergeler A ve şasiye bağlı kamera A onaylandı.** [Üçüncü araç](../scripts/vehicles/sedan/README.md) ayrı bir TS veya Rust şablonudur. Rapier ve D1 belge biçimi diğer araçlarla ortaktır. Regent, kullanıcının tercihiyle sissiz [damalı sürüş alanında](../output/vehicles/index.html#regent-grid) açılır. Düz alanda bir zemin, bir araç, kamera ve güneş bulunur. Rampa ve tur sınamalarında deneme aracı ayrı bir pist belgesine yerleştirilir. Bu pist Regent paketine girmez. İstenen tam boy, gümüş renkli sedan on bir görseldeki oran ve ayrıntılardan özgün olarak modellendi. İki farklı ön ızgara değiştirilebilir. Referanslardaki ölçüler verilmediği için açıklıklar ve sürüş değerleri bu model için seçildi.

| Seçim | Davranış | Sınır |
| --- | --- | --- |
| `panels` ve `panel(id, açıklık)` | Dört kapı, kaput ve bagaj kapağı aynı şasinin yerel eksenlerine göre hareket eder. Sabit parçalar da tanımlanabilir. | Her hareketli panel ayrı bir GLB kullanır. Kapı kilidi ve ayrı panel çarpıştırıcısı yoktur. Hasar ve kopma R08 ile isteğe bağlıdır. |
| `instruments` | Direksiyon simidi, hız ibresi ve R/N/D işareti aynı aracın çözülen adımlarını gösterir. | Kadrandaki diğer işaretler ve düğmeler görsel ayrıntıdır. |
| Kamera A | `scene.camera` içindeki `vehicle` ve Rust `vehicle_camera`, göz ve hedefi şasiye göre yerleştirir. Direksiyon, kaput ve teker yakın çekimleri aynı ara konumu kullanır. Duraklatırken bakışı değiştirirsen sürüşe döndüğünde önceki bağlantı geri gelir. | Bu bağlantı süspansiyon yumuşatma veya kamera çarpışma sistemi eklemez. Dünya kamerası önceki davranışını korur. |
| Stüdyo | Tam gövde, kesit ve çıplak şasi aynı araçtan geçici olarak hazırlanır. Kontroller ve kamera açıları editöre aittir. | Eksik gövdelerde lamba bağlantıları devre dışı kalır. Şasi görünümü yeni bir fizik profili oluşturmaz. |

Kamera karşılaştırmasında [önceki tahmin](../scripts/vehicles/predict.mjs) ayrı bir WebGPU kopyasında çalışır. [Sürücü koltuğundan](../output/vehicles/index.html#regent-seat) aynı zaman aralıklarında hızlanma ve freni izleyebilirsin. Amblemin görüntüde kayması, Metal'de koltuğun gerçek şasiye göre konumu ve canlı güncelleme süresi ayrı ölçümlerdir.

Yalnız sabit bir model gösteren alternatif, sürüşten gelen durumu ve kısmi açılmayı iki dilde sınamaya yetmezdi. Kalıcı belgeye yazılanlar parça tanımlarıdır. Kullanıcının açtığı kapının o anki açısı çalışma zamanında kalır. WebGPU ve Metal'de aynı GLB'ler kullanılır. [Kaynak ve lisanslar](../assets/vehicles/LICENSE.md) · [Doğrulama](../output/vehicles/regent/README.md) · [Görüntüler](../output/vehicles/index.html#regent)

### H15 · Sabit ufuk, tutuş ve kare süreleri

**Kamera A ve düzenlemede bekleme A onaylandı.** TS `scene.camera({vehicle: car, horizon: true, position, target})`, Rust `Commands::vehicle_camera_horizon` dış çekimin gözünü ve hedefini çizilen pozun yatay doğrultusuna taşır. Mevcut `vehicle_camera` ve `horizon` alanı verilmeyen kameralar şasiyle birlikte eğilir. Kabin, kaput ve tekerlek için bu yolu koru. Dış çekimde eski hız tahminini kullanma. [Sürüş ve zamanlama](../output/handling/README.md) düz alanı, iki hedefte tam gaz ve tam yönü, hareketli gölgeyi, fren lambası ile arka boyayı ayrı inceler.

Faredeki sıçramanın nedeni önizlemenin ham piksel farkını açı sanmasıydı. Takip, kabin ve stüdyo aynı [dönüşümü](../src/editor/level/vehicle/look.rs) kullanır. Fiziksel 10 piksel yaklaşık 1,79° döndürür. Aynı 240 pikseli farklı karelerde gönder, panel sınırından geç, fareyi bırakıp başka konumdan geri dön. Kayıt, son çizilen bakış doğrultusunu öncekiyle karşılaştırır. Eskiden doğrudan açı veren doğrulama rotaları artık fare hareketi birimini kullanır. [Uzun kareleri tekrar oynatırken](../output/handling/README.md#tam-dönüşte-uzun-kareler) W+A ve W+D basılıyken de bakışı çizilen aracın yönüne göre ölç. 353° dönüşte gövde geriye gitmedi. İki kare arasında 70 cm’ye varan ilerleme, sunum aralıklarının hâlâ önemli olduğunu gösteriyor.

Güç altındaki lastikte çekiş denetimi sürücünün direksiyon girdisini korur ve kalan yanal tutuşa göre iletilen torku sınırlar. Sunumdaki küçük oynamalar için [son çizilen poz](../src/physics/vehicle.rs) esastır. Stüdyonun bekleyen aracı geçici dünyasında dengelenir. Sahneyi, oyuncuyu veya fizik saatini yavaşlatma. Düzenlemede 64 karenin ardından görüntüyü koru. Örnekleri tekrarlayıp sayaçta hız olarak gösterme. Oynat, hareketli stüdyo, ölçüm ve kullanıcı tercihiyle sürekli çizim ayrı kalır.

Kamerayı araçtan bağımsız sıfırlamak için üst çubuğu kullan. Tuşlar oynatmada projeye aittir. Kamera sıfırlaması, panel üstünde tıklama ve pencere alanı değişimi gazı bırakmamalı. Duraklatma, oyun veya odak değişimi tuşları temizler. [Metal’de uzun kayıt](../output/handling/README.md#uzun-hareketsiz-çekim) yüzey bekleme süresini, GPU damgalarını ve diğer işlemlerin toplamını ayrı tutar.

### UI10 · Editörde eklenen engel

Regent LX, Kora ve Vela aynı D1 nesneleriyle etkileşir. Yeni küp ve küre fizik dünyasında sabit başlar. Önceki belgelerdeki bir küpten geçiliyorsa **Ayrıntılar → Çarpışma → Sabit** seçip kaydet. [Karşılaştırma](../output/assembly/README.md) Regent LX ile aynı bir metrelik küpte yalnız `body` alanını değiştirir. R08 hasar ayarları bir nesneye çarpışma eklemez.

### H16 · Uzun sürüşlerde kesintisiz sunum

Kullanıcı 29 Aralık’ta bu çalışmayı sonraya bıraktı. Öncelik native editörde sahne kurma ve düzenleme.

H15’te **Beklemede** hareketsiz düzenlemeyi çözdü. Sürekli çizimde ve araç sürerken yüzey beklemek bazen tek başına 33,33 ms’yi geçti. **Performans → Grafiği tut** ile P95, en uzun aralık ve bekleme payı incelenebilir. En uzun sütunu kendiliğinden seçer. Kayıt tutulurken canlı FPS ve simülasyon sürer.

[İki ve üç Metal yüzeyi](../output/handling/README.md#iki-veya-üç-metal-yüzeyi) Regent ve Sürüş Pisti’nde iki farklı sırayla sınandı. İki yüzey Regent’te gaz verirken iki seferde de daha yavaştı. Pistte uzun sunum boşlukları her iki ayarla tekrarlandı. Üç yüzey korundu. Kullanıcı H16’yı açtı. [İkinci deney](../output/handling/h16/continuous/README.md) boş yansıma yüzleri, saydam yüzeyler ve hasarsız geometri üzerindeki değişiklikleri karşılaştırır. [Yeni karşılaştırma](../output/handling/h16/README.md) yüzey beklemesini, girişi, GPU zamanını, gövdenin ekrandaki ilerleyişini ve gerçek sunumu eşliyor. Uzun beklemeler tekrar görülmeden 30 FPS sorununun çözüldüğünü kabul etme. Üç yüzeyi, görüntü kalitesini ve MetalFX kapalıyken tek gerçek güncellemeyi koru.

**H16-B onaylandı.** Sekiz sürüşte 33,33 ms üzerindeki aralıkların en uzunu 95,83 ms. Kullanıcı Mac’te doğrudan CAMetalDisplayLink üzerinden ayrı bir sunum deneyi seçti. [Altı sürüş ve 16 MetalFX denemesi](../output/handling/h16/link/README.md) üç yüzeyle ve aynı kaliteyle iki yöntemi sınadı. Yeni yolda GPU kuyruğunu iki kareyle sınırlamak gecikmeyi azalttı. Girişten ekrana P95 yine mevcut yola göre 7,14–8,37 ms uzadı. Uzun takılma kontrol sürümünde de tekrarlanmadığından H16 açık. Mevcut yüzey yolunu yalnız yenileme sinyaliyle uyandıran A seçeneği yedekte. Varsayılan yol ve WebGPU deneyden ayrı kalır.

### R08 · Çarpışma hasarı

**A onaylandı.** [Araç ayarı](../src/vehicle/damage.rs), [120 Hz temas çözümü](../src/physics/vehicle/damage.rs), [duman, kıvılcım ve alev](../src/shaders/impact.wgsl) ile [deney](../output/impact/README.md) üç aracı kapsar. Yeni bir kırılma çözücüsü yerine var olan Rapier temas darbelerini ve model bağlarını kullanıyoruz. Bu yol küçük çarpıştırıcı bütçesiyle parça kaybını, sürüş ve ses değişimini sağlar. R08’de sacın sürekli ezilmesi, lastik delinmesi veya fiziksel yanma hesabı yoktu. R09 yerel ezik ve R11 teker hasarı ekledi.

- `vehicle.damage` isteğe bağlı. Olmadığında eski aracın davranışı ve durum paketi korunur. `thresholdMps` varsayılan 3,5 ve `destroyMps` 23 m/s. Kora’nın üst eşiği 26 m/s. Ölçü şasinin bir adımındaki normal darbe toplamının kütleye oranıdır. Nokta, temasların darbe ağırlıklı merkezi, yön ise şasinin yerel ekseninde baskın normaldir. Eşiklerin arasındaki pay hasara eklenir ve toplam 1’de doyar. Aynı çarpışmanın hemen ardındaki 0,14 saniye yeniden sayılmaz.
- `smokeAt` 0,32, `detachAt` 0,40 ve `disableAt` 0,78. `origin` duman ve alev konumudur. `explode` tam kayıpta tek patlamayı, `wheels` tekerlek kopmasını ve R11’deki teker hasarını açar. Kopan teker lastik kuvveti üretemez. `damage.panels` içindeki her kimlik var olan bir panele, `center` ve `size` kapalı şaside metre cinsinden merkez ve tam boyuta karşılık gelir. Bağlantı yoksa panel kopmaz.
- Hasar eşiğinde temas tarafındaki en yakın parça, patlamada en fazla dört parça ayrılabilir. Araç başına altı serbest gövde, 96 parçacık ve toplam 768 çizilen parçacık sınırı vardır. Ayrılan parça dünya ile çarpışır. Şasinin ana çarpıştırıcısı biçim değiştirmez. `reset` ve sahneyi kaldırma parçaları temizler.
- TS `car.damage` veya `car.telemetry?.damage` ile ve Rust `world.vehicle(car)` içindeki `damage` ile hasar oranı, bölgesi, son darbe, kopan teker ve paneller ile motor durumunu oku. [D1 örneğinde](../scripts/vehicles/impact.mjs) engeller normal sabit kutulardır. `main` pist veya düz alan, `impact` ayrı ve düzenlenebilir test sahnesidir. Örneğin adına veya süresine bağlı efekt yoktur.

### R09 · Ezikler ve enkaz teması

Kullanıcı hafif, görünür hasar ve kopan parçalarda temas istedi. UI17 sonraya kaldı. R08’in isteğe bağlı `vehicle.damage` ayarı, eşikleri, panel ölçüleri ve telemetrisi yeterli. Sahneye veya oyun koduna yeni alan eklemek gerekmez. Önceden yalnız dünyaya çarpan enkaz artık kendi aracına, diğer şasilere ve başka kopan parçalara da çarpar.

- [Yüzey](../src/shaders/dents.wgsl) şasinin darbe noktasında içeri çöker. Kopan panel en ince ekseninde ayrıca katlanır. Jant ve lastik izi kopma anındaki dönüşe göre hesaplanır. İzin merkezi parça uzayındadır. Kamera ve dünya başlangıcı değişse de aynı yerde kalır. Şiddet etki alanını ve derinliğini belirler. Renk, pürüzlülük, vernik ve metal görünümü de değişir. Camda pürüz ve sürtünme izi oluşabilir.
- Yerel çizim tekniği ortak GLB’yi, sağlam örneği ve çarpışma şeklini değiştirmez. İlk sürümde parça başına iki iz vardı. R13 bu sınırı 12’ye yükseltti. Aynı yönde 10 cm’den yakın darbeler birikir. Ayrılan parçalar sonraki şasi darbelerini devralmaz. **Sıfırla** izleri ve serbest parçaları kaldırır.
- [Temas](../src/physics/vehicle/damage.rs) için mevcut yuvarlatılmış kutu ve silindirler kullanılır. Süspansiyon enkazı yol olarak algılamaz. Hareketli tekerin yoluna giren alçak enkaz kısa bir taramayla itilir. Enkazın geri çarpması aynı kazayı yeniden hasar sayacına eklemez.
- Tamponla birleşen derin bir kapak aşağı sıkışıp arabayı kaldırabilir. Başlangıçta şasiye bu şekilde gömülen geniş kapak yukarı çıkar. Yalnızca sahibiyle temas ilk ayrışmada, en geç saniyenin üçte birinde tekrar açılır. Sabit engel ve diğer araçlarla temas kesilmez. Deneyde Vela’nın şasi yüksekliğini iki darbe düzeyinde de izledik.
- Modelin her üçgenine temas veya sac malzemesinin fiziksel hesabı yapılmaz. Düşük ayrıntılı bir ağda eğilecek köşe sayısı azdır. Çıkıntılar, katlanan kenarlar ve çöken bölgeler sabit biçimli çarpıştırıcıyla tam örtüşmeyebilir. Görsel izler araç durumuyla yaşar, kaynak modele yazılmaz.

[Karşılaştırma ve tekrar](../output/impact/dents/README.md) · [Temas sınamaları](../src/physics/vehicle/tests/debris.rs)

### R10 · Kırılan camlar, hasarlı farlar ve gevşeyen tamponlar

Kullanıcı R09 sonrası üç yüzeyin darbe yönüne göre tepki vermesini istedi. Mevcut `vehicle.damage` ve aynı iki darbe izi yeterli. Şablonlarda ve kişisel projelerde TS veya Rust çağrılarını değiştirmeye gerek yok. Sıfırlama eski durumu geri getirir.

| Parça | Modelde yapılacak iş | Darbede görülen |
|---|---|---|
| Cam | Geçirgen veya `alphaMode: BLEND` malzemeye `Luma.Window` adını ver. | Küçük çatlaklar, artan şiddetle büyüyen kırık kenarı ve ortada açıklık. İç ve dış görünüm aynı izi kullanır. |
| Far | Mercek, yansıtıcı ve yayıcı optik yüzeyler için `Luma.Lamp` kullan. | Darbe alan yüzeyin ışığı azalır ve mercekte kırıklar belirir. İki taraf aynı malzemeyi paylaşabilir. |
| Tampon | Araç burnu ve arkasının alt kenarında kıvrılmaya yetecek ara köşeler bırak. | Önden ve arkadan geniş darbelerde alt kısım dışa ve aşağı esner. Kısa bir salınımdan sonra sarkık kalır. |

[Ad eşleştirmesi](../src/mesh/vehicle_surface.rs) harf büyüklüğünü ve Blender’ın üç haneli sayısal son ekini yok sayar. `glass`, `windshield`, `lens` ve `headlight` gibi mevcut adlar tanınır. `led` ve `reverse` gibi kısa adlar ışık yayan malzemelerle sınırlıdır. Aynayı, torpido ışığını ve boyayı ayrı tut. Ayrı sahne ışıklarının şiddeti değişmez.

Tampon maskesi, +Y yukarı ve −Z ileri olan araç düzeninde darbe çevresindeki alt şeridi tahmin eder. Uçtaki plaka ve ızgara da eğilebilir. Özel oranlı bir modelde camın konumunu ve alt uçtaki kıvrımları iki yönden incele. Cam parçaları ve tampon için ek çarpıştırıcı yok. Önceki kopan parçalar R09 temasını korur.

[Metal ve WebGPU karşılaştırması](../output/impact/fracture/README.md) · [İşleyiş](../ARCHITECTURE.md#r10--cam-far-ve-tampon)

### R11 · Lastik, jant ve rot

Kullanıcı lastiğin patlamasını, jantın hasar almasını ve darbenin direksiyon geometrisini bozmasını istedi. A kararıyla sürücü, editör ve oyun aynı teker sonuçlarını okur. Mevcut R08 `vehicle.damage` bileşeninde `wheels` varsayılan olarak açık. Bu alanı kapatmak lastik, jant, rot hasarını ve teker kopmasını birlikte kapatır. Hasarı olmayan araçlar sağlam değerleri verir.

| TS · `car.wheels[i]` | Rust · `world.vehicle(car)?.wheels[i]` | Anlamı |
|---|---|---|
| `pressure` | `pressure` | Kalan basınç oranı. 1 sağlam, 0 patlak. |
| `rimDamage` | `rim_damage` | 0 ile 1 arasında kalıcı jant hasarı. |
| `toeOffset` | `toe_offset` | Tekerin radyan cinsinden işaretli açı sapması. Pozitif değer sağa çevirir. `steer` bu açıyı içerir. |

Örnek olarak son fizik adımını aldıktan sonra takılı bir tekerin tamamen indiğini kontrol edin. İlk güncellemede telemetri henüz gelmemiş olabilir.

```ts
const flat = car.wheels.some((w, i) =>
  w.pressure === 0 && !car.damage?.detachedWheels.includes(i))
```

```rust
let flat = world.vehicle(car).is_some_and(|t| {
    t.wheels.iter().enumerate().any(|(i, w)| {
        w.pressure == 0.0 && !t.damage.as_ref().is_some_and(|d| d.detached_wheels.contains(&i))
    })
});
```

**Darbe ve hasar → Teker hasarı ve kopma** seçeneğini açın. Oynatırken teker seçicisinde **!** hasarı, **×** kopmayı gösterir. Kamera menüsünde **Teker** seçiliyken **Yandan** görünümüyle lastik tabanını inceleyin. Aracı sıfırlamak kaybı temizler. Şablondaki lastik basıncı gerçek bir bar veya psi değeri taşımaz. Büyük bir ön darbe iki lastiğe ulaşabilir. Yandan çarpışmada darbe konumu önemlidir. Araç zaten hasarlıyken kopma eşiğinin altındaki ikinci bir temas yalnızca etkilediği köşede teker koparabilir. Güçlü tek darbeler ve patlamalar R08 kurallarını korur.

[Metal ve WebGPU deneyi](../output/impact/wheels/README.md) · [Sürüş modeli](../ARCHITECTURE.md#r11--teker-hasarı)

### R12 · Yan sürtme ve tavan yükü

**Proje Merkezi → Hazır sahneler → Hasar Alanı → Sahneyi düzenle** yolundan bir belge seçip **Oynat** düğmesine basın. **Yeni proje → Hasar Alanı** ile kendi TS veya Rust kopyanızı oluşturabilirsiniz. Komut satırında `npm run vehicle:playground -- "../Hasar Alanı" --lang ts` kullanın. Rust için son değeri `rust` yapın.

| Deney | Regent LX | Vela GT | Kora 4×4 | Varsayılan kontrol |
|---|---|---|---|---|
| Serbest alan | `main` | `vela` | `kora` | W ile ön duvara, S ile arka duvara gidin. A/D ile yan raylara veya mavi direğe yönelin. |
| Sol ray | `left` | `vela-left` | `kora-left` | W’yi basılı tutun. |
| Sağ ray | `right` | `vela-right` | `kora-right` | W’yi basılı tutun. |
| Yandan darbe | `side` | `vela-side` | `kora-side` | Araç dururken küre rampadan iner. |
| Tavan yükü | `roof` | `vela-roof` | `kora-roof` | Blok kabinin üzerine düşer. |
| Ön cam | `glass` | `vela-glass` | `kora-glass` | Küre kabinin ön kenarına düşer. |
| Çoklu darbe | `multi` | `vela-multi` | `kora-multi` | Araç dururken sağdan ve soldan dörder yük gelir. |
| Soğutma | `mechanics` | `vela-mechanics` | `kora-mechanics` | W ile duvara çarpın. Gazı tutarak ve bırakarak iki kez deneyin. |

**Mekanik hasar** R08’in birikmiş kaybını gösterir. Sayaç %0 iken boyada çizik, kapıda göçük veya camda kırık görülebilir. **Gövde izleri** altında çizik uzunluğuna veya göçük şiddetine tıklayın. Kamera ilgili yana ya da üst yüzeye döner. Sürükleyerek çevresine bakın, tekerlekle yaklaşın. Yük görüntüyü örtüyorsa **Hareketli yükleri gizle** seçeneği inceleme sırasında dinamik nesnelerin çizimini kapatır. Fiziksel temas sürer. **Ortala** dış görünümü geri getirir. **Aracı sıfırla** yalnız aracı onarır. Düşen yükleri de başlangıca almak için **Durdur → Oynat** kullanın.

[Şablondaki](../scripts/vehicles/playground.mjs) 24 sahne düzenlenebilir. Aynı araçta rayın açısını, kürenin başlangıç yüksekliğini veya bloğun boyutunu değiştirip yeniden oynatın. **Kod → Çalıştır** varsayılan olarak Regent’in `main` sahnesini yükler. Kendi aracınızda mevcut `vehicle.damage` ayarıyla başlayın. Engellerin çarpışmasını açın, düşecek nesneleri dinamik yapın. Yüksek kabinlerde iki yandaki `damage.panels` kutularına üst çerçeveleri de katın. Cam için R10’daki malzeme rolünü koruyun. R12 mevcut oyun API’sini kullanır. R15 ile isteğe bağlı mekanik arızalar eklenir.

**Sınırlar.** Her parçada en fazla 12 iz saklanır. Editör şasi izlerini listeler. Göçük yüzdesi görsel şiddet, çizik uzunluğu şasi boyunca ölçülen yaklaşık mesafedir. İnce ayrıntılar modelin köşe sıklığına ve çarpıştırıcıya yakınlığına bağlıdır. R12’de fiziksel kabuk sabitti. R14 büyük göçüklerde sınırı daraltır. Camın kırılan bölümü ayrı parçacıklar veya çarpıştırıcılar üretmez. Darbe eşiğini aşmayan yüzey izleri motoru durdurmaz.

[Metal deneyi](../output/impact/playground/README.md) M3 Pro’da 1280 × 720 çözünürlükte üç aracın beşer yönlendirilmiş deneyini kapsar. Sol ve sağ ray geçişlerinde kaydedilen iz uzunluğu Regent’te 4,84 m, Vela’da 4,46 m, Kora’da 4,08 m oldu. [Ayrı GPU sınamasında](../src/renderer/fracture_test.rs) kapı camındaki 1.024 örneğin 531’inde açıklık oluştu, karşı kapıda hiç oluşmadı. Bu sayılar seçili temasları ve örnek noktalarını anlatır. [Teknik uygulama](../ARCHITECTURE.md#r12--yan-sürtme-ve-tavan-yükü).

### R13 · Çoklu darbe ve boya katmanları

**Yeni proje → Hasar Alanı → Sahneyi düzenle** yolunda ⌘O ile `multi` arayın. **Oynat** sonrasında gaz vermeden bekleyin. İki tarafta dörder bağımsız darbe oluşur. Bir izi tıklayıp sacın içe ve dışa katlandığı bölgeye yaklaşın. Boya kaybı mat astarı ve yansıtıcı metal tabanı ortaya çıkarır. Eski projeler otomatik değiştirilmez. Yeni deney belgeleri güncel şablondadır.

Yakın temaslar birleşir. On iki iz dolunca yeni göçük önce çizik veya zayıf izlerin yerini alabilir. Ciddi hasar kendiliğinden kaybolmaz. Ek çizim verisi yalnız ikiden fazla iz alan parçada gerekir. [Üç aracın sonuçları](../output/impact/folds/README.md). Mevcut çarpışma şekilleri ve mekanik kayıp eşikleri korunur.

### R14 · Bölgesel darbe ve kalıcı ezilme

B onaylandı. Rapier’in 120 Hz sert gövdesi korunur. Ayrı darbeler kendi temas bölgelerinde işlenir. Büyük göçükler az sayıda kalıcı kontrol noktasını içeri taşır. Çarpışma sınırı bunları izler. Sacın ince kıvrımları, boya ve cam GPU’da kalır. Her kare ağı yeniden oluşturma ve tüm aracı esnek gövde olarak çözme kapsam dışıdır.

### R15 · Mekanik arızalar

B ve oyun API’si A onaylandı. İsteğe bağlı `vehicle.damage.mechanics` sistem dayanımlarını, `damage.systems` anlık sonuçları paylaşır. Editör, TypeScript ve Rust aynı verileri kullanır. Patlama seçimi önceki ayarda kalır.

**Yeni proje → Hasar Alanı** ile 24 belge gelir. ⌘O ile `mechanics`, `vela-mechanics` veya `kora-mechanics` seç. **Oynat** ve W ile düz çarp. Gazı sabit tutma ile bırakma arasındaki farkı **Ayrıntılar → Mekanik sistemler** altında incele. R ile onar. Eski proje belgeleri kendiliğinden değişmez.

- `damage.mechanics` yoksa eski mekanik eşikler çalışır. Boş nesne sekiz dayanımı 1 ile açar. Her alan 0,1–5 arasında çarpandır. Örneğin `{ damage: { mechanics: { cooling: 0.4, brakes: 1.5 } } }` soğutmayı zayıflatır ve frenleri güçlendirir. Editörde **Darbe ve hasar → Parça arızaları → Darbe dayanımı** altında değişir.
- TypeScript için `car.damage?.systems?.temperatureC`, Rust için `telemetry.damage.as_ref()?.systems.as_ref()?.temperature_c` kullan. `power` kalan motor gücü oranıdır. Diğerleri 0–1 hasar oranıdır. `cooling`, `engine`, `oil`, `transmission`, `exhaust` araç, `suspension` ve `brakes` teker, `latches` ve `hinges` panel sırasındadır. Kilit ve menteşe ortak `hinges` dayanımını kullanır. Kopma dizi indeksini değiştirmez.
- Eski D1 ve TS tanımları mekanik arızaları kapalı tutar. Rust’ta tüm alanları elle yazanlar `VehicleDamage` için `mechanics: None`, `DamageState` için `systems: None` ekleyebilir veya `..Default::default()` kullanabilir. Teker hasarı kapalıysa teker başına fren ve süspansiyon arızası da kapanır.
- 108 °C hararet uyarısıdır. 132 °C veya motorun tamamen aşınması aracı durdurur. Patlama için ayrıca `explode` ve tam gövde hasarı gerekir. [Ölçüm](../output/impact/systems/README.md) ve [teknik sınırlar](../ARCHITECTURE.md#r14--yerel-çarpışma-ve-kalıcı-şekil).

### Gelecekte görüşülecek araç işleri

Bu üç kapsam R15’ten sonra ayrı değerlendirilecek. Uygulama onayı henüz verilmedi.

- **R16 · Lastik ve sürüş karakteri.** Mekanik etkiler ayrıştırılınca lastiğin iki omzunda seçici temas, yük aktarımı, mesafeyle oturan yanal tutuş, basınç, sıcaklık ve aşınmayı dene. Hızlı viraj, gaz kesme ve çapraz aksta araçlara özgü veri profillerini karşılaştır. 20, 40 ve 60 km/sa hızda derz, tümsek ve bordürü ayır. ABS, duruş ve birleşik kaymayı koru.
- **R17 · Hasar görüntüsü ve sesi.** Bölgesel olaylar kararlı olduğunda lamine ön cam ile temperli yan camı, lastiğin janttan ayrılmasını, sürtme kıvılcımını, metal ve beton sesini, gevşeyen parça tıkırtısını ve kabin tepkisini ayır. Sessiz araçları ve GPU iz sınırını koru. Parçacık ve ses sayısına üst sınır koy.
- **R18 · Gelişmiş Hasar Alanı.** Yeni etkilerin tekrarlanabilir karşılaştırması gerektiğinde hedef hız, otomatik bariyer, hareketli yük, devrilme, çukur, yüzey, tekrar oynatma ve darbe anına dönerek inceleme ekle. Düzenlenebilir mevcut sahneleri ve kişisel kayıtları koru. Aynı girdiyi farklı çizim hızlarında 120 Hz fizikle karşılaştır.
