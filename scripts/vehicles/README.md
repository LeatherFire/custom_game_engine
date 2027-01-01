# Sürüş Pisti

**[Regent LX · 2001](sedan/README.md)** ayrı bir proje şablonudur. Kabin, motor, açılan kapılar, bagaj, kesit ve çıplak şasi için bu şablonu seç. Regent damalı düz bir alanda açılır. Sürüş Pisti'nde Vela GT ve Kora 4×4 yer alır.

Hızlı deneme için **Hazır sahneler → Sürüş Pisti** seç. Kendine ait ayrı bir oyun oluşturmak için **Proje Merkezi → Yeni proje → Sürüş Pisti** yolunu izle. TypeScript veya Rust seç. Boş bir dizinde oluştur, **Sahneyi düzenle / main** ile aç. Sahne ağacında Vela GT'yi veya Kora 4×4'ü seç. **Oynat** ile sürüşe geç.

| İşlem | Kullanım |
|---|---|
| Gaz ve direksiyon | W ile gaz ver. A ve D ile yönlendir. Otomatik viteste S önce yavaşlatır, sonra geri gider. |
| Fren | Sol ok ayak frenini, sağ ok el frenini çalıştırır. El freni arka aksa etki eder. |
| Stüdyoda inceleme | Düzenleme sırasında bir araç seç. Üstteki **Stüdyo** düğmesiyle veya Ayrıntılar içinden aç. **Durdur** ile sahneye dön. |
| Araç ve kamera | **Araç** diğer otomobile geçer. Editörde **Takip** listesinden kaput, yukarıdan, teker veya dış çekim seç. Bağımsız oyunda **Kamera** ile aynı beş görünüm arasında geç. Sürükleyerek bak, tekerlekle yaklaş. |
| Baştan dene | **Aracı sıfırla** ile belgedeki başlangıç konumuna dön. **Durdur** düzenleme görünümüne ve kayıt öncesi değişikliklerine döner. |
| Manuel vites | Düzenlerken **Şanzıman ve diferansiyel → Otomatik** seçimini kaldır. Önizleme sırasında R, N veya ileri vitesi seç. Debriyajı kaydırıcıyla ayarla. Manuel sürüşte W seçili vitese gaz verir, S fren yapar. |

**Teker** görünümünde kamera şasiyle hareket eder. Editörde 01–04 arasından bir teker seç. Tümseğe girerken pistonun hareketini, kaliperin yönünü ve yayın boyunu görebilirsin. Oyun örneği son tekeri izler. **Dış çekim** daha dar açılıdır. Sürükleyerek aracı çevreleyen bir açı seç. Yakın çekimlerde kamerayı koruyacak bir engel testi yoktur.

**Sol şerit** düzlükten fren levhalarına gider. **Sağ şeritte** ıslak yüzey, ardışık tümsekler ve rampa var. Virajdan dönünce slalom ve farklı tutuşlu yüzeyleri dene. Araçlar, zeminler, engeller ve bariyerler aynı [proje belgesinde](../scenes/README.md). İşaret levhaları ve koniler görsel referanslardır. Konum ve çarpışma için yolun `body` bileşenini incele.

![Editörde seçili otomobil](../../output/vehicles/tuning.png)

## Tuşlar ve çarpışma

