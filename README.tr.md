<h1 align="center">Luma Engine</h1>

<p align="center">
  Apple Silicon ve web için Rust ve wgpu ile geliştirilen 3B oyun motoru.<br>
  Oyununu TypeScript veya Rust ile yaz, aynı projeyi Metal ve WebGPU üzerinde çalıştır.
</p>

<p align="center">
  <a href="#hızlı-başlangıç">Hızlı başlangıç</a> ·
  <a href="#sürüş-pisti">Sürüş Pisti</a> ·
  <a href="#bir-kare-nasıl-oluşur">Bir kare nasıl oluşur?</a> ·
  <a href="ROADMAP.md">Yol haritası</a> ·
  <a href="CONTRIBUTING.md">Katkıda bulun</a> ·
  <a href="README.md"><strong>English</strong></a>
</p>

[![Luma ile çizilen cam küreler, yansımalar, seramik ve kumaş](docs/images/glass.jpg)](game/atelier.ts)

*Cam Atölyesi · [Sahne kodu](game/atelier.ts) · [Nasıl üretildi?](assets/LICENSE.md#glass-workshop) · `npm run dev -- --scene atelier-detail` ile aç.*

Luma’da ilk sahne için bir güneş, zemin, küp ve küre yeterli. Pozlamayı, gölgeleri, dolaylı ışığı ve yansımaları motor hesaplar. Kendi glTF modelini ekleyebilir veya motora dokunmadan ayrı bir klasörde oyun geliştirebilirsin.

Düzenlenebilir proje sahneleri ve araçlar için **[güncel kaynağı kur](#hızlı-başlangıç)**. [Geliştirici önizlemesi 3.1](#geliştirici-önizlemesi-3) bu iki özellikten önce yayıma hazırlandı. Native editör macOS’ta çalışıyor. Tarayıcıda oyunları çalıştırabilirsin. Bağımsız oyunlarını editörde veya aynı komut satırı araçlarıyla oluşturabilir, çalıştırabilir, denetleyebilir ve paketleyebilirsin. API’ler değişebilir. [Ölçümler](output/live/README.md) kullanılan cihaza özgü. M1 MacBook’ta 1080p60 hâlâ açık bir hedef.

## Hızlı başlangıç

Apple Silicon bir Mac’te Xcode komut satırı araçlarını, Git LFS’yi, rustup ile Rust’ı ve npm içeren Node.js’i kur. Rust 1.93.1 ve Node 25.9.0 ile denendi.

```sh
git lfs install
GIT_LFS_SKIP_SMUDGE=1 git clone https://github.com/LeatherFire/custom_game_engine.git
cd custom_game_engine
npm ci
npm run editor
```

Bu komutlar yaklaşık 2,6 GiB tutan doğrulama görsellerini ve videoları atlar. Motor ve örnek sahnelerin varlıkları hazır gelir. Galerinin tamamı ve kanıt denetimleri için `git lfs pull` çalıştır.

İlk açılışta **Projeler** ekranı gelir. Bir şablon seç, `Game.json` içeren klasörü bırak veya **Hazır sahneler** bölümüne geç. Oyunu başlatmak için **Mac** ya da **WebGPU** seç. **İkisi → Tanı al** iki hedefi denetler ve TypeScript’in son karelerini yan yana gösterir.

[![Native proje merkezinde aranabilen hazır sahneler](docs/images/projects.tr.jpg)](output/workbench/README.md)

**Hazır sahneler** içinden **Regent LX**, **Sürüş Pisti**, **Rıhtım 07** veya **Sahne Atölyesi** seç. İlk açılışta yerel bir proje oluşur. Yeniden açtığında kendi düzenlemelerine dönersin. **Yeni proje** bölümünde sekiz şablon ve desteklenen diller bulunur.

| Editörde | Denenecek işlem |
| --- | --- |
| [Kod](output/workbench/README.md#kod-yazma) | `src/main.ts` ya da `src/lib.rs` dosyasını aç. ⌘J ile tamamlama iste, F12 ile tanıma git. Dil servisleri güvenilen projelerde yerel çalışır. Rust için `rustup component add rust-analyzer rust-src` kullan. |
| [Girdiler](roadmap/PARITY.md#u06--adlandırılmış-eylemler) | Klavye, fare ve kumanda atamalarını `Game.json` dosyasına kaydet. Oyunda göstereceğin tuşları `input.bindings("steer")` ile oku. |
| [Dağıtım · PCG](output/workbench/README.md#kuraldan-harita-nesneleri-üretme) | İçerik panelinden modelleri seç. Çizgi veya alan çiz. Aralık, eğim ve engellerle sonucu önizle. Tek adımda uygula veya geri al. |
| [Bağlantılı şablonlar](output/prefabs/README.md) | **İçerik → Şablonlar** ile bir seçimi kaydet ve projenin başka sahnesine sürükle. Güncellemeleri önceden gör, yerel düzenlemeleri koru. Oyun kaynak şablon olmadan da açılır. |
| [Kurala göre seçim](output/rules/README.md) | Sahne ağacında yer imini açıp **Kurallar → Yeni kural**’ı seç. Tür, ad veya kimlik, üst nesne ve çarpışmayı birlikte süz. Eşleşmeleri görüp seç. Kuralı yeniden çağırınca yeni nesneler de taranır. |
| [Kayıtlı seçimler](output/sets/README.md) | Farklı dallardan nesneler seçip sahne ağacında aramanın yanındaki yer imine tıkla. Liste adı seçimi çağırır, **+** seçimine ekler, **…** üye düzenlemeyi açar. Bu Mac’te her proje ve sahne için ayrı saklanır. |
| [Görünürlük ve seçim kilitleri](output/visibility/README.md) | Sahne ağacında gözle bir dalı gizle veya kilitle zeminin yanlışlıkla seçilmesini önle. Editör bu Mac’te her proje sahnesini ayrı hatırlar. İkisini birden sıfırlamak için simgelerin üstündeki sayaca tıkla. |
| [Çerçeve ve yalıtma](output/area/README.md) | Proje sahnesinde **B** ile çerçeve çiz. **Arkadakiler dahil** ile örtülenleri de seç. **I** seçimi ve çocuklarını yalıtır. Tekrar basınca önceki görünümüne dönersin. |
| [Çoklu seçim](output/selection/README.md) | Görünümde ⌘ ile nesnelere, ağaçta Shift ile aralığın sonuna tıkla. Birlikte taşı veya **Ayrıntılar** altında tek bir alanı eşitle. Çizgi farklı değerleri gösterir. ⌘Z tüm sürüklemeyi geri alır. |
| [Çarpışma](output/assembly/README.md) | Aracın yoluna bir küp sürükle. Yeni küpler ve küreler **Sabit** başlar. Eskiler için **Ayrıntılar → Çarpışma** bölümünü kullan. Görünümde **Çarpışma** düğmesi fizik sınırlarını gösterir. |
| [Proje sahneleri](output/workbench/README.md#proje-ve-sahne) | ⌘O ile açık projedeki sahneleri ara. İstediğin satıra tıkla veya Enter’a bas. ⌘⇧P ile Proje Merkezi’ne dön. |
| Oynat ve Çalıştır | **Oynat** açık sahneyi önizler. **Kod → Çalıştır** projeyi kendi oyun koduyla başlatır. |

[![Native Luma Editor içinde 3B görünüm, sahne ağacı, ayrıntılar ve içerik](docs/images/editor.tr.jpg)](output/studio/README.md)

*Hazır sahnede İçerik → Modeller bölümünden şekil, katı model veya [ışık](GUIDE.tr.md#nokta-ve-spot-ışıklar) bırak. ⌘D ile çoğalt, ⌘Z ile geri al, ⌘↩ ile oynat. ⌘⇧P ile projelere dön. [Editör kısayolları](GUIDE.tr.md#luma-editor) · [Uyarlanmış Car Concept](assets/car/LICENSE.md), Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).*

**[Çalışma alanını ayarla](output/studio/README.md)** · ⌘K ile ayarları iki dilde ara. Sahne ağacında bir nesneye çift tıkla, Ayrıntılar’dan malzemesini değiştir. Shift ile başka bir nesneye tıklayarak en yakın sınır köşelerini birleştir. ⇧⌘1 bakışı saklar, ⌘1 geri çağırır. F2 ile seçime ad ver, [ışıkları gölge durumuna göre süz](output/studio/outliner/README.md). Bu değişiklikler örnek sahne düzeninde kalır.

### Sürüş Pisti

[![Regent LX, Luma Metal stüdyosunda](docs/images/regent.jpg)](output/vehicles/regent/metal-hero.png)

**Regent LX · 2001** Luma için modellenmiş, arkadan itişli bir sedan. TypeScript veya Rust ile yeni bir **Regent LX** projesi oluştur. [Damalı sürüş alanı](output/vehicles/index.html#regent-grid) sissiz açılır. Her kare 2 × 2 metredir. **Sahneyi düzenle / main** üzerinden aracı seçip **Stüdyo** düğmesine bas. **Motor**, **Kabin**, **Kesit** ve **Çıplak şasi** görünümlerini dene. **Oynat → Sürücü** ile direksiyonu, hız ibresini ve vites işaretini sürüşte izle. Kamera şasiyle birlikte hareket eder. **Gövde panelleri** ile kaputu, bagajı veya istediğin kapıyı aç.

| [![Regent kabini](docs/images/regent-room.jpg)](output/vehicles/regent/metal-room.png) | [![Motor ve yürüyen aksam](docs/images/regent-chassis.jpg)](output/vehicles/regent/metal-chassis.png) |
| --- | --- |
| [Kabin ve sürüş filmi](output/vehicles/regent/regent.mp4) | [Stüdyo turu](output/vehicles/regent/showcase.mp4) · [Blender'da açma](scripts/vehicles/sedan/README.md#blenderda-açma) |

```sh
npm run sedan:demo -- "../Regent" --lang ts
npm run editor -- --document "../Regent/scenes/main.luma.scene.json"
```

[Araç kılavuzu](scripts/vehicles/sedan/README.md) · [Görüntüler ve deneyler](output/vehicles/regent/README.md) · [TypeScript](scripts/vehicles/regent.ts) · [Rust](scripts/vehicles/regent.rs)

**Sürüş Pisti** iki aracı bir araya getirir. Motor sesi devri, lastik sesi kaymayı izler. Fren ve geri vites lambaları her araçta ayrı çalışır.

| [![Metal üzerinde Kora arazi aracı](docs/images/kora.jpg)](output/vehicles/kora-hero.png) | [![Metal üzerinde Vela GT yol otomobili](docs/images/vela.jpg)](output/vehicles/coupe-hero.png) |
|:---:|:---:|
| **Kora 4×4** · [Arka süspansiyon](output/vehicles/kora-shock.png) | **Vela GT** · [Teker ve fren](output/vehicles/coupe-rim.png) |
| [![Kora yayı, amortisörü, aksı ve salıncakları](docs/images/suspension.jpg)](output/vehicles/kora-back.png) | [![Vela jantı ve fren takımı](docs/images/wheel.jpg)](output/vehicles/coupe-back.png) |

**Yeni proje → Sürüş Pisti** seç. **Sahneyi düzenle / main** ile aç. Bir araç seçip **Stüdyo** ile jantları, direksiyonu ve süspansiyonu incele. **Durdur** ile piste dön. **Oynat** ile başla. W gaz, A ve D direksiyon, S fren ve geri vites. Sol ok fren, sağ ok el freni. Kora'yı sağ şeritteki ıslak zeminde, tümseklerde ve rampada dene.

```sh
npm run vehicle:demo -- "../Pist" --lang ts
npm run editor -- --document "../Pist/scenes/main.luma.scene.json"
```

[Stüdyo filmi](output/vehicles/studio.mp4) · [Pist filmi](output/vehicles/circuit.mp4) · [Çeyrek hızda süspansiyon](output/vehicles/travel.mp4) · [32 sürüş deneyi](output/vehicles/README.md) · [TypeScript](scripts/vehicles/game.ts) · [Rust](scripts/vehicles/game.rs) · [Blender’da araç üretimi](scripts/vehicles/README.md#blenderda-açma)

*Görüntüler Luma'da çizildi. Vela GT, Eric Chadwick'in [Car Concept](assets/vehicles/LICENSE.md) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Kora ve pist Luma için üretildi.*

**Proje Merkezi → Hazır sahneler → Hasar Alanı** içinde üç araç ve 24 düzenlenebilir sahne var. **⌘O** ile `multi`, `vela-multi` veya `kora-multi` aç. **Oynat** düğmesine basıp sekiz kürenin iki yandan çarpmasını bekle. **Gövde izleri** altında bir ize tıklayıp [sacın katlandığı, astarın ve çıplak metalin göründüğü yerleri](output/impact/folds/README.md) incele. Hasarlı gövde parçası başına en fazla 12 iz tutulur. Derin göçüklerde çarpışma sınırı da yerel olarak içeri çekilir.

[Soğutma deneyinde](output/impact/systems/README.md) güncel bir projede `mechanics` aç. **W** ile mavi engele çarpıp gazı basılı tut. Hararet artarken güç düşer. Aracı sıfırla ve aynı çarpmada **W** tuşunu bırak. Bu kez aynı hasar daha yavaş ilerler.

[Rayları ve düşen yükleri](output/impact/playground/README.md) denemek için `left` veya `right` sahnesinde **W** basılı tut. `side`, `roof` ve `glass` otomatik çalışır. **Durdur → Oynat** tüm deneyi başa alır. Eski örneğinde `multi` yoksa **Yeni proje → Hasar Alanı** ile boş bir klasörde proje oluştur.

İki sürüş projesinden birini aç. **⌘O** ile `impact` sahnesini ara ve Enter’a bas. **Oynat** düğmesine basıp çizgili bariyere sür. [Kaputtaki ezikler ve boya aşınması](output/impact/dents/README.md) parça koptuktan sonra da görünür. Kopan parçalar araçlara ve birbirine çarpar. [Kaputu kopsa da çalışan Regent](output/impact/partial-regent-76.png) ile [ağır darbe sonrası motorun durduğu kaydı](output/impact/metal-regent.mp4) karşılaştır. Etrafa bakmak için görünümde [sol tuşla sürükle](output/handling/drag/orbit.mp4). Tekerlekle yakınlaş. **Ayrıntılar → Ortala** ile sürüşü kesmeden bakışı sıfırla. [Hasar modeli](roadmap/VEHICLES.md#r08--çarpışma-hasarı) · [Kare süresi ve direksiyon](output/handling/README.md)

[Camı, farları ve tamponu](output/impact/fracture/README.md) yakından görmek için Regent LX ile yaklaşık 50 km/sa hızda çarp. **C** ile sürücü koltuğuna geç, **R** ile hasarı temizle. Aynı malzeme adlarını kendi modelinde de kullanabilirsin.

[Lastik basıncı, jant hasarı ve rot sapması](output/impact/wheels/README.md) sürüşü etkiliyor. **Oynat** sırasında bir teker seçip değerlerini izle. Kamera menüsünde **Teker → Yandan** ile yere basan kısmı incele. Aynı verileri TypeScript ve Rust oyunlarında kendi uyarılarını göstermek için kullanabilirsin.

### Oyun sahnesini düzenle

**Sahne Atölyesi** mobilyalı bir oda açar. Bir koltuğu taşı, nesneleri grupla, ışıkları değiştir, farkı incele ve kaydet. Editör ve oyun [aynı sürümlü JSON belgesini](scripts/scenes/README.md) kullanır. Kurulumda TypeScript ile `scene.load('main')`, Rust ile `commands.load("main")?` çağır. Kodla eklenen etkileşimler için projeyi çalıştır. [İki hedefteki değişikliği incele](output/scenes/README.md).

### Rıhtım 07

[![WebGPU oyunundan Rıhtım 07, çizgi görünümü](docs/images/pier.jpg)](output/styles/ts/line-street.png)

Kamerayı seç ve **Ayrıntılar → Görsel stil** bölümünü aç. [Aynı sokakta](output/styles/README.md) Standart, Çizgi ve Baskı’yı karşılaştır. Konturu, ton sayısını ve paleti değiştir. Görsel stil kameraya bağlı olduğu için oyun arayüzü okunaklı kalır. [Sahne](scripts/pier/create.mjs) · [Özgün modeller](assets/pier/LICENSE.md) · [Vela GT atfı](assets/vehicles/LICENSE.md)

### Gece Vardiyası · Oda 16

[![Luma’da yağmurlu gece. Yuvarlak pencereden süzülen ışık, yatak, çalışma masası ve kaide üzerindeki zırh.](docs/images/night.jpg)](output/night/README.md)

**[Proje Merkezi → Hazır sahneler → Gece Vardiyası 16](output/night/editor-tr.png)**. **Motor sahneleri** bölümünden seç veya odanın adını ara. Sahne ağacından zırhı seç, konumunu değiştir veya ışıkları ayarla. Kaynak dizininden doğrudan açmak için şu komutu çalıştır.

```sh
npm run editor -- --scene night
```

**⌘↩** ile önizlemeye geç. **WASD** ile yürü, sürükleyerek bak ve nesnelere tıkla. Aynı mekânın dört açısını ve kamera turunu **İçerik → Sahneler** altında bulabilirsin. Önizleme 3.1 arşivi bu sahneden önce hazırlandı.

[48 saniyelik Metal filmi](output/night/night.mp4) · [Metal ve WebGPU kareleri](output/night/README.md) · [Kamera ve netlik](game/night-camera.ts) · [Modeller, kumaş ve ışık](scripts/night/README.md) · [Kaynaklar](assets/night/LICENSE.md)

### İki odayı keşfet

| Bahçe Salonu | Plak Odası |
|---|---|
| [![Dokuma halıya ve yeşil koltuğa düşen gün ışığı](docs/images/loft.jpg)](output/interiors/metal-loft.png) | [![Ceviz kitaplıkların arasında pikap ve deri koltuk](docs/images/listening.jpg)](output/local-shadows/rooms/metal-listening-on.png) |

`npm run editor -- --scene loft` veya `npm run editor -- --scene listening` ile başla. Koltuğu seç, **⌘B** ile dosyasını İçerik’te bul. Bir kopya daha sürükle. İkisinin dönüşüm ve malzeme ayarlarını ayrı ayrı değiştirebilirsin.

Plak Odası’nda **Nokta ışık #L14** satırını seç, **Gölge üret** seçeneğini kapatıp aç. Koltuğun halıya düşen gölgesini izle. Ayrıntılar panelinde ışığın kullandığı yüz sayısını görebilirsin. Oyununda TypeScript ile `shadow: true`, Rust ile `.shadow(true)` kullan. [İki hedefte yan yana incele](output/local-shadows/README.md)

**Yeni proje → İki Oda** yolunu izle veya `npm run room:demo -- "../İki Oda" --lang ts` çalıştır. Rust için `--lang rust` kullan. Yeni klasörde `node luma.mjs run` ile oyunu aç. Güneşi çevir, oda değiştir ve gölgeyi açıp kapat. Esc ile düğmeleri gizle, tıklayarak geri getir.

[TypeScript](scripts/interiors/demo.ts) · [Rust](scripts/interiors/demo.rs) · [Oyun deneyi](output/preview-3/rooms/README.md) · [Metal ve WebGPU görüntüleri](output/interiors/README.md) · [Model kaynakları](scripts/interiors/models.mjs)

### Kıyı Nöbeti’ni oyna

[![Luma’da göl iskelesinde sırt çantalı gezgin ve Çam levhası](docs/images/shore.jpg)](output/trail/README.md)

Ahşap yolu izle, üç işareti bul ve nöbetçiye ulaş. Bu bağımsız TypeScript oyununu motor klasöründen oluştur.

```sh
npm run trail:demo -- "../Kıyı Nöbeti"
cd "../Kıyı Nöbeti"
node luma.mjs run
```

WASD ile yürü, bakmak için sürükle. Levhaya yaklaşınca tıkla. Escape ile mola ver. Oyunu yeniden açtığında son işaretten devam edebilirsin. Mac ve tarayıcı ayrı kayıt tutar.

[Oyun kodu](scripts/trail/src/main.ts) · [Sahne](scripts/trail/src/shore.ts) · [Metal ve WebGPU deneyi](output/trail/README.md)

### Kendi oyununu oluştur

Motor klasöründe başla. Ayrı bir Cargo projesi için `--lang rust` kullan.

```sh
npm run luma -- create "../İlk Işık" --lang ts
cd "../İlk Işık"
node luma.mjs run
```

WASD ile bakır küreyi mavi kareye götür. TypeScript’te `src/main.ts` kaydedildiğinde oyun yenilenir. Rust’ta `src/lib.rs` değişince yeniden derlenir. TypeScript giriş dosyanı şu küçük sahneyle değiştirmeyi dene.

```ts
import type { Scene } from 'luma'

export default function start(scene: Scene) {
  scene.sun()
  scene.ground()
  scene.box({ position: [-1.28, 0.9, 0], size: 1.8, yaw: -0.57 })
  scene.sphere({ position: [1.23, 0.98, 0], size: 1.96 })
}
```

### WebGPU ile çalıştır

WebAssembly hedefini ve eşleşen komut satırı aracını bir kez kur. Son komutu oyun klasöründe çalıştır ve yerel adresi Chrome gibi WebGPU destekli bir tarayıcıda aç.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
node luma.mjs run --platform web
```

| Oyun klasöründe | Sonuç |
|---|---|
| `node luma.mjs diagnose --platform both` | TypeScript hataları, sahne envanteri ve kare görüntüleri. Rust’ta şimdilik derleme denetimi yapılır. |
| `node luma.mjs run --frame-gen` | Uyumlu Mac’lerde [MetalFX ara karelerini](output/metalfx/README.md) açar. Varsayılan kapalıdır. [Oyun güncellemeleri seyrekleşebilir.](output/metalfx/repeat/README.md) |
| `node luma.mjs package` | Yerel imzalı macOS uygulaması ve web paketi. Editör ayrı kalır. |

[Proje yapısı ve paketleme](roadmap/PROJECTS.md) · [Rust oyunu](games/amber/README.md) · [Oynanabilir menü örneği](output/ui/README.md)

## Geliştirici önizlemesi 3

**[3.1 sürüm notları](output/preview-3/update/README.md)** · Editör, her lambanın gölge durumunu ve mobilyasız iki odanın içeriden önizlemesini gösterir. Beş oyunun kaynak dosyaları aynı kaldı.

[WebGPU araçlarını kurduktan](#webgpu-ile-çalıştır) sonra Git deposunun kökünde çalıştır. Apple Silicon paketi geçerli Git kaydından üretilir. Kaydedilmemiş yerel değişiklikler dışarıda kalır.

```sh
npm run preview:doctor
npm run preview -- "../Luma Releases"
```

**Luma-0.1.0-preview.3.1-macos-arm64** klasörünü aç. Düzenlemeden önce `node verify.mjs` çalıştır. `Mac` içindeki **Luma Editor** veya **Kıyı Nöbeti** uygulamasını aç. Beş web sürümünü denemek için `node start.mjs` kullan. `Games` içindeki düzenlenebilir oyunlar yanlarındaki `Engine` klasörünü kullanır. Mac uygulamaları yerel imzalıdır. Apple noter onayı yoktur.

[Önizleme 3 deneyleri](output/preview-3/README.md) · [Önizleme 2 arşivi](output/preview-2/README.md) · [Proje merkezi deneyleri](output/project-center/README.md) · [İlk önizleme arşivi](output/preview/README.md) · [Kurulum ve tuşlar](scripts/preview/files/README.md) · [Derleme ve denetim](roadmap/PROJECTS.md#j07--geliştirici-önizlemesi)

## Bir kare nasıl oluşur?

| | | |
|:---:|:---:|:---:|
| [![Turnaların gölete yansıması](src/editor/previews/flight.jpg)](game/flight.ts) | [![Gün batımında kayalık koy](src/editor/previews/sea.jpg)](game/sea.ts) | [![Taş merdivendeki gezgin](src/editor/previews/walk.jpg)](game/walk.ts) |
| [İskelet animasyonu](output/animation/README.md) | [Dalga ve kıyı](output/sea/README.md) | [Karakter hareketi](output/character/README.md) |

1. **Oyun kodu** [TypeScript sahnesini](ts/engine.ts) günceller veya [Rust komutları](src/game.rs) üretir. Mac’te JavaScriptCore ve tarayıcıda JavaScript, değişiklikleri kare başına tek pakette iletir.
2. **Benzetim** [Rapier fiziğini](output/physics/README.md), animasyonu ve [mekânsal sesi](output/sound/README.md) ilerletir. Aynı modeli kullanan nesneler geometriyi paylaşır. Her birinin animasyon saati ayrıdır.
3. **Çizim** iki hedefte de [aynı Rust çizicisini](src/renderer.rs) ve WGSL programlarını kullanır. Kademeli gölgeler, dolaylı aydınlatma, ekran uzayındaki efektler ve yerel yansımalar aynı sahneden hesaplanır. Quality profili istenen çözünürlüğü korur.
4. **Tanı araçları** geliştiricilere ve yapay zekâ ajanlarına [API tiplerini](output/diagnostics/capabilities.json), [sahne raporlarını](output/diagnostics/README.md) ve [model sorunlarını](output/models/README.md) gösterir. [Salt okunur MCP](scripts/mcp/README.md) yalnız paylaştığın editör sahnesine veya tek projenin mevcut raporlarına bağlanır. Görüntü ayrıca istenir.

**Animasyon örneği** · [İki gezgin, tek iskelet](game/animator.ts). Gezginlerden biri yürümeyi kesip el sallarken diğeri bekliyor. [Metal ve WebGPU görüntülerini karşılaştır](output/animator/README.md).

## Katkıda bulun

Başlangıç oyununu farklı bir Mac’te dene, aynı sahneyi Chrome ile karşılaştır veya hatalı çizilen küçük bir glTF örneği paylaş. Donanımını, çalıştırdığın komutu ve beklediğin sonucu belirt. Yalnızca dağıtım hakkına sahip olduğun dosyaları ekle.

[İş kaydı aç](https://github.com/LeatherFire/custom_game_engine/issues/new) · [Katkı rehberi](CONTRIBUTING.md) · [Mimari](ARCHITECTURE.md) · [Ayrıntılı kılavuz](GUIDE.tr.md) · [Özellik karşılaştırması](roadmap/unreal/README.md)

## Lisans

Luma kaynak kodu [MPL 2.0](LICENSE) ile lisanslanır. MPL kapsamındaki kodu içermeyen ayrı oyun dosyaları kendi lisansını koruyabilir. Luma’yı dağıtırken kapsama giren kaynak dosyalarına, değişikliklerinle birlikte erişim sağla. [Bildirim](NOTICE) · [Mozilla’nın açıklamaları](https://www.mozilla.org/en-US/MPL/2.0/FAQ/)

[Örnek varlıklar](assets/LICENSE.md) · [Model kaynakları](output/models/sources.md) · [Malzeme deneyleri](output/scattering/README.md) · [Üçüncü taraf bildirimleri](licenses/) · [AgX atfı](src/screen/display.wgsl)
