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

[R03 ölçümleri](../output/vehicles/README.md) konfigürasyonu, sürüşü ve model yerleşimini ayrı değerlendirir. İki projeye dağıtılan aynı pist, 300 düğüm ve 41 modelden oluşur. İki araç için 32 koşu, 10.590 örnek ve 30/60/120 Hz güncelleme denendi. [Stüdyo](../output/vehicles/index.html) görsellerinin motor içindeki karşılığı seçili aracın kendi bileşenini kullanan geçici bir proje belgesidir. Projede kaydedilmiş pistin ışıklarını değiştirmez.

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
| `panels` ve `panel(id, açıklık)` | Dört kapı, kaput ve bagaj kapağı aynı şasinin yerel eksenlerine göre hareket eder. Sabit parçalar da tanımlanabilir. | Her hareketli panel ayrı bir GLB kullanır. Ayrı çarpışma, kilit veya hasar modeli yoktur. |
| `instruments` | Direksiyon simidi, hız ibresi ve R/N/D işareti aynı aracın çözülen adımlarını gösterir. | Kadrandaki diğer işaretler ve düğmeler görsel ayrıntıdır. |
| Kamera A | `scene.camera` içindeki `vehicle` ve Rust `vehicle_camera`, göz ve hedefi şasiye göre yerleştirir. Direksiyon, kaput ve teker yakın çekimleri aynı ara konumu kullanır. Duraklatırken bakışı değiştirirsen sürüşe döndüğünde önceki bağlantı geri gelir. | Bu bağlantı süspansiyon yumuşatma veya kamera çarpışma sistemi eklemez. Dünya kamerası önceki davranışını korur. |
| Stüdyo | Tam gövde, kesit ve çıplak şasi aynı araçtan geçici olarak hazırlanır. Kontroller ve kamera açıları editöre aittir. | Eksik gövdelerde lamba bağlantıları devre dışı kalır. Şasi görünümü yeni bir fizik profili oluşturmaz. |

Kamera karşılaştırmasında [önceki tahmin](../scripts/vehicles/predict.mjs) ayrı bir WebGPU kopyasında çalışır. [Sürücü koltuğundan](../output/vehicles/index.html#regent-seat) aynı zaman aralıklarında hızlanma ve freni izleyebilirsin. Amblemin görüntüde kayması, Metal'de koltuğun gerçek şasiye göre konumu ve canlı güncelleme süresi ayrı ölçümlerdir.

Yalnız sabit bir model gösteren alternatif, sürüşten gelen durumu ve kısmi açılmayı iki dilde sınamaya yetmezdi. Kalıcı belgeye yazılanlar parça tanımlarıdır. Kullanıcının açtığı kapının o anki açısı çalışma zamanında kalır. WebGPU ve Metal'de aynı GLB'ler kullanılır. [Kaynak ve lisanslar](../assets/vehicles/LICENSE.md) · [Doğrulama](../output/vehicles/regent/README.md) · [Görüntüler](../output/vehicles/index.html#regent)