**Girdiler** ile `Game.json` içindeki [başlangıç atamalarını](driving.json) değiştir. Kendi projen için **+ Sürüş** eksik araç eylemlerini ekler ve var olan ayarlarını korur. W/S gaz ve geri, A/D yön, sol ok fren, sağ ok veya boşluk el frenidir. R sıfırlar, C kamerayı değiştirir. Pistte V aracı değiştirir. Manuel viteste E yükseltir, Q düşürür. [Oyun girdisi](../../roadmap/PARITY.md#u06--adlandırılmış-eylemler) ve [takip kamerası](../../output/handling/README.md) aynı araç ve sahne belgesini kullanır.

Açık projede **⌘O → impact → Enter**, merkezde **Sahneyi düzenle → impact** ile çarpışma alanını aç. **Oynat** seç. Ortadaki turuncu şeritte tam gazla duvara çarp. Sağdaki dar mavi engele ya da soldaki kısa sarı şeride de geç. **Araç → Darbe ve hasar** içinden motor, duman ve kopma eşiklerini değiştir. Sıfırlayınca parçalar geri gelir. Kendi aracında [hasar ayarlarını](../../roadmap/VEHICLES.md#r08--çarpışma-hasarı) açabilirsin. Bağımsız oyunda çarpışma sahnesini çalıştırmak için giriş kodunda `main` yerine `impact` yükle. [İlk darbe deneyi](../../output/impact/README.md) · [Ezikler ve enkaz teması](../../output/impact/dents/README.md)

[Mekanik arızaları](../../output/impact/systems/README.md) sınamak için yeni bir projede `mechanics`, `vela-mechanics` veya `kora-mechanics` aç. Oynatıp W ile duvara gir. Hararet ve kalan gücü izle. Sıfırla ve aynı çarpmada gazı bırak. Editörde **Darbe ve hasar → Parça arızaları** ile sekiz dayanım ayarına ulaşabilirsin.

[Hasar Alanı](../../output/impact/playground/README.md) için `npm run vehicle:playground -- "../Hasar Alanı" --lang ts` veya `--lang rust` kullan. **Yeni proje → Hasar Alanı** aynı 24 sahneyi oluşturur. **⌘O** ile `side`, `roof` veya `glass` seçip **Oynat**. İki ray için `left` ve `right` sahnelerinde W basılı tut. Diğer araçların belgelerinde `kora-` veya `vela-` ön eki var.

[Çoklu darbe](../../output/impact/folds/README.md) için `multi`, `vela-multi` veya `kora-multi` açıp **Oynat** düğmesine bas. Gaz vermeden bekle. İki rampadan dörder küre gelir. **Gövde izleri** altındaki numaraları seçerek katlanan sacı, astarı ve açığa çıkan metali karşılaştır. **R** aracı onarır. **Durdur → Oynat** küreleri de başa alır. Darbe sırasını ve şiddetini değiştirmek için düzenleme sırasında küreleri rampa boyunca taşı. [Sahne üreticisi](playground.mjs) Kora’nın geniş tekerlerini aşmak için rampa çıkışlarını yükseltir.

`vehicle.damage` açıkken aynı kurallar kendi aracına da uygulanır. Ana gövde ve hasarlı parçaların her biri en fazla 12 iz saklar. Yakın darbeler ve uzayan sürtmeler birleşir. Yer kalmadığında kısa çizikler veya hafif ezikler değişebilir. Güçlü darbeler korunur. Paneldeki liste ana gövdeye aittir. Derin ezikler yerel çarpışma hacmini daraltır. İnce kıvrım ve boya GPU’da kalır.

[Cam ve far hasarı](../../output/impact/fracture/README.md) için `vehicle.damage` açıkken Regent LX ile yaklaşık 50 km/sa hızda çizgili engele gir. Kabinden ve dışarıdan incele. **R** hasarı siler. Kendi modelinde geçirgen veya BLEND cam için `Luma.Window`, optik yüzey için `Luma.Lamp` malzeme adını kullan. Tampon şasiye bağlı kalır. [Ölçü ve malzeme sınırları](../../roadmap/VEHICLES.md#r10--kırılan-camlar-hasarlı-farlar-ve-gevşeyen-tamponlar).

[Teker hasarı](../../output/impact/wheels/README.md) açıkken orta hızda çarptıktan sonra **Teker** satırından ön ve arka tekerleri karşılaştır. TS `car.wheels[i]` üzerinde `pressure`, `rimDamage`, `toeOffset`, Rust aynı yerde `pressure`, `rim_damage`, `toe_offset` sunar. İlk iki değer 0 ile 1 arasındadır. Üçüncüsü radyandır ve `steer` içinde hesaba katılmıştır. [Kopan tekeri ayıran örnek](../../roadmap/VEHICLES.md#r11--lastik-jant-ve-rot).

Bakış için 3B alanı sol tuşla sürükle. Yakınlığı fare tekerleğiyle ayarla. Editörde **Ortala** bakışı ve yakınlığı sıfırlar, seçili kamerayla sürüşe devam edersin. Sürüş sırasında aynı hareketi oyun kodunda yeniden yorumlayabilirsin. Ham değerleri açıya bir kez çevir. Örneklerde 320 fiziksel piksel bir radyan. [TS](hints.ts) ve [Rust](hints.rs) ipuçları `input.bindings("steer")` ile aynı ayarlardan üretilir. İpuçları ve sürüş kodu projenin `src/` klasöründedir.

## Stüdyo

Ön, arka, yan ve üst açıları seçebilir, fareyle sürükleyip tekerlekle yakınlaşabilir veya otomatik turu açabilirsin. Pozlama ayarı yalnız bu görünümü etkiler. **Jant** ve son ayrıntı görünümü 01–04 seçimini izler. A ve D tuşlarıyla veya sürgüyle tekerleri çevir. Kora'nın kollarını ve amortisörlerini **Süspansiyon** görünümünde, Vela'nın diskleriyle kaliperlerini **Poyra** görünümünde incele.

Stüdyo seçili aracın o anki ayarlarını kendi zemininde gösterir. Standart sette yedi spot ışık var. **Açık fon** ile açık renkli stüdyo duvarlarını ve dolgu ışıklarını kullanabilirsin. Projedeki kaydedilmemiş değişiklikleri korur. Motor araç fiziğini çalıştırır, freni basılı tutar. Stüdyodaki ışıklar ve kamera proje dosyasına eklenmez. Yeni görünüme geçerken önceki MCP paylaşımı kapanır.

[![Kora'nın arka süspansiyonu](../../output/vehicles/studio-kora-5.png)](../../output/vehicles/README.md)

## Ayarlama ve izleme

**Ayrıntılar → Araç** panelinden şasi, ağırlık merkezi, lastik, süspansiyon, tork eğrisi, vites, diferansiyel, ABS, çekiş kontrolü ve direksiyon ayarlarını değiştir. Tekerleklerin görsellerini, kaliperi ve taşıyıcıyı bağımsız seçebilirsin. **Oynat** sırasında teker numarasıyla ayrıntıları değiştir. **Teker temaslarını göster** seçeneğinde her numara teker merkezinde, nokta zemindeki temasta yer alır. Çizginin boyu aynı aracın ortalama statik teker yüküne göre değişir. Gri temas yokluğunu, turuncu ABS veya çekiş kontrolünü gösterir.

Yük çubukları, teker başına ortalama statik yükün iki katında dolar. Tutuş dairesinin yarıçapı o anda kullanılabilen kuvvettir. Boyuna kuvvet yukarı, yanal kuvvet sağa doğru çizilir. Çemberin sınırında daha sert fren, dönüşe ayrılabilen tutuşu azaltır. Bütün bunlar editörün yardımcı göstergeleridir.

| Ayar | Anlamı |
|---|---|
| `mass`, `size`, `centerOfMass` | kg, metre cinsinden şasi kutusu ve şasiye göre ağırlık merkezi. İleri −Z, sağ +X, yukarı +Y. |
| `wheels[].center`, `radius`, `width` | Denge konumu ve boyutlar metre. Kendi teker modelinin merkezi yerel başlangıç, dönüş ekseni X olmalı. |
| `contact`, `raise`, `drop` | `ray` merkez ışını veya `sphere` teker yarıçapıyla küre taraması. Yukarı ve aşağı strok metre. Küre lastik sırt genişliğini simüle etmez. |
| `spring`, `compressionDamping`, `reboundDamping` | Yay N/m, sıkışma ve geri açılma sönümü N·s/m. `axle` aynı aksı tanımlar. `antiRoll` sağ ve sol sıkışma farkına karşı koyar. |
| `grip`, `slipPeak`, `cornerPeakDeg` | Lastik çarpanı zemin tutuşuyla çarpılır. Boyuna kayma oran, tepe yanal kayma açısı derece. Canlı `slipAngle` radyan. |
| `engine.torqueCurve`, `inertia`, `braking` | Artan [devir/dk, N·m] çiftleri, kg·m² ve gaz kesme torku N·m. |
| `transmission` | En çok 16 ileri oran, pozitif geri oranı, son dişli, geçiş süresi (s), verim ve debriyaj kapasitesi (N·m). |
| `frontSplit`, `differential` | Aks 0'ın payı. Kalan pay diğer tahrikli tekerlere gider. Açık, sınırlı kaymalı veya kilitli. Kilitli düzen tahrik alan millerin açısal hızını eşitler. |
| `maxSteerDeg`, `steering` | Direksiyon sınırı derece. Paralel veya iç tekerin daha fazla döndüğü Ackermann düzeni. |
| `dragArea`, `downforceArea` | Sürükleme ve basma için katsayı × alan, m². |

Yük taşımayan tekerin altında hâlâ bir yol görülebilir. Teker boşluğu yay, kütle ve geri açılma sönümüne göre kapatır. `contact` yük taşındığında açılır. Sıkışmada pozitif, açılmada negatif değer görürsün. Sınırlar `raise` ve `drop` değerleridir.

**Süspansiyonu ölç** seçili tekeri gösterir. Stüdyo'da **Jant** veya son yakın planı aç. Sürüşte **Takip → Teker** seç. Teker numarasının altındaki ölçümü aç ve inceleyeceğin parçayı listeden seç. Turuncu A şaside, mavi B poyradadır. Beyaz çizgi mekanik sınırları, yeşil nokta teker merkezini işaretler. Ölçüm ekrandaki ara pozdan gelir. Sayısal fizik paneli son tamamlanan adıma aittir. Özellikle tümseklerde iki değer bir fizik adımı kadar farklı olabilir.

[Galeride](../../output/vehicles/index.html) Kora'yı ve **Süspansiyon · ¼ hız** düğmesini seç. **Tümsek**, **Kalkış** ve **İniş** o anın fizik adımına gider. Grafiğe dokunarak veya sağ ve sol oklarla kare kare ilerle. Hız aracın ileri hızı, sıkışma ve yük sağ arka tekerin değerleri, uzunluk iki amortisör bağlantısı arasındaki mesafedir. **Temas** bütün araçta yük taşıyan tekerleri sayar.

### Hareketli parçalar

**Tekerlekler → Bağlantılar** bölümünde bir tekerin en fazla 16 parçasını seçebilirsin. Dosyayı önce projenin varlık listesine ekle. Yeniden kullanmak istediğin parçayı birden fazla tekere bağla. Kora'da her köşede on bağlantı var. Sağ ve sol tekerlerin jantı aynı GLB, kaliperlerin yönleri karşılıklı. Taşıyıcıyı `upright`, dönen parçayı `model`, diğerlerini `links` seçer.

```ts
import type { WheelLink } from 'luma'

// Sol ön yarım aks. Bu kaydı ilgili tekerin links listesine ekle.
const shaft: WheelLink = {
  model: 'assets/vehicles/kora-cv.glb',
  chassis: [-0.171, -0.324, -1.47],
  hub: [0.066, 0, 0],
  mount: 'span', length: 0.64, steer: true
}
```

Şasi noktası aracın, poyra ofseti tekerin merkezinden başlar. Birim metredir. Modelin yerel +Y ekseni diğer uca bakar. `span` modeli boyuna uzatır. `length` özgün boydur. Sabit boydaki amortisör gövdesinde `chassis`, ters uçtan kayan milde `hub` kullan. `rollDeg` parçayı kendi mili etrafında çevirir. `steer` açıkken yalnız poyra tarafı direksiyonu izler. [Bütün yerleşim](kora.json) ve [Rust alanları](../../src/vehicle.rs) aynı tanımı kullanır. Bunlar fizik pozunu izleyen görsellerdir.

## Oyun kodu

```sh
npm run vehicle:demo -- "../Pist"
npm run vehicle:demo -- "../Rust Pist" --lang rust
npm run editor -- --document "../Pist/scenes/main.luma.scene.json"
```

Projede `node luma.mjs run` veya `node luma.mjs run --platform web` çalıştır. [TypeScript](game.ts) ve [Rust](game.rs) aynı sahneyi yükler. Sürüş komutu son değerini korur. Gazı bırakırken sıfır gönder. Otomatik vitesli bir araç için en kısa bağlantı şu şekilde.

```ts
import type { Scene } from 'luma'

export default function start(scene: Scene) {
  const track = scene.load('main')
  const car = track.vehicle('coupe')
  scene.onUpdate(({input}) => {
    car.drive({throttle: -input.move.y, steer: input.move.x, brake: input.axis < 0 ? 1 : 0})
    if (car.telemetry && car.telemetry.position[1] < -8) car.reset()
  })
}
```

Ayrıca `scene.vehicle({position: [0, 0.6, 0]})` ile doğrudan oluşturabilirsin. Altına sabit bir zemin ekle. `drive` gaz ve direksiyon için −1…1, fren, el freni ve debriyaj için 0…1 alır. Debriyaj sıfırda bağlıdır. `gear` alanı −1 geri, 0 boş, 1 ve üzeri ileri vites ister. `reset()` başlangıca, `reset([x,y,z], yaw)` belirtilen konum ve radyan cinsinden yöne döndürür. Kodla oluşturulan araç `remove()`, sahneye ait araç `track.unload()` ile kaldırılır.

Rust'ta `commands.load("main")?.vehicle("coupe")?` veya `commands.vehicle(Vehicle::default())?` bir `VehicleId` verir. `commands.drive_vehicle(id, input)`, `commands.reset_vehicle(id, None)`, `commands.remove_vehicle(id)` ve `world.vehicle(id)` karşılıklardır. Kimlik çalışma zamanına aittir.

Telemetri son tamamlanan adımı gösterir. Hız işaretli m/s, devir rpm, açısal hız rad/s, kuvvet N, tork N·m, temas noktaları dünya koordinatlarındadır. `speed * 3.6` km/sa verir. Adımlar 1/120 saniyedir. Kameranın ve çizimin güncellenme sıklığı ayrı ölçülür.

Kaput ve teker kameraları, `scene.camera({vehicle: car, position, target})` ile gövdeye bağlanır. Konum ve hedef metre cinsinden şasiye göredir. Tekerin tümsekteki hareketi bu yüzden kadraj içinde görünür. [İki dilde kamera bağlantısı](sedan/README.md#sürücü-kamerası).

## Ses ve lambalar

**Ayrıntılar → Araç sesleri** içinde proje varlıklarından WAV seç. **Fren ve geri vites lambaları** içinde ışık veren glTF malzemelerini işaretle. Aynı alanlar `scene.vehicle` ve Rust `VehicleSpec` üzerinde bulunur. İki bölüm de isteğe bağlıdır. Örneğin Regent'in proje dosyasındaki bağlantılar aşağıdaki gibidir.

```json
{
  "audio": {
    "idle": "assets/vehicles/regent/idle.wav",
    "throttle": "assets/vehicles/regent/load.wav",
    "throttleRpm": 2520,
    "skid": "assets/vehicles/audio/slip.wav",
    "impact": "assets/vehicles/audio/landing.wav",
    "volume": 0.92
  },
  "lamps": {
    "brake": { "materials": ["stop"], "on": 3.6, "off": 0.018 },
    "reverse": { "materials": ["back-up"], "on": 4.5, "off": 0 }
  }
}
```

- Motor döngülerinin ilkini `engine.idleRpm`, ikincisini `throttleRpm` devrinde hazırla. İkincisi belirtilmezse referans üst devrin %52'sidir. Ses perdesi devre, iki kanalın seviyesi devre ve yüke bağlıdır. `volume` 0…1 aralığındadır. Tarayıcıdaki ilk kullanıcı hareketi ses çıkışını açar.
- `skid` yüke, tutuşa, kayma oranı ve açısına bağlıdır. Tekerler havadayken yeni kayma üretilmez. `impact` süspansiyon yükündeki ani artışla tetiklenen kısa bir ses. Tamponun bir duvara çarpması bu olayın koşulu değildir.
- `materials` adları şasi ve gövde parçalarının malzemeleriyle büyük küçük harf dahil eşleşmeli. Kaynak emisyonu sıfırsa çarpan parlama üretemez. Aynı adı iki göreve birden verme. `brake` servis frenine, `reverse` takılı geri vitese bağlıdır. El freni tek başına fren lambasını yakmaz. Çarpanlar her araca ayrı uygulanır. Sahneye otomatik bir nokta veya spot ışık konmaz.

[Regent'te paneller ve göstergeler](sedan/README.md#projede-kullanma) kılavuzu menteşe yönlerini, sürüş verilerini ve Blender alanlarını listeler.

## Yeniden üretme

Node 25 ile `npm run vehicle:assets -- --check` pist modellerini yeniden hesaplar ve dışa aktarılan araçların SHA-256 değerlerini kaynaklarıyla karşılaştırır. Pisti değiştirdiysen `--check` olmadan çalıştır. Düzenlenmiş kullanıcı projelerinin üzerine yazılmaz.

Özgün Blender koleksiyonlarından kopabilen parçaları yeniden belirlemek için `Blender -b --factory-startup -t 2 --python-exit-code 1 -P scripts/vehicles/breakaway.py -- YENI.json` çalıştır. Yeni çıktıyı [grup kaydı](breakaway.json) ile karşılaştır. [Proje oluşturucu](breakaway.mjs) bu grupları yalnız yeni projelerde ayrı GLB dosyalarına ayırır. Kaynak ikilileri değişmez. `node scripts/vehicles/partition.mjs` görünür üçgenleri, köşe verilerini, sıra yönünü, dönüşümleri, malzemeleri ve dokuları denetler.

#### Blender'da açma

`BLENDER` ortam değişkeniyle başka bir Blender ikilisi seçebilirsin. Ölçüm için Blender 5.2.2 LTS kullanıldı. Yeni iki çıktı klasörü seç. Kora için Cycles altı denetim görüntüsü de üretir. Dışa aktarma adımları arka planda çalışır.

```sh
npm run vehicle:atelier -- --build .tools/my-kora
npm run vehicle:atelier -- --build-vela .tools/my-vela
open .tools/my-kora/Kora.blend
open ".tools/my-vela/Vela GT.blend"
```

Araçları ve `fit.json` sonuçlarını inceledikten sonra üretilmiş GLB'leri kur. Bu komutlar depodaki araç varlıklarını yeniler. Yeni bir proje oluşturduğunda güncel modelleri alırsın.

```sh
npm run vehicle:atelier -- --install .tools/my-kora
npm run vehicle:atelier -- --install-vela .tools/my-vela
npm run vehicle:assets -- --check
```

`.blend` dosyaları ayrıca düzenlenebilir. Otomatik üretimin kaynağı [Kora](atelier/build.py) ve [Vela](vela/build.py) betikleridir. Blender'da yaptığın değişiklikleri elle dışa aktaracaksan oyun klasöründeki GLB'lere yaz ve poyraların başlangıç noktalarını koru. Kurulum betiği sonradan düzenlenen `.blend` dosyasını yeniden okumaz.

- `npm run test:vehicles -- --movie` için ayrıca ffmpeg ve ffprobe gerekir. Stüdyo, pist ve süspansiyon filmleri ile fizik adımları kaydedilir. `npm run test:vehicle-gallery` iki dili ve film eşleşmesini açar. `npm run vehicle:live -- TS_PROJESİ YENİ_DOSYA.json` paketlenmiş TS projesini gerçek zamanlı çalıştırır. [Fizik, paket, editör ve sürüş kayıtları](../../output/vehicles/README.md).
- [Kaynak ve yeniden dağıtım](../../assets/vehicles/LICENSE.md) kurallarını koru. Vela GT, Eric Chadwick'in Car Concept modelinden uyarlanmıştır. © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Kora 4×4 ve pist Luma için üretildi.
