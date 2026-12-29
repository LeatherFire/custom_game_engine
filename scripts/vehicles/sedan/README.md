# Regent LX · 2001

[Stüdyo ve sürüş görüntüleri](../../../output/vehicles/index.html#regent) · [Sürücü kamerası](../../../output/vehicles/index.html#regent-seat) · [Ölçümler](../../../output/vehicles/regent/README.md) · [TypeScript](../regent.ts) · [Rust](../regent.rs) · [Model ve ses kaynakları](../../../assets/vehicles/LICENSE.md)

## Bakış ve tuşlar

Sürüşte ve stüdyoda 3B görünümü sol tuşla sürükle. Tekerlekle mesafeyi veya görüş açısını değiştir. Kamera seçeneğiyle sürücü koltuğuna geçebilirsin. Editörde **Ortala** ve üst çubuktaki **Kamerayı sıfırla** bakışı ve yakınlığı düzeltir. Seçili çekimi, açık kapıları ve hızı korur. **Aracı sıfırla** sürüşü de baştan alır. **Proje → Girdiler** içinden atamaları değiştirip kaydet ve oyunu yeniden aç. İpuçları [TS](../hints.ts) ve [Rust](../hints.rs) kodunda `input.bindings("steer")` ile okunur.

## Editörde açma

Hızlı başlangıç için **Hazır sahneler → Regent LX** seç. Dört düğümlü `main` damalı alandır. **⌘O → impact → Enter** ile engelli alana geç ve **Oynat** seç. Merkezde de **Sahneyi düzenle → impact** yolunu kullanabilirsin. **Araç → Darbe ve hasar** içinde eşikleri ve ayrılabilir panel kutularını düzenle. [Üç araçta hasar](../../../output/impact/README.md) ve [gölge, fren, ufuk ve kare süreleri](../../../output/handling/README.md) ayrı ölçülür. **Girdiler** ile gaz, yön, fren, el freni, sıfırlama ve kamera düğmelerini değiştirebilirsin.

**Proje Merkezi → Yeni proje → Regent LX** yolundan TypeScript veya Rust seç. **Sahneyi düzenle / main** ile [damalı alana](../../../output/vehicles/index.html#regent-grid) gir. Sahne ağacından **Regent LX / 2001** aracını seç. Aynı projeyi komut satırında boş bir dizin için de oluşturabilirsin.

```sh
npm run sedan:demo -- "../Regent" --lang ts
npm run editor -- --document "../Regent/scenes/main.luma.scene.json"
```

Alan 8.192 × 8.192 m. Her dama 2 × 2 m, ince çizgiler birer metre aralıklıdır. Zeminin dört kenarı merkezden 4.096 m uzaklıktadır. Kenarı aşarsan editörde **Aracı sıfırla**, bağımsız oyunda **Sıfırla** ile geri dön. **Güneş → Ayrıntılar → Sahne sisi** başlangıçta kapalı. Yeni ayarı belgenle saklayabilirsin. [Zemin üreticisi](../checker.mjs) iki üçgeni ve tekrarlanan deseni tek GLB'ye yazar. Çarpışma kutusu yüzeyin tamamını kaplar. Lastikler kare sınırında yeni bir cisme geçmez.

- **Stüdyo → Tam gövde** içinde **Açık fon** ile gümüş boyayı, camları ve çıtaları incele. **Motor** kaputu, **Bagaj** arka kapağı açar. Her parçayı ayrı bir kaydırıcıyla veya **Tümünü aç** ile hareket ettir.
- **Kesit** ile tavanı, cam çerçevelerini, kaputu ve bagaj kapağını çıkar. **Plan** motor bölmesini, iki koltuk sırasını ve bagajı aynı anda gösterir. Alt kapılar hâlâ açılabilir.
- **Çıplak şasi** ile motor, şanzıman, egzozlar, tahrik mili, diferansiyel ve teker bağlantılarına bak. A ve D ile yönlendir. Teker döner, poyra yönlenir, kollar ve amortisörler kendi iki uçlarını izler.
- **Durdur** ile sahneye dön. **Ayrıntılar → Gövde panelleri → grille** içinde `grille.glb` yerine `honeycomb.glb` seçersen yatay ızgara petekle değişir. Düzenlediğin ayarları korumak için belgeyi kaydet. Stüdyonun ışıkları, açılar ve kesit seçimi oyun sahnesine yazılmaz.
- **Oynat → Sürücü** ile direksiyon simidini, hız ibresini ve vites işaretini sürüşte izle. Sağdaki **Gövde panelleri** bölümünden kaputu yarım açıp görüşü dene. **Aracı sıfırla** ayrıca bu otomobilin tüm panellerini kapatır. W gaz, A ve D direksiyon, S otomatikte fren ve geri, sol ok servis freni, sağ ok el frenidir. Araç çalışırken hız göstergesi mil/saat, arayüz km/saat okur.

## Projede kullanma

`Game.json` içindeki `main`, `scenes/main.luma.scene.json` belgesini seçer. Panel kimliği araç içinde sabittir. Kaynak modeli değiştirirken kimliği koru. Oyun içindeki **Kamera** düğmesiyle takip ve kabine geç. **Paneller** ile altı açıklığı ayrı ayrı ayarla. **Sıfırla** başlangıç konumunu ve kapalı gövdeyi geri getirir. WebGPU'da ses, kullanıcı ilk kez etkileştiğinde açılır.

```ts
const main = scene.load('main')
const sedan = main.vehicle('regent')
sedan.panel('hood', 0.5)
sedan.panel('front-left', 1)
```

```rust
let main = scene.load("main")?;
let sedan = main.vehicle("regent")?;
scene.panel(sedan, "hood", 0.5);
scene.panel(sedan, "front-left", 1.0);
```

`panel` bir hedef verir. Sıfır kapalı, bir tamamen açık, yarım değer tam açının yarısıdır. Hedefi değiştirince hareket o anki açıklıktan sürer. Kapalı parçanın modelini menteşe merkezine göre üret. `pivot` merkezini araç yerel uzayında metre cinsinden ver. `axis` dönüş eksenidir. `angleDeg` işaretli tam açıdır. `seconds` bir tam hareketin süresidir. Hareketli parçalara ayrı fizik gövdeleri eklenmez. Örneğin açık bir kapı bariyere çarpıp geri sekmez.

| Parça kimliği | Tam açı | Tam süre |
| --- | ---: | ---: |
| `hood` | 57° | 0,93 s |
| `trunk` | −76° | 0,84 s |
| `front-left` ve `front-right` | −65° ve 65° | 0,68 s |
| `rear-left` ve `rear-right` | −63° ve 63° | 0,68 s |

`upperModel` aynı menteşeyi izler. Kesitte üst parça görünmez. `cutaway` açık ise ana parça da kesitte çıkar. `angleDeg` sıfırsa parça sabittir. Bu sayede tek bir araç bileşeninin gövdesi, tavanı ve iç döşemesi de ayrı düzenlenebilir.

`instruments` içindeki `steeringWheel` yardım ve dönme hızı sınırı uygulandıktan sonraki direksiyonu izler. Tam tur aralığı iki uç arasında 1080°'dir. `speedometer` boyuna hızın mutlak değerini alır. Bu otomobilde `fullScaleMps` 53,6448 m/s, yani 120 mph'dir. `selector` takılı vitese göre `reverse`, `neutral` veya `drive` konumuna gider. İleri viteslerin hepsi D kullanır. P, 2 ve 1 yazıları, yakıt, sıcaklık, sayaç ve vites kolu sabit model ayrıntılarıdır.

[Ses ve lamba bağlantılarını](../README.md#ses-ve-lambalar) diğer araçlarda da kullanabilirsin. İki ızgara da aynı kaput ve farlarla çalışır. Sol çamurlukta yakıt kapağı bulunur.

## Sürücü kamerası

Kamerayı bir kez bağlamak yeterli. Araç üzerindeki konumlar metre cinsinden, ileri yön −Z ve yukarı yön +Y'dir. Bakışı çevirmek için hedefi değiştirerek tekrar çağır. Bu örnekte göz direksiyon göbeğinin 30,2 cm üstünde ve 55,7 cm gerisindedir.

```ts
const sedan = scene.load('main').vehicle('regent')
scene.camera({
  vehicle: sedan, position: [-0.392, 0.564, 0.016],
  target: [-0.392, 0.400, -0.984], fov: 65, look: 'natural',
})
```

```rust
let sedan = scene.load("main")?.vehicle("regent")?;
scene.vehicle_camera(
    sedan, [-0.392, 0.564, 0.016], [-0.392, 0.400, -0.984], 65.,
    CameraSettings { look: CameraLook::Natural, ..Default::default() },
);
```

Doğrudan `scene.vehicle(...)` ile kurduğun araç da aynı biçimde bağlanır. Kamera gövdeyle birlikte yatar. Girdiyi oyun işler. Yeni bir dünya kamerası seçmek için `vehicle` vermeden `scene.camera` çağır. Rust karşılığı `camera` veya `camera_with`. Aracı kaldırırsan kamera son dünya konumunda kalır. [Teker ve kaput](../game.ts) da bu bağlantıyı kullanır. Oyuncu kamerasının su üstü sınırları korunur.

## Blender'da açma

Oyun için Blender gerekmez. Düzenlenebilir çalışma dosyasını oluşturmak için Blender 5.2.2 LTS ve Node 25 kullanıldı. Gerekirse `BLENDER` ile uygulamanın çalıştırılabilir dosyasını belirt. Yeni bir çıktı dizini seç.

```sh
npm run sedan:atelier -- --build .tools/regent-build
open ".tools/regent-build/Regent LX.blend"
```

Sahne ağacında `Regent LX   /   Controls` nesnesini seç. Nesne özellikleri altındaki özel alanları değiştir. Kontroller basit Blender ifadeleriyle çalışır. Gömülü Python çalıştırmak gerekmez.

| Alan | Deneme |
| --- | --- |
| `body-mode` | 0 tam gövde, 1 kesit, 2 çıplak şasi |
| `hood`, `trunk`, dört kapının kimliği | 0 ile 1 arasında açıklık |
| `honeycomb` | Petek veya yatay ızgara |
| `steering`, `speed`, `gear` | −1…1 direksiyon, 0…120 mph ibre, −1 geri, 0 boş ve 1…4 ileri |
| `brake`, `reverse` | Fren ve geri vites lambalarını ayrı dene |

Doku verileri Blender dosyasının içinde. Kamera listesinde 17 açı var. Direksiyon simidi ile ibreler burada elle denenir. Gerçek araç hızı, lastik teması ve süspansiyon Luma'da hesaplanır. Blender'da elle düzenlediğin dosyayı ayrı sakla. `--install` üretim betiğinin çıkardığı ve denetlediği GLB'leri kurar. Sonradan kaydedilen Blender düzenlemelerini dışa aktarmaz.

## Üretim ve denetim

[Ölçüler](layout.py), [karoser](body.py), [cam ve direkler](glasshouse.py), [motor](engine.py), [ön konsol](console.py), [döşeme](cabin.py), [tekerler](rolling.py) ve [yüzeyler](surfaces.py) aynı metre ölçeğindedir. [Üretici](build.py) ayrı modellerle Blender hiyerarşisini aynı kaynaklardan çıkarır. Görsel kaynak dosyalarını veya Blender belgesini Git'e ve oyuna ekleme.

1. Üretimden sonra 17 görüntüyü, iki ızgarayı, tavan kenarlarını, kapı altlarını, tel jantları ve kadranı incele. [Açıklık deneyi](fit.py) lastiği 704 konumda, her menteşeyi 101 konumda, direksiyon simidini 145 ve ibreyi 61 konumda tarar. Aynı yandaki diğer kapı 18 farklı açıklıkta denenir. Aynalarda ayak ile camı, ön ve arka çamurluklarda sac ile iç kaplamayı, ön camda silecek milleriyle kolları ayrıca kontrol eder. Fitiller ve döşemeler dahil taranan parçalarda kesişme olmamalı. Ayrık tarama, aradaki tüm hareketin matematiksel garantisi değildir.
2. Yalnız incelediğin çıktıda `npm run sedan:atelier -- --install .tools/regent-build` kullan. Komut kaynak özetlerini, dosyaları ve hareket sonuçlarını karşılaştırır. [Blender denetimi](../check-sedan.py) dosyayı otomatik kod çalıştırma kapalıyken yeniden açar. `npm run sedan:atelier -- --check` kurulu dosyaları denetler.
3. `npm run test:sedan -- --movie` yeni TS ve Rust projeleri oluşturur. [Deney](../verify-regent.mjs) stüdyoyu, paketleri, model tanılarını, Metal ve WebGPU sürüşünü kontrol eder. [Stüdyo turu](../../../examples/support/showcase.rs) 12 çekim, 1.080 ayrı Metal karesi ve 36 saniyedir. [Sürüş filmi](../../../examples/regent_check.rs) 810 Metal karesini Kira ile hesaplanan 27 saniyelik stereo sesle birleştirir. `npm run vehicle:live -- TS_PROJESİ YENİ_KAYIT.json --sedan` ayrı bir canlı süre ölçümüdür.
4. [Değişken süre deneyi](../seat.mjs) WebGPU'da 403 kare sırasında 32 noktada göstergeyi kaydeder. Tekrarlamak için `node scripts/vehicles/seat.mjs CALISMA` kullan. `CALISMA` üçüncü adımın yazdırdığı klasördür. Bu işlem oradaki iki kadran kaydını yeniler. Ardından `node scripts/vehicles/predict.mjs CALISMA` ile [önceki konum tahminini](../predict.mjs) aynı TypeScript dağıtımının geçici kopyasında tekrarla. Yalnız oyun betiğinin kabin hesabı değişir. İki yöntemde kare aralıklarının, viteslerin ve ABS durumlarının eşleşmesi gerekir. 32 duraktaki ileri konum farkı 1 mm'ye ya da hız farkı 0,001 m/sn'ye ulaşırsa karşılaştırma durur. [Çevrimdışı galeride](../../../output/vehicles/index.html#regent-seat) eğriye tıklayarak veya ok tuşlarıyla eski hesap ile iki dilin şasiye bağlı görünümünü aynı anda incele. Göstergeye tıklamak tüm görüntüleri açar.
5. `LUMA_LIVE_FRAMES=1500 node scripts/vehicles/compare-grid.mjs CALISMA` ile aynı sürüşü iki sis ayarında ölç. Bu komut geçici bir kontrol projesi oluşturur. Asıl projeyi değiştirmez.
6. [Kayıtları](../../../output/vehicles/regent/README.md) inceledikten sonra `node scripts/vehicles/report-regent.mjs --reviewed`, `node scripts/vehicles/pixels.mjs` ve `npm run test:vehicle-gallery` kullan. Araç modeli veya oyun kodu değiştiğinde eski deneyi yeni sürümün kanıtı sayma.
