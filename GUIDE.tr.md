# Luma

Luma bir çalışma adı. Rust ve wgpu ile yazılan motor, aynı TypeScript oyununu macOS'ta Metal, tarayıcıda WebGPU üzerinde çalıştırıyor. Varsayılan **Quality** profili çizim çözünürlüğünü otomatik olarak düşürmüyor.

[V2 değerlendirmesi](roadmap/V2.md) · [Canlı oynanış süreleri](output/live/index.html) · [Unreal karşılaştırması](roadmap/index.html#sample) · [Durum ve öncelikler](roadmap/unreal/README.md) · [V2 başlangıç ölçümleri](output/v2/README.md) · [Yol haritası](ROADMAP.md) · [Etkileşimli iş ağacı](roadmap/index.html) · [Mac uygulamasını oluşturma](#mac-uygulamasını-oluşturma) · [Karşılaştırma galerisi](output/compare.html) · [Ölçümler](#performans-ve-platform-karşılaştırması)

## Geliştirici önizlemesi 3

[3.1 güncellemesi](output/preview-3/update/README.md) ile hazır sahnede bir lambayı seçip **F2** ile adlandırabilir, gölge durumuna göre arayabilirsin. [Üçüncü önizleme](output/preview-3/README.md), [İki Oda](#bahçe-salonu-ve-plak-odası), gelişmiş editör ayarları ve [salt okunur MCP](scripts/mcp/README.md) bağlantısını içerir. [İlk paket](output/preview/README.md) ile [proje merkezi ve MetalFX gelen ikinci paket](output/preview-2/README.md) arşivdedir. Elinde [önizleme](scripts/preview/files/README.md) varsa ZIP’in tamamını aç. Mac klasöründeki **Luma Editor** ile proje açabilir veya hazır bir sahneye geçebilirsin. **Kıyı Nöbeti** ile **İki Oda** ve **First Light** oyunlarının TS ve Rust sürümlerini ayrı açabilirsin. WebGPU için `Play Web.command` veya `node start.mjs` kullan. Oyunun kaydı için aynı portu kullan. Başka bir önizleme zaten açıksa onu kapat veya farklı bir port seç.

Arşivi üretmek için Apple Silicon üzerinde [geliştirme araçlarını](#geliştirme) ve WebAssembly hedefini kur. Git deposunun kökünden başla.

```sh
npm run preview:doctor
npm run preview -- "../Luma Releases"
cd "../Luma Releases"
shasum -a 256 -c Luma-0.1.0-preview.3.1-macos-arm64.zip.sha256
cd Luma-0.1.0-preview.3.1-macos-arm64
node verify.mjs
```

Kaynak kimliği ve araç sürümleri `VERSION.json` içinde. Klasörü başka yere taşırken Engine ve Games yan yana kalmalı. Yeni kopyada önce `cd Engine` ve `npm ci` çalıştır. Ardından aşağıdaki komutları kullanabilirsin. Örnek projelerdeki değişiklikleri görmek için oyun dizininde `node luma.mjs run` çalıştır. Paketteki hazır uygulamalar kendiliğinden değişmez.

## Kendi oyununu oluştur

[Geliştirme araçlarını kurduktan](#geliştirme) sonra motor dizininde başla. `--lang rust` aynı başlangıç oyununu Rust ile oluşturur.

```sh
npm run luma -- create "../Işık İskelesi" --lang ts
cd "../Işık İskelesi"
node luma.mjs run
```

WASD ile küreyi mavi kareye götür. Esc ile çık. `node luma.mjs run --platform web` yerel tarayıcı adresini verir. `node luma.mjs diagnose --platform both` proje tanılarını, `node luma.mjs package` Mac uygulamasını ve web klasörünü üretir. TS’de `src/main.ts`, Rust’ta `src/lib.rs` dosyasını değiştir. Örnek sahne listesi aynı kalır.

[Proje biçimi, lisanslar ve komutlar](roadmap/PROJECTS.md) · [İki oyun ve dört dağıtımın deneyi](output/projects/README.md) · [Ertelenen ikinci Mac doğrulaması](output/projects/README.md#tekrarlama-ve-temiz-cihaz)

## Kıyı Nöbeti

Motor dizininde oyunu oluştur. Oyun kendi kaynaklarını, varlıklarını, izinlerini ve `Game.json` dosyasını alır. Aynı konumu iki kez seçersen mevcut oyun korunur.

```sh
npm run trail:demo -- "../Kıyı Nöbeti"
cd "../Kıyı Nöbeti"
node luma.mjs run
```

**Yola çık** ile başla. W ile Çam levhasına yaklaş. Levhaya tıkla veya **İşareti kaydet** düğmesini kullan. İlk köşede sola dön, Dalga levhasından sonra sağdaki iskeleyi izle. Güneş levhasında nöbetçi seni selamlar. Bakmak için sürükle. **Esc** mola verir, **Tab** ve **Enter** düğmeleri seçer. Mac’te uygulamayı ⌘Q veya pencerenin kapatma düğmesiyle kapat. Yeniden açınca **Devam et** son işarete döner. **Baştan başla** onay ister.

WebGPU için `node luma.mjs run --platform web` çalıştır ve yazılan adresi aç. Tarayıcıda kaydı görmek için aynı profil, protokol, alan adı ve portu kullan. Geliştirme sunucusu varsayılan portu oyun kimliğinden seçer. `--port` ile başka bir port seçersen orada ayrı bir kayıt oluşur. Mac ile web arasında eşitleme yok.

### İlerlemeyi kendi oyununda sakla

Aşağıdaki örneği yeni TypeScript projesinde `src/main.ts` içine koy. Önceki şablonu kullanıyorsan [karakter dosyasını ekle](roadmap/PROJECTS.md#oyuncunun-ilerlemesi). Bir kez tıklayınca karakterin ulaştığı zemin konumu saklanır. Kendi oyununda kayıt biçimini ve değer aralıklarını denetle. Ekranın tıklanan noktasını kaydetmek istersen `scene.pick()` ile ayrıca seçim yapman gerekir.

```ts
import type { Scene, Vec3 } from 'luma'

export default function start(scene: Scene) {
  const record = scene.save.read()
  const valid = record?.version === 1 && typeof record.x === 'number' &&
    typeof record.z === 'number' && Math.abs(record.x) <= 8 && Math.abs(record.z) <= 8
  const position: Vec3 = valid ? [Number(record.x), 0, Number(record.z)] : [0, 0, 0]
  scene.ground({ body: 'fixed', size: 20 })
  const hero = scene.character({ position })
  scene.onUpdate(({ input }) => {
    const [x, , z] = hero.position
    if (input.clicked && hero.grounded && Math.abs(x) <= 8 && Math.abs(z) <= 8 &&
        scene.save.status !== 'invalid' && (!record || valid)) {
      scene.save.write({ version: 1, x, z })
    }
  })
}
```

`hero.position` önceki fizik adımındaki ayak konumudur. `hero.distance` çarpışmadan sonra kat edilen yatay mesafeyi metre olarak verir. `hero.grounded` zemin temasını bildirir. `hero.reset([0, 0, 0])` aynı karakteri ve kamerasını taşır, mesafeyi sıfırlar. Eski `scene.character()` çağrıları da çalışır.

| `scene.save.status` | Oyun ne yapabilir? |
|---|---|
| `empty` | Başlangıç değerlerini kullan. |
| `ready` | `read()` ile son başarılı kaydın yeni bir kopyasını al. |
| `pending` | İşlem sonucu için sonraki kareyi bekle. `read()` önceki kaydı döndürür. |
| `invalid` | Kaydı koru. Üzerine yazmadan veya `clear()` çağırmadan önce oyuncuya sor. |
| `unavailable` | Kalıcı kayıt olmadan oyna. AI02, editör ve örnek görüntüleyici oyun kaydına dokunmaz. |
| `error` | Yazma veya silme başarısız oldu. Oyuncuya bildir. Önceki kayıt korunur. |

Tek kaydın üst sınırı UTF-8 ile 16 KiB, iç içe veri sınırı 32 düzeydir. Düz bir JSON nesnesi kullan. `undefined`, döngü, metot, özel erişimci, `NaN` veya sonsuz değerler hata verir. Aynı karede son istek geçerlidir. `clear()` yalnız bu oyun kimliğinin kaydını siler. Sıcak yenileme için `scene.state` kullan. Oyun kaydı yereldir, gizli bilgi saklama. Ayrı oyunlar için ayrı `Game.json` kimliği seç.

[İki hedefte yürüyüş ve kayıt testleri](output/trail/README.md) · [Oyun kodu](scripts/trail/src/main.ts)

## Oyun menüsüyle başla

[Fener Rotası](output/ui/README.md) menüyü, ayarları, kaydırılabilir listeyi ve puan göstergesini aynı oyunda birleştirir. Motor dizininde yeni bir klasör seç. Rust için `--lang rust` kullan.

```sh
npm run ui:demo -- "../Fener Rotası" --lang ts
cd "../Fener Rotası"
node luma.mjs run
```

Tab ve Enter ile menüde gezin. WASD ile küreyi sür, üç altın küpü topla. Escape ile duraklat. [İki dilde arayüz ekleme](roadmap/UI.md#kendi-oyununa-başlangıç-menüsü-ekle) · [TS kaynağı](scripts/ui/demo.ts) · [Rust kaynağı](scripts/ui/demo.rs)

## Kaldığımız yerden devam

**[Sahne ve hata raporu](output/diagnostics/index.html)** · `npm run diagnose -- game/main.ts` bir Metal karesi ve sahne envanteri üretir. `--platform both --watch` ile değişiklikleri Metal ve Chrome’da izle. [Kullanım ve sınırlar](output/diagnostics/README.md) · [TypeScript yetenekleri](output/diagnostics/capabilities.json) · [Bağımsız proje tanıları](roadmap/PROJECTS.md#tanıyı-oku)

**[Dış modelleri karşılaştır](output/models/index.html)** · [12 modelin sonuçları](output/models/README.md) · [Kaynak ve lisanslar](output/models/sources.md). Kendi modelini doku ve tamponlarıyla `assets/` altına koy. `npm run --silent model:check -- assets/sample.glb` komutunda yolunu kullan. JSON raporunda sorunlu alan ve düzeltme önerisi yer alır.

**[Renkli ışık geçirgenliği](output/scattering/README.md)** · `KHR_materials_diffuse_transmission` içeren glTF dosyasını normal model olarak yükleyin. Arkadan gelen ışık, malzemenin renk ve miktar dokularını kullanır. Hacim varsa kalınlık ve sönüm de hesaba katılır. Etkin emisyon veya vernikle aynı malzemede kullanılamaz. [Önceki ve yeni görüntüleri karşılaştırın](output/scattering/index.html). [Q03 kaynaklarını](output/models/README.md#tekrarlama) hazırladıktan sonra `npm run test:scattering` ile iki hedefte deneyi tekrarlayabilirsiniz.

**[Kehribar · Rust ile ilk bağımsız oyun](games/amber/README.md)** · Mac’te `cd games/amber && cargo run --release --locked` ile aç. WASD ile beş taşı topla. Depo kökünde `npm run game:package` Mac uygulamasını ve web dağıtımını hazırlar. [İki dilin kontrolü](output/rust-game/README.md) · [Sahne tanıları](roadmap/DIAGNOSTICS.md) · [Teknoloji takibi](roadmap/TECH-WATCH.md)

[İki dilli native editör](#luma-editor), [Orman Gölü](#orman-gölü), [Orman Nehri](#orman-nehri), [Ege Koyu](#ege-koyu) ve [Açık Okyanus](#açık-okyanus) hazır. [Dört su sahnesini karşılaştır](output/water/index.html) veya [ölçümleri incele](output/water/README.md). [Dağ Vadisi](#dağ-vadisi) ve [kıyı yerleşimi](output/contact/README.md) hazır. [Sabit model LOD’u](output/static-lod/README.md) ilk iki modelde ölçüldü. [Bölgesel yükleme](output/streaming/README.md) vadide çalışıyor. [100 km’de kamera hareketi](output/distance/README.md) ölçüldü. [Rapier ve Jolt ölçümleri](output/physics/index.html) hazır. [Fizik Atölyesi](#fizik-atölyesi) ile sert temaslı Rapier 3D kullanılabilir. [Turna Göleti](#turna-göleti) glTF iskelet animasyonunu, klip geçişlerini ve [konuma bağlı sesi](output/sound/README.md) gösteriyor. [Sahne değişimi ve sesin devamı](output/sound/lifecycle/README.md) iki platformda sınandı. [Luma ve Three.js karşılaştırmasında](output/capabilities/index.html) üç kullanım örneği ve [58 özelliğin kanıtları](output/capabilities/README.md) var. [Giriş Deneyi](#giriş-deneyi) ile fare ve klavye ortak TypeScript üzerinden çalışıyor. [Otomobilde parça seçimi ve boya](#otomobilde-parça-seçimi-ve-boya) hazır. [Çam Geçidi](#çam-geçidi) ile yürüyüşü ve takip kamerasını deneyebilirsiniz. [U04](roadmap/PARITY.md) ile tek çağrıda karakter ve takip kamerası kullanılabilir. Tarayıcı oyun hedefi olarak kalacak. UE5 ve M1 doğrulamalarını daha sonra ele alacağız.

[İş ağacını](roadmap/index.html) yerel klasörde tarayıcıyla açın. Her işin kabul koşuluna, ön koşullarına ve varsa kanıtlarına gidebilirsiniz. **Yeni sohbette devam** düğmesi, o anki sıraya göre bir metin hazırlar. Aynı klasörde `npm run roadmap:next` de çalışır. GitHub üzerinden [yazılı planı](ROADMAP.md) okuyabilirsiniz.

İşleri [tek kayıtta](roadmap/plan.mjs) güncelleyin. `npm run roadmap` sayıları, ağacı ve devam metnini yeniler. `npm run check` kayıtların tutarlılığını, kanıt dosyalarının varlığını ve üretilen dosyaların güncelliğini denetler. Görsel kabul için ayrıca görüntüleri inceleyin.

## Proje merkezi

`npm run editor` ya da **Luma Editor.app** ile açın. **Yeni proje** (⌘N) için bir şablon, dil, ad ve üst klasör seçin. **İlk Işık** ile hareket eden bir küre, **Fener Rotası** ile görevler ve menü gelir. **İki Oda** ile kamerayı, güneşi ve lambaları kontrol edebilirsiniz. **Sahne Atölyesi** sürümlü bir oda, **Sürüş Pisti** iki araçlı bir deneme alanı oluşturur. Bu beş şablona ek olarak **Regent LX** ile damalı alan, **Rıhtım 07** ile çizgi görünümlü bir sahil sokağı oluşturabilirsiniz. Bu yedi şablon hem TypeScript hem Rust destekler. **Kıyı Nöbeti** karakter, ses ve kayıt içeren bir TypeScript oyunudur. Klasör zaten varsa editör durur ve içindekileri korur.

1. **Proje aç** (⌘O) ile `Game.json` içeren klasörü seçin veya pencereye bırakın. Son projeleri arayabilir, sabitleyebilir ya da dosyaları koruyarak listeden çıkarabilirsiniz. Taşınan klasörü aynı oyun kimliğiyle yeniden bulun.
2. Kaynağını bildiğiniz projelere oturum için güvenin. Oyun kodu ve Cargo betikleri Mac üzerinde çalışır. Projeyi listede görmek kodu çalıştırmaz.
3. **Mac** veya **WebGPU** seçin ve oynatın. Oyun ayrı bir pencerede veya yerel tarayıcı sekmesinde çalışır. **Durdur** ile oturumu kapatın. TypeScript için `src/main.ts`, Rust için `src/lib.rs` dosyasını **Kod** ile düzenleyin. Harici editörünüzü de kullanabilirsiniz. Mac’teki TypeScript oyuncusu çalışırken değişiklikleri yeniler. Rust yeniden derlenir.
4. **İkisi → Tanı al** ile AI02 kayıtlarını açın. TypeScript’in son denemesine ait Metal ve WebGPU karelerine tıklayarak Finder’da gösterin. Rust tanısı derlemeyi kontrol eder. **İkisi → Paketle** Mac uygulaması ve web dizinini projenin `dist/` klasöründe oluşturur. İki hedef birlikte seçiliyken oynatmak Mac’i açar.
5. Projede **Sahneyi düzenle / main** ile seçilen belgeyi açın. Yeni bir belge oluşturmak için **Yeni sahne** kullanın.
6. **Hazır sahneler** ile editör çalışma alanına geçin. **⌘⇧P** ile merkeze dönün. Merkez açıkken sahne durur. **Esc** ile geri dönebilirsiniz. Sahneye ekledikleriniz düzenleme kaydında saklanır. Bağımsız oyunun kaynağına aktarılmaz.

Arşivdeki Önizleme 3.1, daha önce proje listesi oluşturmamış kullanıcılara beş örneği ilk açılışta gösterir. Mevcut bir listeniz varsa **Proje aç** ile `Games` içindeki oyunun klasörünü seçin. Paketli önizlemede **Ayarlar → npm bağımlılıklarını kur** ve **Kurulumu denetle** ilk geliştirme adımlarıdır. Editörü taşıdıysanız aynı ekrandan güvenilir motor klasörünü seçin. Oyun projesinin bağlandığı motorla eşleşmesi gerekir. [J06 kararı](roadmap/PROJECTS.md#j06--c-seçeneği-native-proje-yöneticisi) · [Doğrulama](output/project-center/README.md)

## Kaynak, giriş ve harita

**Hazır sahneler** içinden Regent LX, Sürüş Pisti, Rıhtım 07 veya Sahne Atölyesi seçildiğinde ilk açılışta `~/Luma Projects/Samples` altında bir TypeScript projesi oluşturulur. Aynı karta yeniden basınca düzenlediğiniz dosyalar açılır. Dil, ad ve konum seçmek için **Yeni proje** kullanın. İşlemler [yerel proje merkeziyle](output/workbench/README.md) yapılır.

- **Kod** ile `src/main.ts` veya `src/lib.rs` açın. **+** ile dosya ekleyin. ⌘F ile arayın, ⌘J ile tamamlama isteyin ve F12 ile tanıma gidin. ⌘S ile kaydedin. Dil servisi yalnız güvendiğiniz projede çalışır. Rust için `rustup component add rust-analyzer rust-src` gerekir. Proje kodunu çalıştırmak için **Kod → Çalıştır** kullanın. Yerleşik sahnelerin motor kaynağı salt okunur.
- **Proje → Girdiler** üzerinden tuş, düğme, eksen ve ölü bölgeyi `Game.json` içine kaydedin. **+ Sürüş**, daha önce ayarladığınız tuşları koruyarak eksik araç eylemlerini ekler. [Eylem örneği](roadmap/PARITY.md#u06--adlandırılmış-eylemler) ile `input.pressed('reset')`, `held`, `released` ve `value` çağrılarını kullanın. Tuş ipuçları için TS’de `input.bindings('steer')`, Rust’ta `input.bindings("steer")` geçerli atamaları verir. Düzeni kaydedince açık oyunu yeniden başlatın. Sahne değiştirmek için menü veya kart kullanın.
- **İçerik → PCG** içinde bir alan veya çizgi çizin. [Kuralı önizleyip](output/workbench/pcg-tr.png) model, ağırlık, tohum, aralık, eğim, yüzey ve engelleri değiştirin. **Uygula** sonucunu tek seferde geri alabilirsiniz. Grubu seçerek yeniden üretin veya **Tek tek düzenle** ile kuralı ayırın.
- **Kamera → Görsel stil** ayarında [Standart, Çizgi ve Baskı](output/styles/README.md) arasından seçim yapın. Rıhtım 07’de sıcak gök ve soğuk gölge paletini değiştirmeyi deneyin.
- Kamera ve sahne sabitleşince tam kalite görüntü **Beklemede** kalır. **Ayarlar → Kalite → Sürekli çizim** bunu kapatır. Oynat ve hareketli stüdyo canlı kalır. **Performans → Grafiği tut** ile son 240 karenin grafiğini sabitleyin. Fareyi bir sütunun üzerine getirin. Turuncu bölüm yeni çizim yüzeyini beklerken, mavi bölüm kareyi hazırlayıp sunarken geçen süreyi gösterir. **Canlıya dön** güncel ölçümleri açar. [Kare süreleri ve doğrulama](output/handling/README.md)

## Proje sahnesi ve sürüş

### Sahneye engel ekleme

1. **Hazır sahneler → Regent LX** ile `main` belgesini açın. Düzenleme görünümünde **İçerik → Küp** öğesini aracın önündeki zemine sürükleyin. İlk konumları değiştirmediyseniz bir metrelik küp için **Ayrıntılar → Dönüşüm → Konum** alanına sırayla `-2.33`, `0.5`, `-5` yazabilirsiniz.
2. **Çarpışma → Sabit** aracı durdurur. **Dinamik** darbeyle hareket eder. **Kapalı** yalnızca görünür. Eski sahnede çarpışmasız nesneleri bulmak için **Sahne ağacı → Çarpışma → Çarpışma kapalı** seçin. Nesneye tıklayıp **Sabit** seçin. Model için çarpışma kutusunun boyutlarını ayrıca girin.
3. 3B görünümdeki **Çarpışma** düğmesini açın. Yeşil çizgiler sabit, mavi çizgiler dinamik gövdeleri, mor çizgiler aracın şasi sınırını gösterir. Sarı seçim işareti tek başına fizik gövdesi olduğunu göstermez.
4. **Oynat** ile W tuşunu basılı tutun. **Durdur** düzenleme kamerasına ve seçtiğiniz nesneye döner. ⌘Z ile değişikliği geri alın veya ⌘S ile inceleyip kaydedin. [Metal ve WebGPU sürüş deneyi](output/assembly/README.md).

**İçerik** içinde klasörü seçip dosya adını arayın. Kartın üstünde bekleyince modelin büyütülmüş geometrisini, tam yolunu ve sahnedeki kullanım sayısını görebilirsiniz. Sağ tıkla dosya yolunu kopyalayın. Sahne ağacında sağ tıkla nesneye odaklanın, adını değiştirin veya çoğaltın.

### Bağlantılı nesne şablonları

Bir oturma grubunu, dükkân cephesini veya pist bariyerlerini aynı projenin farklı sahnelerinde kullanabilirsin. Bir **proje sahnesini düzenleme modunda** aç. Örnek olarak Regent LX'in `impact` sahnesindeki üç sabit küpü [bir kuralla](#kurala-göre-seçim) seçebilirsin.

1. **İçerik → Şablonlar → + Seçimden** yolunu aç. Ad olarak `Stops` yaz ve **Oluştur**’a bas. Şablon adı harf veya rakamla başlar, 1–80 ASCII harf, rakam, `-` veya `_` içerir. Alt nesneler kendiliğinden dahil olur. Birden çok ayrı dal seçtiysen editör konumlarını koruyarak bunları bir grup altında toplar.
2. Şablon dosyası hemen oluşur. Açık sahnedeki bağlantıyı da saklamak için sahneyi kaydet. **⌘O** ile aynı projenin `main` sahnesini aç. **İçerik → Şablonlar** içindeki kartı zemine sürükle. Karta tıklarsan editör görünüm merkezini kullanır. Kartın sayacı bu sahnedeki bağlı örnekleri gösterir.
3. Bir parçanın rengini veya boyutunu değiştir. Bu düzenleme önce yalnızca seçtiğin örnekte kalır. Ana şablonu değiştirmek için **Ayrıntılar → Kaynağa aktar** yolunu kullan. Satırları inceleyip **Kaynağı kaydet**’i seç. Grup kökünün dışarıdaki üstü, konumu, dönüşü ve ölçeği o yerleşime aittir.
4. Diğer örneği veya bir alt parçasını seç. **Değişiklikleri gör** ile önizlemeyi aç. Birden fazla örnek varsa **Bu sahnedeki tüm örnekler** kutusunu da seçebilirsin. Mavi satırlar kaynaktan gelenleri, yeşiller yerel düzenlemeleri, sarılar çakışmaları gösterir. Aynı alan iki tarafta değiştiyse soldaki yerel değer korunur. **Güncellemeyi uygula** bir sahne işlemidir. **⌘Z** ile geri alabilir, **⌘⇧Z** ile yineleyebilirsin.
5. Bağımsız bir kopya için örneği seçip **Bağı kopar**’a bas. Sahnedeki nesneler ve kimlikler korunur. Kaynak dosyasını kaldırırsan kaydedilen nesneler çalışır. Bağlantıyı kullanmak için dosyayı aynı adla geri getirip **Yenile**’ye bas.

**Kayıt sınırı.** Ana kaynağı kaydetmek diskteki `prefabs/Stops.luma.prefab.json` dosyasını değiştirir. Sahne geçmişi bu dosyayı geri almaz. Kaynağı ve etkilenen sahneleri sürüm denetimine birlikte ekle. Kapalı sahnelerin içeriği kendiliğinden değişmez. Şablon içindeki bir parça gizli, kilitli veya yalıtım dışındaysa önce erişimi aç. Kamera, güneş, etkin dağıtım kuralları ve iç içe şablonlar bu sürümde desteklenmez.

[Metal görüntüleri ve deneme adımları](output/prefabs/README.md)

### Kurala göre seçim

Regent LX’te üç sabit bariyeri birlikte düzenlemek için **Sahneyi düzenle → impact** sahnesini açın. **Sahne ağacı** aramasının yanındaki yer imine tıklayın.

1. **Kurallar → Yeni kural** yolunu izleyin. Adına “Sabit bariyerler” yazın.
2. **Tür → Küp** ve **Çarpışma → Sabit** seçin. Damalı zemin bir model olduğu için sonuçlara girmez. **Önizleme** üç bariyer gösterir. Önceki seçiminiz hâlâ geçerlidir.
3. **Seç** bu üç nesneye geçer. **Seçime ekle** önceki seçimi de korur. **Kuralı kaydet** koşulları bu Mac’te, bu proje ve sahne için saklar. Seçimi uygulamadan da kaydedebilirsiniz.
4. Bir bariyeri çoğaltıp yer imindeki **Kurallar** sekmesine dönün. Kural adına tıklayınca dördü birlikte seçilir. **+** ile seçime ekleyin. **···** ile önizleyin, adı veya koşulları değiştirin ya da onayla silin. Menüyü kapatıp aynı belgede yeniden açtığınızda taslak korunur. Kural formunda **Geri** taslağı bırakır.

Doldurduğunuz bütün koşullar birlikte geçerli olur. **Ad / Kimlik** alanına yazdığınız ifade, adın veya kalıcı kimliğin içinde aranır. Örneğin `stop` ve `STOP` aynı sonuçları verir. **Üst nesne** o nesnenin bütün alt dallarını tarar, kendisini dışarıda bırakır. Aynı adlı iki dalı kimlikleriyle ayırt edebilirsiniz. Yeni bir dala bağlı kuralı saklamak için önce sahneyi kaydedin.

**Tüm ışıklar** güneşi, nokta ve spot ışıklarını kapsar. **Çarpışma → Kapalı** yalnız çarpıştırıcısı olmayan geometrileri gösterir. **Şasi** araçları bulur. Ad aramasını temizlemek veya türü **Tümü** yapmak ilgili koşulu kaldırır. Tamamen boş kural seçilemez ve saklanamaz.

Sayıdaki ilk değer seçilebilen, ikincisi eşleşen nesne sayısıdır. Gizli, kilitli ve yalıtım dışındaki nesneler atlanır. Üst nesne silinmişse veya seçilebilen sonuç yoksa önceki seçim korunur. Sadece elle belirlediğiniz nesnelere dönmek için **Listeler** sekmesini kullanın. [Görüntülü örnek](output/rules/README.md).

### Kayıtlı seçimler

1. **Regent LX → Sahneyi düzenle → main** içinde kamera ve aracı birlikte seçin. **Sahne ağacı** aramasının sağındaki yer imi simgesini açın.
2. **Seçime ad ver** alanına “Sürüş kontrolü” yazıp **Kaydet**’e basın. Başka bir nesneye geçin. Yer imini tekrar açıp liste adına tıklarsanız kamera ve araç seçilir. Yanındaki **+** mevcut seçiminize bu nesneleri ekler.
3. Listeye güneş eklemek için önce güneşi seçin. Yer imini açın ve listede **… → Seçilileri ekle**’yi kullanın. **Seçilileri çıkar** seçili üyeleri, **×** yalnız o satırı çıkarır. **Adı değiştir** ve onay isteyen **Listeyi sil** de buradadır. Son üyeyi kaldırmak için listeyi silin. Nesneler sahnede kalır.

Bir satırdaki **2/5** beş üyeden ikisinin seçilebildiğini gösterir. Gizli, kilitli, silinmiş veya yalıtım dışında kalanları **…** ile görebilirsiniz. Hiçbiri erişilebilir değilse elinizdeki seçim korunur. Nesne aynı kimlikle geri geldiğinde tekrar seçilebilir. Altı veya daha fazla listeniz varsa isimle arama açılır.

Listeler bu Mac’te proje klasörü, proje kimliği ve sahneye göre saklanır. Yeni bir nesne eklediyseniz kalıcı olması için sahneyi de kaydedin. Liste düzenlemeleri sahne geçmişine girmez. **Görünüm** sayacını sıfırlayınca sadece göz ve kilit ayarları temizlenir. [Örnek görüntüler](output/sets/README.md).

### Görünürlük ve seçim kilitleri

Örneğin Regent LX’in etrafına engel yerleştirmek için **Sahne ağacı → Damalı zemin** satırındaki kilide tıklayın. Zemin tıklamayla veya çerçeveyle seçilmez. İçerikten sürüklediğiniz küpü hâlâ üzerine bırakabilirsiniz. Aracın altına ulaşmak için **Regent LX** satırındaki gözü kapatın. Araç sahne ağacında kalır. Yeniden göstermek için aynı göz simgesine tıklayın.

- Bir grubu gizlemek veya kilitlemek alt nesneleri de etkiler. Soluk simgenin üzerine gelerek ayarın hangi üst nesneden geldiğini görebilirsiniz. Önce o satırdaki ayarı kaldırın. Çocuğa ayrıca verdiğiniz ayarlar korunur.
- Birkaç nesneyi birlikte seçip ağaç başlığındaki aşağı oku açın. **Seçimi gizle** veya **Seçimi kilitle** ile hepsini tek seferde değiştirin. **Gizlenenleri göster** ve **Tüm kilitleri aç** ayrı çalışır.
- İkisini birlikte temizlemek için sağ üstte **Görünüm** yazısının yerinde beliren oklu sayaca tıklayın. Sayı, alt nesneler dahil gizli ve kilitli durumların toplamıdır. Hem gizli hem kilitli nesne iki kez sayılır. Sayacın üzerinde bekleyince dağılımı görürsünüz.

Tercihler bu Mac’te proje klasörüne, proje kimliğine ve sahneye göre otomatik saklanır. **I** ile yalıtımdayken değiştirdikleriniz o yalıtım bitince geri alınır. **Oynat** tam sahneyi kullanır. Seçim kilidi üst nesneyi taşımayı veya silmeyi engellemez. Işık simgesini gizlemek aydınlatmayı değiştirmez. [Örnek görüntüler](output/visibility/README.md).

### Çerçeveyle seçim ve yalıtma

**Proje Merkezi → Hazır sahneler → Regent LX** veya **Sahne Atölyesi** projesini düzenleme görünümünde açın. Araçlar 3B görünümde **Çarpışma** düğmesinin yanında yer alır. Dar pencerede simgelerin üzerinde bekleyerek adlarını görebilirsiniz.

1. **B** tuşuna basın veya **Çerçeve** düğmesini seçin. Sol tuşla [bir dikdörtgen çizin](output/area/frame.png). Bıraktığınızda tamamen çerçevenin içinde kalan görünür nesneler seçilir. Araç bir kez çalışır. **Esc** çizimi iptal eder.
2. Bir nesne diğerini tamamen örtüyorsa **Yalnız görünür** düğmesine tıklayıp **Arkadakiler dahil** moduna geçin. [Aynı alanı](output/area/through.png) yeniden seçin. Sürüklemeye başlamadan önce **Shift** basılıysa seçime eklenir. **⌘** basılıysa seçili olanlar çıkarılır ve diğerleri eklenir.
3. **I** tuşuyla veya ağaçta sağ tıklayıp **Seçimi yalıt** ile [yalnızca seçilenleri ve çocuklarını](output/area/group.png) gösterin. **F** bunları kadraja alır. Yalıtım içinde seçimi değiştirebilir, çoğaltabilir ve geri alabilirsiniz.
4. **I**, **Esc** veya **Yalıtmayı bitir** ile geri dönün. Yalıtım sahneye kaydedilmez. **Oynat** tüm sahneyi çalıştırır. Durdurunca yalıtım geri gelir. MCP paylaşımı veya kuralla dağıtım başlayınca yalıtım kapanır.

### Birden çok nesneyi düzenleme

**Hazır sahneler → Sahne Atölyesi** ile projeyi açın. **Sahne ağacı** içinde **Oturma alanı** dalını genişletin. İlk koltuğa, sonra ⌘ basılıyken ikinci koltuğa tıklayın. [İki koltuğun seçildiği görünümde](output/selection/chairs.png) son seçilen koltuğun köşeleri sarı, diğerininkiler mavidir.

- **⌘ + tık** ağaçta ve 3B görünümde nesneyi seçime ekler veya seçimden çıkarır. **Shift + tık** görünümde ekler, ağaçta aralığı seçer. Ağaçtaki arama ve filtre seçilebilecek aralığı sınırlar. Başlıktaki seçim menüsüyle görünen satırları seçebilir, yalnızca birincili tutabilir veya seçimi temizleyebilirsiniz.
- **Odakla** seçimin tamamını kadraja alır. **Taşı** aralıkları korur. **Döndür** ve **Ölçek** ortak merkez etrafında çalışır. Grup tutamacıyla tek ekseni çekseniz bile oranlar korunur. Bir üst nesne de seçiliyse çocukları o nesneyle birlikte bir kez hareket eder.
- **Ayrıntılar** bölümünde **—** farklı değerler demektir. **Konum** satırındaki X alanına sayı yazıp Enter’a basarsanız seçimin kök nesnelerini kendi üstlerine göre aynı X değerine getirirsiniz. Y ve Z korunur. Nesnelerin birbirine olan uzaklığını korumak için 3B görünümde **Taşı** kullanın.
- Bölüm başlığındaki ilk sayı işlemin kapsadığı nesne sayısıdır. Örneğin [üç bariyerden](output/selection/barriers.png) ikisi sabit, birinin çarpışması kapalı. **Çarpışma → Sabit** üçünü birden engele dönüştürür. Farklı renkleri korunur.
- Ağaçta seçili satıra sağ tıklayıp **Seçimi grupla** ile kalıcı bir üst düğüm oluşturabilirsiniz. Bir dalı sürüklediğinizde seçili diğer dallar da onunla taşınır. Silme, çoğaltma veya tek bir sürüklemeyi **⌘Z** ile geri alın. **Oynat** veya **Stüdyo** sonrasında **Durdur** seçimi geri getirir. **⌘S** sahne değişikliklerini kaydeder. Seçim yalnızca oturumda saklanır.

### Sahne seçimi ve araç örnekleri

**Projede sahne geçişi** için üst çubukta açık sahnenin adına tıklayın veya **⌘O** tuşlarına basın. Liste, projenin `Game.json` dosyasındaki sahneleri gösterir. Ada göre arayın, ↑ ve ↓ ile seçip Enter ile açın. Esc listeyi kapatır. Aynı dosyaya dönmek için açık satırı seçin. Başka bir projeye geçmek için **⌘⇧P** kullanın.

Tek otomobilde ayrıntıları görmek için **Yeni proje → Regent LX** seçin. Sürüş alanında her dama 2 × 2 metredir. Sahne ağacında **Güneş → Ayrıntılar → Sahne sisi** ile sisi açıp kapatabilirsiniz. **Devral** önceki sahnenin seçimini kullanır. Kora ve Vela'nın parkuru için **Sürüş Pisti** şablonunu seçin. **Sahneyi düzenle / main** yoluyla sahneyi açın. Regent'i seçip **Stüdyo** düğmesine basın. **Motor**, **Bagaj**, **Kabin**, **Kesit → Plan** ve **Çıplak şasi** görünümlerini deneyin. Tam gövdede altı menteşeyi, fren ve geri vites lambalarını ayrı ayarlayabilirsiniz. **Durdur** ile geri dönün. **Oynat** ile sürüşe geçip kamera listesinden **Sürücü** seçin. **Gövde panelleri** bölümünde sürüşe ara vermeden açıklıkları değiştirebilirsiniz. **Ayrıntılar** içinden sesleri, panelleri, göstergeleri ve ışıklı malzemeleri düzenleyebilirsiniz. [Regent kılavuzu](scripts/vehicles/sedan/README.md) iki dilde kullanım ve Blender'da açma adımlarını içerir. [Çevrimdışı galeride](output/vehicles/index.html#regent-seat) hız eğrisini sürükleyerek TypeScript ve Rust kadranlarını aynı anda inceleyin.

Güncel kaynak sürümünde iki araçlı örnek için **Yeni proje → Sürüş Pisti** seçin. Projeyi oluşturup **Sahneyi düzenle / main** ile açın. Önizleme 3.1 arşivi bu eklemelerden önce hazırlandı.

**Proje Merkezi → Hazır sahneler → Hasar Alanı** üç araç için sekizer sahne içerir. Eski kopyanızda 24 sahnenin tamamı yoksa **Yeni proje → Hasar Alanı** ile ayrı bir klasörde yeni bir proje açın. **Oynat** ile serbest alanda önde ve arkada duvarları, yan şeritlerde iki rayı ve mavi direği deneyin. Tek bir etkiyi tekrarlamak için durdurun, **⌘O** ile belgeyi seçin ve tekrar **Oynat** düğmesine basın.

| Belge | Uygulama |
| --- | --- |
| `left`, `right` | Yön vermeden W basılı tutun. Sürtme, mekanik darbe sayısı artmadan boya kaldırabilir. |
| `side` | Gaz vermeden soldan gelen küreyi bekleyin. |
| `roof`, `glass` | Tavan bloğunu veya ön cama düşen küreyi izleyin. |
| `multi`, `vela-multi`, `kora-multi` | Gaz vermeden bekleyin. Soldan dört turuncu, sağdan dört mavi küre gelir. |
| `mechanics`, `vela-mechanics`, `kora-mechanics` | Mavi duvara düz girin. İlk turda W’yi basılı tutun. İkinci turda çarparken bırakın. |

**Ayrıntılar → Mekanik sistemler** altında kayıp oranlarını izleyin. **Güç** motorda kalan paydır. **Durdur** ile düzenlemeye dönüp aracı seçin. **Darbe ve hasar → Parça arızaları → Darbe dayanımı** içinde örneğin soğutmayı 0,4’ten 1,5’e yükseltip aynı deneyi yapın. 108 °C hararet uyarısıdır. Motor 132 °C’de durur. **Aracı sıfırla** ile onarın. Bunlar oyun için seçilen eşiklerdir. [Arıza ayarları ve deney](output/impact/systems/README.md).

**Gövde izleri** altında bir ize tıklayıp kamerayı yaklaştırın. **Hareketli yükleri gizle** ile küreleri görüntüden kaldırın. Temas sürer ve başka bir izi seçtiğinizde küreler gizli kalır. **R** aracı onarıp başlangıç konumuna döndürür. Yükleri de geri getirmek için **Durdur → Oynat** kullanın. Çarpma sırasını değiştirmek için düzenleme sırasında bir kürenin başlangıç konumunu rampa boyunca kaydırın.

Gövdede ve her hasarlı panelde en fazla 12 iz tutulur. Yakın darbeler aynı göçüğü derinleştirebilir. **Gövde izleri** ana gövdeyi gösterir, panellerdeki karşılıkları ayrıca saymaz. [Metal katlanması ve boya kaybı](output/impact/folds/README.md) mekanik hasar artmadan da görülebilir. Çarpışma kutuları göçükleri izlemez. [Diğer deneylerde](output/impact/playground/README.md) Vela ve Kora için belge adlarına `vela-` veya `kora-` ekleyin. Serbest alanlar `main`, `vela` ve `kora`.

**Ezikleri görmek için** [R09 örneğinde](output/impact/dents/README.md) Regent LX ile sarı kısa hatta orta hızda çarpın. Kaput koptuğunda fareyle etrafına bakın. Yerdeki parçaya tekrar sürün. Şasiye ulaşan parçalar çarpar, tekerin önündeki alçak panel itilir. Motor durduysa önce sıfırlamanız gerekir. Bu işlem enkazı da temizler. Kendi aracınızda **Darbe ve hasar** açıksa ilave model gerekmez. Panel ölçülerini ve menteşe konumunu metreyle girin. Görsel ezik ile çarpışma kutusu arasında küçük farklar olabilir.

**Cam, far ve tamponu denemek için** Regent LX ile `impact` sahnesindeki çizgili engele yaklaşık 50 km/sa hızla girin. **C** ile kabine geçip çatlakları içeriden inceleyin. Dışarıda fareyle ön tarafa dönün. Hasar alan far kararır, tampon kısa süre sallanır ve sarkık kalır. **R** ile yeniden başlayın. Bunlar varsayılan tuşlardır. Kendi aracınıza [cam ve lamba malzemeleri](roadmap/VEHICLES.md#r10--kırılan-camlar-hasarlı-farlar-ve-gevşeyen-tamponlar) ekleyebilirsiniz. [Önceki ve yeni görünüm](output/impact/fracture/README.md).

**Hasarlı tekeri incelemek için** Oynat sırasında araç panelindeki **Teker** satırında **!** işaretli numarayı seçin. Basınç ve jant hasarı yüzde, rot sapması derece olarak görünür. **×** tekerin koptuğunu gösterir. Kamera menüsündeki **Teker** görünümünde **Yandan** düğmesiyle tabanı inceleyin. **Ortala** ilk açıya döner. Arkadaki sağlam tekeri seçerek karşılaştırın. Aracı tek taraftan vurmak için mavi engelin kenarına düşük hızla yaklaşın. Sıfırlamanın ardından basınç %100, jant hasarı ve sapma sıfır olmalıdır. [Teker görüntüleri ve ölçümler](output/impact/wheels/README.md).

İki araç projesinde de **Sahneyi düzenle → impact → Oynat** ile [çarpışma alanını](output/impact/README.md) açabilirsiniz. Ortadaki uzun şeritte gazı basılı tutun. Sarı şeritte daha kısa mesafeden, mavi engelde yan taraftan çarpın. Aracı sıfırlayın. **Araç → Darbe ve hasar** ile etkileri değiştirin. Bağımsız oyuncu, kodun yüklediği sahneyle başlar. `main` ile `impact` arasındaki seçimi oradan yapabilirsiniz.

[![Araç bileşeni ve sürüş pisti](output/vehicles/tuning.png)](scripts/vehicles/README.md)

- **Yakından inceleme** için sahne ağacından Kora 4×4 veya Vela GT'yi seçin. Üstte ya da Ayrıntılar'da **Stüdyo** ile açın. A ve D direksiyonu çevirir. 01–04 ile ilgili tekeri seçin. **Durdur** ile pistteki seçime ve kaydetmediğiniz ayarlara dönün.
- **Süspansiyonu ölç** seçeneğini Stüdyo'da veya sürüşte açın. Kora'da **04** ve **09 / kora-spring** seçildiğinde şasi ve poyra arasındaki gerçek yay bağlantıları işaretlenir. [Görüntüler ve ölçümler](output/vehicles/README.md#editörde-bağlantı-ölçümü).
- **Sürüş** için **Oynat** düğmesine basın. W gaz, S fren ve otomatikte geri, A ve D direksiyon, sol ok fren, sağ ok el freni. **Araç** ile Kora'ya geçin. Sağ şeritte ıslak zemin, tümsekler ve rampa bulunur. **Takip → Teker** süspansiyonu gösterir. Etrafa bakmak için sol fare düğmesini 3B görünümde basılı tutup sürükleyin. Tekerlekle yakınlaşın. Editörde **Ayarlar** içinden kamera hassasiyetini ve yönünü değiştirin. **Ayrıntılar → Ortala** ile [bakışı ve yakınlığı](output/handling/drag/orbit.mp4) sürüşü kesmeden sıfırlayın. Geniş pencerede üst çubuktaki kamera simgesi de aynı işlemi yapar. **Aracı sıfırla** aracı başlangıca getirir.
- **Araç ayarı** için önizlemeyi durdurun. Ayrıntılar içinden tork eğrisini, vites oranlarını, teker ve amortisör ayarlarını değiştirin. [Kılavuz ve Blender kaynakları](scripts/vehicles/README.md) ile [ölçümler](output/vehicles/README.md) her bağlantıyı açıklar.
- **Sahne düzenleme** için yeni bir **Sahne Atölyesi** projesinde bir koltuk seçin. Üst nesneyi, konumu ve ışıkları düzenleyin. **Değişiklikleri göster** ile farkları inceleyin. Kaydınız `scenes/main.luma.scene.json` içinde kalır. Editörde **Oynat** belgeyi simüle eder. Oyunun kendi davranışlarını ayrıca Proje Merkezi'nden çalıştırın.

```sh
npm run vehicle:demo -- "../Pist" --lang ts
npm run editor -- --document "../Pist/scenes/main.luma.scene.json"
npm run sedan:demo -- "../Regent" --lang ts
npm run scene:demo -- "../Atölye" --lang rust
```

[Belge biçimi](scripts/scenes/README.md) ve bileşenler iki dilde de aynıdır. `Game.json` içindeki `scenes` listesine eklenen yeni sahneyi oyunun kurulumunda TS ile `scene.load('main')`, Rust ile `commands.load("main")?` kullanarak yükleyin. Kendi sahnenizin adını yazın. Editör oyun kaynağına yükleme kodu eklemez. Hazır sahnelerle çalışırken eski ayrı düzenleme kayıtları geçerlidir.

## MetalFX ara kareleri

Destekleyen macOS 26 ve üzeri Mac’lerde varsayılan kapalıdır. Proje merkezinde **Mac → MetalFX ara kareleri** kutusunu seçip oyunu başlatın. Hazır sahneleri incelerken **Dünya → Kare üretimi · MetalFX** seçeneğini kullanın. Bir oyunun kendi klasöründen veya paketli uygulamayla da deneyebilirsiniz.

```sh
node luma.mjs run --frame-gen
open -n "dist/İlk Işık.app" --args --frame-gen
```

Seçim pakete kaydedilmez. Uygun aygıt bulunmadığında normal çizim devam eder. WebGPU aynı kalite ayarlarıyla kendi karelerini çizer. Ara kareler oyun mantığını ilerletmez. Editörün FPS göstergesine tıklayın. Grafikte yeşil noktalar ara kareleri gösterir. **Gerçek 3B**, **Ara kare** ve **Sunum isteği** saniye başına ayrı sayılır. Çıkıştaki `rendered` 3B çizim, `real` ve `generated` sunuma gönderilen gerçek ve üretilen karelerdir. Ekranda görülenleri [Metal zamanlarıyla](output/metalfx/README.md) ayrıca ölçtük. Hızlı dönüşlerde yapraklara, suya ve açığa çıkan alanlara dikkat edin. Ara görüntü yumuşayabilir.

Ekrandaki hareket yumuşarken oyun daha seyrek güncellenebilir. [M3 Pro’da 1440 × 900 Koru denemesinde](output/metalfx/repeat/README.md) kapalıyken saniyede yaklaşık 60 görüntü ve 60 oyun adımı gördük. Açıkken yaklaşık 80 görüntü ve 40 oyun adımı ölçtük. Küre denemesinde gösterim iki modda da 120’de kaldı. Kendi oyununda sayacın iki değerini ve kontrol hissini birlikte değerlendir. Girdi gecikmesini ölçmedik.

## Gece Vardiyası 16

[Proje Merkezi → Hazır sahneler](output/night/editor-tr.png) bölümünde **Gece Vardiyası 16** kartını seçin. İngilizce adı **Night Shift 16**. Sahneyi seçtiğinde [düzenleme modunda](output/night/check/night-tr.png) açılır. Çalışma alanındaysan **⌘⇧P** ile Proje Merkezi’ne dön. Mac paketini kaynak dizininden güncellemek için `npm run editor:app` çalıştır, ardından `output/Luma Editor.app` dosyasını aç. Önizleme 3.1’in arşivindeki editör bu sahneyi içermez.

[Kısa filmi](output/night/night.mp4) izle veya doğrudan bu sahneyi düzenlemek için motor dizininde aşağıdaki komutu çalıştır.

```sh
npm run editor -- --scene night
```

Editörde **⌘↩** ile oynamaya başla. **WASD** ile yürü, sürükleyerek bak, kaydırarak görüş açısını değiştir. Pencerenin önündeki koltuğa tıkla. Kalkmak için yürü. Telsiz, fan, ekranlar, tavan lambaları ve zırhla etkileşebilirsin. Sehpanın üzerindeki kartı al, koridordaki kapıya ya da yanındaki okuyucuya tıkla. Asansöre adım attığında vardiya biter. Keşfetmeye devam edebilirsin.

| Bakış | `--scene` veya `?scene=` |
| --- | --- |
| Giriş | `night` |
| Konsol | `night-desk` |
| Pencere | `night-window` |
| Üstten | `night-plan` |
| 48 saniyelik kamera turu | `night-tour` |

Tur sırasında tıkla, yürü veya sürükle. Oyun turda değiştirdiği anahtarları eski konumuna getirir. Küçük Türkçe ve İngilizce rehberle oynamak için yeni bir proje oluştur.

```sh
npm run night:demo -- "../Gece Vardiyası"
cd "../Gece Vardiyası"
node luma.mjs run
```

**Kılavuz** açıları değiştirir. **Esc** menüyü gizler, zemine tıklamak geri getirir. WebGPU sürümünde ses ilk etkileşimden sonra başlar. [Proje ve kontroller](scripts/night/PLAY.md) · [Üretim ve ışık haritaları](scripts/night/README.md) · [Kanıtlar](output/night/README.md)

### Oyun kamerasını yönetmek

```ts
scene.camera({
  position: [0, 1.55, 3], target: [0, 1.15, 0], fov: 46,
  controls: 'manual', look: 'natural', exposureEV: -0.25,
  focusDistance: 1.4, fStop: 2.8,
})
```

```rust
use luma_engine::game::{CameraLook, CameraSettings};

commands.camera_with(
    [0., 1.55, 3.], [0., 1.15, 0.], 46.,
    CameraSettings {
        manual: true, look: CameraLook::Natural, exposure_ev: -0.25,
        focus_distance: Some(1.4), f_stop: Some(2.8),
    },
);
```

`manual` ile sürükleme ve tekerlek verisini yalnız oyunun uygular. Rust’ta yalnız bu ayarı istiyorsan `commands.manual_camera` kullan. Düzenleme sırasında kamerayı yine çevirebilirsin. Her çağrı bütün kamera ayarlarını yeniler. Yeni ayarları vermeyen klasik kamera çağrısı varsayılan görünüme ve yörüngeye döner.

- `natural` koyu alanlardaki ek kontrastı azaltır. `exposureEV` otomatik ölçüme −8 ile +8 durak arası telafi ekler. +1 ışığı ikiye katlar.
- `focusDistance` bakış ekseninde netleştirilecek düzlemin metre cinsinden uzaklığıdır. 0,01–1.000.000 arası değer alır. `fStop` 0,7–64 arasındaki diyafram sayısıdır. Küçük sayı daha fazla bulanıklık verir. Pozlama ayrıca denetlenir.
- Bu ikisinden birini vermek alan derinliğini açar. Yalnız diyafram varsa netlik kamera hedefinde, yalnız mesafe varsa diyafram f/1,2’dir. İkisini de vermezsen görüntüleyicide **B** tuşu çalışır.
- Araç içinden bakmak için `scene.camera` çağrısına `vehicle: sedan` ekleyin. Konumu ve hedefi şasiye göre metre cinsinden verin. Rust'ta `commands.vehicle_camera` kullanın. [Sürücü örneği](scripts/vehicles/sedan/README.md#sürücü-kamerası) iki dilde gösterir.
- Eşyanın uzaklığı değişirken odağı takip ettirmek için [kamera turundaki](game/night-camera.ts) örneği incele. [Optik deneyi](scripts/night/lens.mjs) aynı ayarların farklı bir oyundaki sonucunu ölçer.

## Bahçe Salonu ve Plak Odası

**Projeler → Hazır sahneler** içinden seçim yapın veya `npm run editor -- --scene loft` çalıştırın. [İki oda](output/interiors/README.md) için geniş açı ve ayrıntı aynı modelleri, ışıkları ve yüzeyleri kullanır. Kısayollar ABD fiziksel tuş konumlarıdır. Diğer klavye düzenlerinde sahne adını seçebilirsiniz.

| Görünüm | Komut satırı ve web `?scene=` değeri |
|---|---|
| Bahçe Salonu | `loft` |
| Sehpa | `loft-detail` |
| Plak Odası | `listening` |
| Pikap | `listening-detail` |

Sahne ağacında koltuğu seçin ve **⌘B** tuşlarına basın. **Ayrıntılar → İçerikte bul** da aynı dosyayı gösterir. Küçük resme gelince metre cinsinden boyut ve üçgen sayısı görünür. Modeli başka bir sahneye sürükleyebilirsiniz. Kaydedilen editör değişiklikleri iki hazır bakışta ayrı tutulur.

```sh
npm run room:demo -- "../İki Oda" --lang ts
cd "../İki Oda"
node luma.mjs run
```

**Güneşi çevir** ile duvardaki gölgeyi izleyin. **Oda değiştir** ve **Gölgeyi kapat** ile aynı lambaların halıya etkisini karşılaştırın. Esc arayüzü gizler. Görünüme tıklayarak geri getirin.

[Örneğin](scripts/interiors/README.md) `src/rooms.ts` dosyasını düzenleyin. İki hedefte kare almak için `node luma.mjs diagnose --platform both --steps 32` kullanın. Rust için motor dizininde `npm run room:demo -- "../İki Oda Rust" --lang rust` çalıştırın. `src/rooms.rs` içindeki konumları değiştirin. Rust’ta `node luma.mjs diagnose --platform both` derlemeyi kontrol eder. İki dilde de `node luma.mjs package` ile dağıtımı hazırlayın. [MCP](scripts/mcp/README.md) seçtiğiniz yerel raporu okur. Doğrudan oyun çalıştırmaz.

## Nokta ve spot ışıklar

TypeScript’te sahneyi kurarken aydınlatmayı yerleştirin. Işıkların `set` çağrısı verilen alanları değiştirir. Artık gerekmeyen ışığı `remove()` ile kaldırın.

```ts
const lamp = scene.pointLight({
  position: [-1.7, 1.8, 1.2], color: '#ff7040', intensity: 10, range: 3.2, shadow: true
})
const beam = scene.spotLight({
  position: [1.5, 3, 1.3], target: [1.5, 0.8, 0],
  color: '#447aff', intensity: 22, range: 8, angle: 20, penumbra: 0.35
})
lamp.set({ intensity: 6 })
beam.set({ target: [1, 0, 0], shadow: true })
```

Rust’ta `Commands` üzerinden aynı iki türü oluşturun. Kimlik daha sonra `set_light` ve `remove_light` çağrılarına gider.

```rust
use luma_engine::game::Light;

let lamp = Light::point().at([-1.7, 1.8, 1.2]).color([255, 112, 64])
    .intensity(10.).range(3.2);
let id = scene.spawn_light(lamp.shadow(true));
scene.set_light(id, lamp.intensity(6.).shadow(true));
let beam = Light::spot().at([1.5, 3., 1.3]).aim_at([1.5, 0.8, 0.])
    .color([68, 122, 255]).intensity(22.).range(8.).angle_deg(20.).penumbra(0.35);
let _spot = scene.spawn_light(beam.shadow(true));
```

`range` metre, `angle` ve `angle_deg` koninin dış yarı açısını derece olarak alır (1–89). `penumbra` 0–1 arasında kenarı yumuşatır. `target` yönü o andaki konumdan hesaplar. Hedef bir nesneye bağlıysa yeni konumu tekrar verin. 64 etkin ışığın üzerinde kamera odağına en yakın 64 ışık seçilir. [Işık deneyi](output/lights/README.md) ve AI02 raporu seçimi gösterir.

Gölge varsayılan olarak kapalıdır. TypeScript’te `lamp.set({ shadow: false })` gölgeyi kapatır. Yalnızca şiddeti değiştirirseniz gölge seçimi korunur. Rust’ta `set_light` ışığın bütün özelliklerini yeniler. Gölgeyi korumak için son çağrı olarak `.shadow(true)` ekleyin. Çıplak `Light` eski gölgesiz davranışı korur.

**Gölge atlası** aynı anda 16 yüz saklar. Bir spot 1, nokta ışığı 6 yüz kullanır. Etkin ışıklar içinden gölge isteyenlere küçük kimlikten başlayarak yer verilir. Altı yüz birden sığmıyorsa nokta ışığı gölgesiz yanar. Kalan alanı daha sonraki bir spot kullanabilir. AI02 ve MCP içinde `LOCAL_SHADOW_LIMIT` ilgili kimlikleri bildirir. `shadowFacesUpdated` sıfırken `shadowFaces` pozitifse önceki yüzler kullanılmıştır.

[Plak Odası’nda](output/local-shadows/README.md) iki nokta ve dört spot 16 yüzü dolduruyor. Bir ışığı tamamen opak lamba gövdesinin içine koyarsanız gövde ışığı keser. Işık kaynağını açıklığa taşıyın. Cam ve alfa karışımlı yüzeyler gölge haritasına yazılmaz. Yaprak gibi alfa eşikli yüzeylerde maskenin saydam yerleri açık kalır.

## Luma Editor

Apple Silicon’da editörü geliştirme sırasında `npm run editor` ile açın. Kaydedilen TypeScript değişiklikleri sıcak yenilemeyle gelir. Belirli bir örneğe doğrudan geçmek için `npm run editor -- --scene nature` çalıştırabilirsiniz.

Finder’dan tek başına açılabilen ayrı paketi oluşturmak için proje bağımlılıklarını kurduktan sonra çalıştırın.

```sh
npm run editor:app
open "output/Luma Editor.app"
```

![Luma Editor’da sahne ağacı, 3B görünüm ve içerik](output/studio/scene.png)

- **Dil ve düzen** · Üstten **TR** veya **EN** seçin. Sekme başlığını sol, sağ ya da alt kenara sürükleyin. Mavi hedefte bırakın. Panel sınırını sürükleyerek boyutlandırın. Son düzen ve dil bir sonraki açılışta geri gelir. **Pencere → Düzeni sıfırla** dili korur.
- **Sahne ve içerik** · Üstte sahne adına tıklayın. 26 TS sahnesi ve Fener arasında seçim yapın. **⌘F** etkin içerik klasöründe arar. Modeller ve sesler için dosya yolunu ve boyutunu inceleyin.
- **İnceleme** · Sahne ağacından nesne, kamera, güneş veya ses seçin. **Ayrıntılar** canlı değerleri gösterir. **Dünya** görüntü ayarlarını, **Çıktı günlüğü** olayları ve hataları, **Performans** ise kare sürelerini gösterir.
- **Düzenleme** · 3B görünümden bir kutu, küre veya statik model seçin. Eksenlerle taşıyın, döndürün ve ölçekleyin ya da **Ayrıntılar** panelinden değer girin. macOS menü çubuğunda **Düzen → Zemine Oturt** ile yüksekliği ayarlayın. **⌘Z** geri alır, **⇧⌘Z** yineler, **⌘S** kaydeder.
- **Yerleştirme** · **İçerik → Modeller** bölümünden küp, küre, desteklenen sabit bir GLB, nokta veya spot ışık sürükleyin. ⌘D çoğaltır. ⌘⌫ seçimi siler. Işık rengini, şiddetini ve menzilini **Ayrıntılar** bölümünden değiştirin. [UI05 deneyi](output/placement/README.md)
- **Önizleme** · Hazır sahne düzenleme modunda açılır. **⌘↩** ile oynatın veya kaydedilmiş başlangıç düzenine dönün. Üst çubuktan duraklatın, sürdürün veya yeniden başlatın. Görünümde sürükleyerek kamerayı döndürün, tekerlekle yaklaşın. **K** ilk kadraja döner. **U** panelleri kapatıp açar.

### Gelişmiş çalışma alanı

**⌘,** editör ayarlarını açar. **⌘K** ile Türkçe veya İngilizce ara. Örneğin `ışık` ya da `light` yazınca ışık işaretlerini ve çizim seçeneklerini birlikte görürsün. Yerleşim sayfasında üç düzen saklanır. Çizim seçenekleri oturuma özeldir.

| İş | Kontrol |
|---|---|
| Ad ver | Düzenlenebilir bir nesne veya ışık seç. **F2** veya Ayrıntılar’daki kalemle yaz. **Enter** uygular, **Esc** vazgeçer. Boş bırakıp onaylayınca özgün ad geri gelir. **⌘S** ile editör kaydına yaz. |
| Gölgeyi bul | Sahne ağacında filtreyi açıp **Işık → Gölgeli** seç. Spot için 1, nokta için 6 yüz görürsün. **Sırada** filtresi, gölgeye yer bulamayan etkin lambaları gösterir. [Örnek](output/studio/outliner/README.md) |
| Seçime yaklaş | Sahne ağacında nesneye çift tıkla veya **F** kullan. Sağ tuşla sürüklemek kadrajı kaydırır. |
| Aynı açıya dön | **⇧⌘1…4** bakışı saklar, **⌘1…4** geri çağırır. Kamera sayfasında konum, hedef ve görüş açısı ayarlanır. |
| Yerleştir | **Q W E R** seçme, taşıma, dönme ve ölçekleme araçlarını seçer. **⇧1…4** de çalışır. **⇧X** dünya veya yerel eksen seçer. 3B görünümün üstündeki uzunluk, açı ve yüzde düğmeleri adımları açar. |
| Kesin hizala | **⇧G** dünya konumunu taşıma adımına yuvarlar. **Option + oklar** yatay adım, **Option + Page Up / Down** dikey adım verir. **Shift ile başka nesneye tıklamak** en yakın iki sınır kutusu köşesini birleştirir. |
| Malzemeyi değiştir | **Ayrıntılar** altında renk kutusuna tıkla, sRGB değerini yaz veya renk seçiciyi sürükle. Metalik ve pürüzlülük seçilen nesneye uygulanır. Katı glTF'de bu değerler malzeme çarpanıdır. |
| Işığı yerleştir | Spot veya nokta ışığını seç. Menzil ve koni kılavuzları yalnız editörde görünür. **Ayrıntılar → Işık → Gölge üret** ile seçili ışığın gölgesini aç veya kapat. **Bu kare** ve **Atlas** gerçek kullanımı gösterir. |

![İki yan panel, tür süzgeci ve nesneye özel renk seçimi](output/studio/palette.png)

[UI06 görüntüleri ve sınırlar](output/studio/README.md) · [UI03 deneyleri](output/editing/README.md) · [Düzenleme ve kayıt](roadmap/UI.md#ui03--native-sahne-editörü) · [İngilizce görünüm](output/editing/rotate.png) · [UI04 panel yerleşimi](output/workspace/README.md)

Editör, hazır sahnelerin dönüşüm, malzeme, ışık ve nesne kayıtlarını geliştirmede `.luma/edits/`, uygulamada `~/Library/Application Support/Luma/Editor/Samples/` altında saklar. Kayıtlar yalnız editör ve önizlemede kullanılır. Oyun kodu ve dağıtım paketi değişmez. Bağımsız projelerde [proje sahnesi](#proje-sahnesi-ve-sürüş) doğrudan oyun verisidir. Proje açma ve oluşturma için [J01 komutları](roadmap/PROJECTS.md) kullanılabilir. [J06 merkezi](#proje-merkezi) aynı proje araçlarını kullanır. Paket yerel imzalıdır. Apple noter onayı yoktur.

## Ajanla salt okunur inceleme

`npm ci` sonrasında `npm run editor -- --scene main` ile çalışma alanını aç. Uygulamayı taşıdıysan **Projeler → Ayarlar** içinde güvenilir motor klasörünü seç. MCP ayarını kopyalarken editör bu oturumda seçtiğin klasörü kullanır. Araç eksikse uyarı verir. **Pencere → Yerel MCP Bağlantısı** veya alt çubuktaki **MCP** ile paylaşımı başlat. Görüntü izni başlangıçta kapalıdır. Yalnız güvendiğin istemciye kopyaladığın ayarı ver. **Paylaşımı durdur** eski anahtarı geçersiz kılar. Başka sahneye veya proje merkezine geçmek de erişimi kapatır. Aynı sahnede yeniden başlatma ve oynatmada paylaşım sürebilir.

Bağımsız proje için önce kendi klasöründe `node luma.mjs diagnose --platform both` çalıştır. İstemcide [motorun yerel MCP aracını](scripts/mcp/README.md) `--project` ile bu klasöre bağla. Ajan yeni bir tanı veya oyun başlatamaz. Örnek istek olarak “WebGPU raporunda son deneme başarılı mı, hangi nesnelerin dokusu eksik, gösterilen kare güncel mi?” sorusunu kullan. Görüntüyü ve raporu bağlamak için aynı `pin` gerekir. Bir istemci aldığı veriyi dışarı iletebilir. Anahtarı bir depoya veya hata kaydına ekleme.

## Mac uygulamasını oluşturma

Kaynak dosyalar, oyun örnekleri, GLB modelleri ve gökyüzü depoda yer alır. Karşılaştırma görselleri ve videoları Git LFS ile saklanır. Galeriyi kullanacaksanız Git LFS kurulumundan sonra proje dizininde `git lfs pull` çalıştırın. Motorun kendisi bu görüntülere ihtiyaç duymaz.

Apple Silicon üzerinde Rust, Node.js, npm ve macOS komut satırı geliştirme araçlarıyla uygulamayı oluşturun.

```sh
npm ci
npm run app
open output/Luma.app
```

## Mac'te açma

Derlemeden sonra **output/Luma.app** dosyasını Finder'da çift tıklayın. Paket kendi oyun kodunu, modellerini ve gökyüzünü içerir. Çalıştırmak için npm, internet veya tarayıcı gerekmez. Bu sürüm Apple Silicon için yerel olarak imzalandı. Apple noter onayı yoktur. Bu paket sahne oynatıcısıdır. Editör araçları ayrı Luma Editor paketinde bulunur.

Editörde **Sahne** menüsünü, tarayıcıda sahne listesini kullanın. Komut satırında `--scene`, tarayıcıda `?scene=` ile aşağıdaki kimlikleri seçebilirsiniz. Fener için Mac’te `--model` kullanın. Görüntüleyiciye ait ışık ve kalite tuşlarının karşılıkları native editörde **Ayarlar** içindedir.

| Kimlik | Sahne ve 1080p görüntü | TypeScript kaynağı |
|---|---|---|
| `main` | [Küp ve küre](output/metal.png) | [main.ts](game/main.ts) |
| `car` | [Otomobil](output/car.png) | [car.ts](game/car.ts) |
| `architecture` | [Avlu](output/architecture.png) | [architecture.ts](game/architecture.ts) |
| `nature` | [Orman](output/nature.png) | [nature.ts](game/nature.ts) |
| `studio` | [Işık odası, kırmızı duvar](output/studio.png) | [studio.ts](game/studio.ts) |
| `studio-blue` | [Işık odası, mavi duvar](output/studio-blue.png) | [studio.ts](game/studio.ts) |
| `chrome` | [Krom](output/chrome.png) | [chrome.ts](game/chrome.ts) |
| `sky` | [Teras, gündüz](output/sky.png) | [sky.ts](game/sky.ts) |
| `sunset` | [Teras, gün batımı](output/sunset.png) | [sky.ts](game/sky.ts) |
| `hall` | [Işık galerisi](output/hall.png) | [hall.ts](game/hall.ts) |
| `atelier` | [Cam atölyesi](output/atelier.png) | [atelier.ts](game/atelier.ts) |
| `atelier-detail` | [Atölyede yakın plan](output/atelier-detail.png) | [atelier.ts](game/atelier.ts) |
| `ridge` | [Çam sırtı](output/ridge.png) | [ridge.ts](game/ridge.ts) |
| `lake` | [Orman Gölü](output/lake/lake.png) | [lake.ts](game/lake.ts) |
| `river` | [Orman Nehri](output/river/river.png) | [river.ts](game/river.ts) |
| `sea` | [Ege Koyu](output/ocean/sea.png) | [sea.ts](game/sea.ts) |
| `ocean` | [Açık Okyanus](output/ocean/ocean.png) | [ocean.ts](game/ocean.ts) |
| `valley` | [Dağ Vadisi](output/valley/valley.png) | [valley.ts](game/valley.ts) |
| `physics` | [Fizik Atölyesi](output/physics/workshop/physics.mp4) | [physics.ts](game/physics.ts) |
| `flight` | [Turna Göleti](output/sound/flight.mp4) | [flight.ts](game/flight.ts) |
| `input` | [Giriş Deneyi](output/input/controls.mp4) | [input.ts](game/input.ts) |
| `walk` | [Çam Geçidi](output/character/walk.mp4) | [walk.ts](game/walk.ts) |
| `lantern` | [Fener](output/lantern.png) | [Yerleşik model görünümü](src/scene.rs) |

Sürükleyerek veya sağ ve sol ok tuşlarıyla kamerayı döndürün. Tekerlekle yaklaşın. **Esc** Mac penceresini kapatır.

## Otomobilde parça seçimi ve boya

`car` sahnesini açın. Kaputa tıklayınca kaput mavi olur. Aynı parçaya yeniden tıklayınca ilk rengi geri gelir. Kapı ve cam gibi başka parçaları bağımsız boyayabilirsiniz. Kamerayı sürüklemek ve boşluğa tıklamak boyayı değiştirmez. Örnekte sahne değişimi ve başarılı sıcak yenileme boyayı sıfırlar.

```ts
const car = scene.model('assets/car/concept.glb')
scene.onUpdate(() => {
  const hit = scene.pick()
  if (hit?.model === car && hit.part === 'BodyHood') {
    hit.setColor('#005fb8')
  }
})
```

`scene.pick()` isabetli tıklama karesinde sonuç verir, diğer durumlarda `null` döner. `hit.part` okunabilir addır. Aynı adı taşıyan parçaları ayırmak için `hit.model` ile `hit.node` birlikte kullanılır. `hit.setColor(null)` özgün boya çarpanını geri verir. İlk sürüm statik glTF üçgenlerini seçer. Dokudaki saydam delikler ve iskeletli modeller henüz desteklenmiyor.

[Çalışan örnek](game/car.ts) · [İki otomobilde deneme](output/picking/pair.png) · [Metal ve WebGPU ölçümleri](output/picking/README.md)

## Çam Geçidi

`walk` sahnesini açın. **WASD** ile yürüyün. Görüntüyü sürükleyerek veya sağ ve sol ok tuşlarıyla yön değiştirin. Tekerlekle takip mesafesini ayarlayın. **W** ile merdivenden çıkıp kaideye kadar ilerleyin. Yürüyüşün durduğunu görünce W’yi bırakmadan **D** ekleyin. Karakter kenar boyunca kayar.

Yeni bir oyun sahnesinde aşağıdaki çağrı yürüyüş ve takip kamerasını açar. Konum ayakların bastığı noktadır. `scene.character()` aynı örneği orijinde başlatır.

```ts
scene.character({ position: [0, 0, 0] })
```

Sahneye başka geometri koymazsanız sabit bir zemin gelir. Kendi sahnenizde `scene.ground({ body: 'fixed' })` ekleyin. Kutu ve küre engellerde de `body: 'fixed'` kullanın. Karakteri kurulumda bir kez ekleyin. Bu kamera etkin olduğu için aynı sahnede ayrıca `scene.camera(...)` çağırmayın.

Mac’te `cargo run --release -- --scene walk` veya Luma Editor içindeki **Çam Geçidi** kartı da aynı örneği açar. Tarayıcıda `npm run web` ardından [yürüyüş sahnesini](http://127.0.0.1:5173/?scene=walk) açın. [Hareket ve kamera testleri](output/character/README.md)

## Giriş Deneyi

`input` sahnesini açın. **WASD** bakır küreyi hareket ettirir. Sol tıklama zıplatır, sürükleme kamerayı döndürür. Tekerlekle yaklaşabilirsiniz.

[3 saniyelik video](output/input/controls.mp4) · [Editör](output/input/editor.png) · [Mac ve Chrome deneyi](output/input/README.md) · [Tam örnek](game/input.ts)

```ts
const ball = scene.sphere()
let x = 0, z = 0
scene.onUpdate(({ input, dt }) => {
  const { move } = input
  if (!move.x && !move.y) return
  x += move.x * 2.5 * dt
  z += move.y * 2.5 * dt
  ball.set({ position: [x, 0, z] })
})
```

`input.move` alanını ilk güncellemeden başlayarak okuyun. Çapraz hareket de tek tuşla aynı hızdadır. `move.y` W ile −1, S ile +1 olur. `input.clicked` bir güncelleme sürer. `input.pointer.x` ve `.y` oyun alanının sol üstünden başlayarak 0–1 aralığındadır. İmleç dışarıdaysa iki değer de −1 olur. Tıklama karesinde bırakılan konum verilir. `input.dragging` 4 mantıksal piksel aşıldığında açılır. Yakınlaştırma için `input.zoom` kullanılır.

Editörde `npm run editor -- --scene input`, oyuncuda `target/release/luma-engine --scene input` ve tarayıcıda [yerel oyun](http://127.0.0.1:5173/?scene=input) aynı sahneyi açar.

## Turna Göleti

`flight` sahnesinde iki turnayı göl üzerinde takip edin. Turnalar sırayla süzülmeye geçer. **←** öndeki turnayı süzdürür, **→** yeniden kanat çırptırır. Geçişin ortasında yön değiştirebilirsiniz. Oklar bu sahnede kamerayı döndürmez. Sürüklemek veya yakınlaştırmak kamera takibini durdurur. Sahneyi yeniden başlattığınızda otomatik uçuş ve kamera takibi geri gelir.

Editörde `npm run editor -- --scene flight`, oyuncuda `target/release/luma-engine --scene flight`, tarayıcıda [yerel oyun](http://127.0.0.1:5173/?scene=flight) ile açılır.

Tarayıcıda oyuna tıklayın veya bir tuşa basın. Kanat sesinin yönü ve şiddeti kamerayla birlikte değişir. Öndeki turna süzülürken onun kanat sesi azalır. Diğer kuş, su ve rüzgâr kendi ritminde devam eder.

[Sesli uçuş · 6 sn](output/sound/flight.mp4) · [Kıyıdan dinle · 20 sn stereo](output/sound/shore.wav) · [Ses ölçümleri](output/sound/README.md)

[1080p geçiş videosu](output/transitions/flight.mp4) · [Editör](output/transitions/editor.png) · [Kaynak model](assets/animation/README.md) · [İskelet testleri](output/animation/README.md) · [Geçiş testleri](output/transitions/README.md)

```ts
const bird = scene.model('assets/animation/crane.glb', {
  position: [0, 1.4, 0],
  animation: { clip: 'Flight', loop: true, speed: 1, start: 0 },
})
scene.sound('wings.wav', { follow: bird, clip: 'Flight' })
scene.sound('water.wav', { loop: true })
scene.sound('wind.wav', { loop: true })
scene.onUpdate(({ input }) => {
  if (input.axis < 0) bird.play('Glide', { fade: 0.35 })
  if (input.axis > 0) bird.play('Flight')
})
```

- `animation` verilmezse model dosyadaki başlangıç pozunda kalır. Klip adı büyük ve küçük harfe duyarlıdır. Örnek modelde `Flight` kanat çırpma, `Glide` süzülme hareketidir. İsimsiz klipler dosyadaki sıralarına göre `Animation_0`, `Animation_1` adını alır.
- Yalnızca `clip` zorunlu. Yukarıdaki diğer üç değer varsayılandır. `start` saniye, `speed` hız çarpanıdır. İkisi de sıfır veya pozitif olmalıdır. `speed: 0` başlangıç anını tutar. `loop: false` son anahtarda durur.
- Aynı modele farklı hızlar ve başlangıçlar verebilirsiniz. `set` ile tüm nesneyi taşımak klibi başa sarmaz. Başarılı sıcak yenileme modelle birlikte oynatımı yeniden başlatır.
- `play` hedefi değiştirir. `fade` saniye cinsindendir, varsayılanı 0,35’tir. Sıfır anında değiştirir. Aynı hedefi tekrar istemek klibi başa sarmaz. Modelin hızı ve döngü ayarı korunur. Başlangıç klibi verilmemişse ilk geçiş dosyadaki pozdan başlar.
- Her köşe en fazla dört eklemden etkilenir. İskeletsiz düğüm animasyonu, yüz şekilleri ve kök hareketini fiziğe aktarma henüz yoktur. [N03 durum makinesi](roadmap/ANIMATION.md#n03--animasyon-durum-makinesi) hız ve etkileşim kurallarını destekliyor. [İskele](game/animator.ts) için `npm run diagnose -- game/animator.ts --platform both --steps 63` çalıştır. [Geçişler, kayıt ve sınırlar](output/animator/README.md).

### Sahnede ses

`scene.sound` çağrısını ses başına bir kez yapın. Yalın dosya adı [assets/audio](assets/audio/README.md) altında aranır. `assets/` ile başlayan göreli yol da geçerlidir. Kısa, mono veya stereo PCM16 WAV kullanın. Dosya başına üst sınır 16 MiB.

- `follow` verilmezse ses kameradan bağımsız çalar. Hareketli bir nesneyi izlemek için `follow` ve tercihen mono bir kayıt kullanın.
- Varsayılan oynatma tek seferliktir. `loop: true` kaydı yineler. Tarayıcıda etkileşimden önceki tek seferlik olaylar sonradan topluca çalınmaz.
- `clip` bir model ve eşleşen animasyon gerektirir. Bu durumda `loop` vermeyin. Sesin süresini ve vuruş anlarını klibe göre hazırlayın. Sesin zamanı, hızı ve şiddeti klibe ve geçişe uyar.

Hatalı bir sıcak yenilemede önceki oyun ve sesler devam eder. Geçerli sürüm yüklenince o sahnenin sesleri yeniden kurulur. Gizli sekmede ses duraklar. Sekmeye dönünce ses açılmazsa oyuna bir kez tıklayın. Mac’te ses aygıtı bulunamazsa motor arka planda yeniden dener. 250 ms oyun süresi içinde başlayamayan tek seferlik efektler atlanır. Ortam ve animasyon bağlantıları kalır.

## Fizik Atölyesi

Düşüşü yeniden başlatmak için `physics` sahnesini yeniden açın. Mac'te `target/release/luma-engine --scene physics` ve tarayıcıda [yerel oyun](http://127.0.0.1:5173/?scene=physics) aynı [sahneyi](game/physics.ts) çalıştırır. Başlangıç konumu dünya merkezinden 100 km uzakta. Pirinç küre basamağa çarpıp domino taşlarını devirir. Hareketler fizik motorundan gelir.

[1080p video](output/physics/workshop/physics.mp4) · [Mac ve web ölçümleri](output/physics/workshop/README.md) · [Teknik karar](roadmap/PHYSICS.md)

```ts
scene.ground({ body: 'fixed' })
scene.box({ position: [-1, 4.5, 0], body: 'dynamic' })
scene.sphere({ position: [1, 4.5, 0], body: 'dynamic' })
```

- `body` yazılmazsa nesne sadece çizilir. `fixed` sabittir ve diğer nesnelerle çarpışır. `dynamic` yerçekimiyle hareket eder ve dönebilir.
- Kutu ve küre iki seçeneği de kabul eder. Fizik küresinin çapı her eksende aynı olmalıdır. Düz zemin yalnızca sabit gövde alır. Zeminin sınırından çıkan cisim düşebilir. glTF modellerine otomatik çarpışma şekli eklenmez.
- Dinamik bir nesnede `set` hareketi yeniden başlatır. Verilmeyen alanlar son yazdığınız konum, boyut ve açıdan alınır. Hız sıfırlanır. Yerçekimini sürdürmek için her karede `set` çağırmayın. `remove()` hem görünümü hem fizik gövdesini kaldırır.
- Sahne değiştiğinde veya başarılı sıcak yenilemede fizik baştan kurulur. Kod yenilenirken JSON oyun durumu korunur. Oyuncu, editör, WASM ve JS paketini birlikte güncelleyin.

## Dağ Vadisi

[12 saniyelik kıyı turu](output/contact/bank.mp4) · [Önce ve sonra](output/contact/README.md) · [A01 manzarası](output/valley/valley.mp4) · [WebGPU kıyısı](output/valley/shore-webgpu.png) · [Yüksekten](output/valley/high.png) · [Editör](output/valley/editor.jpg) · [Karşılaştırma](output/valley/README.md)

`valley` sahnesini açın. Vadinin 256 parçası ortak kenarlarda aynı köşeleri kullanır. Ana kamera, güneş ve göl yansıması kendi görüş alanlarındaki parçaları çizer. İlk sürüm sabit bir alan kullanır. Mac’te `npm run editor -- --scene valley` ile veya `npm run web` ardından [tarayıcıda](http://127.0.0.1:5173/?scene=valley) açabilirsiniz.

Çam köklerini, taşları ve otsu bitkileri yerleştirirken modelin alt yüzeyini birden fazla noktada ölçüyoruz. Çakıllar su çizgisi boyunca kümeleniyor. [Denetimlerin tümü](output/contact/README.md#tekrarlama) Node 25 ile `npm run test:contact` komutunda çalışır. Kaynak GLB değişirse `node scripts/footprint.mjs` ile taban örneklerini yenileyin.

Uzaklaştığınızda motor uygun opak taşları otomatik sadeleştirir. Yaklaşınca özgün model geri gelir. **L** hem bitki hem sabit model LOD’unu değiştirir. Yalnızca sabit modelleri karşılaştırmak için Mac’te `--no-static-lod` kullanın veya [web’de tam taş geometrisini](http://127.0.0.1:5173/?scene=valley&staticLod=off) açın. [Vadi ve otomobil karşılaştırması](output/static-lod/README.md) ilk yükleme maliyetini de içerir.

Arazi her mesafede aynı yükseklikleri kullanır. Kamera hareket ettikçe motor, yaklaşacağınız bölgelerin yüzey ayrıntılarını önceden getirir. Bir dosya gecikirse manzara görünür kalır. [İki turluk ölçüm ve görüntüler](output/streaming/README.md) yükleme, bellek ve kare sürelerini gösterir. Özgün tek GLB’yi açmak için Mac’te `--no-stream` kullanın veya [tarayıcıda tam modeli](http://127.0.0.1:5173/?scene=valley&stream=off) açın.

[Üretici](game/valley-field.ts) ve [sahne](game/valley.ts) aynı araziyi örnekler. Tohumu veya yükseklik hesabını değiştirirseniz Node 25 ile `node scripts/valley-land.mjs`, `node scripts/gravel.mjs` ve `node scripts/check-valley-grid.mjs` çalıştırıp modeli yeniden yükleyin. İlk komut GLB ile birlikte `assets/nature/valley/` altındaki 65 dosyayı yeniler. İkisini birlikte dağıtın.

## Açık Okyanus

[13 saniyelik Metal kaydı](output/ocean/ocean.mp4) · [Yüksekten](output/ocean/high.png) · [Su hizası](output/ocean/low.png) · [WebGPU](output/ocean/ocean-webgpu.png) · [Editör](output/ocean/editor.jpg) · [Ölçümler ve sınırlar](output/ocean/README.md)

`ocean` açık okyanusu, `sea` aynı uzun dalgaların kıyıya ulaştığı koyu gösterir. **W** rüzgârı açar ve kapatır. Kısa dalgalar yatışırken uzun dalgalar sürer. Sahne yüklenince deniz zamanı baştan başlar.

Geliştirmede `npm run editor -- --scene ocean` veya `npm run web` ardından [okyanusu](http://127.0.0.1:5173/?scene=ocean) açın. [Model](assets/nature/ocean.glb) hazırdır. Bazalt kemeri yeniden üretmek için Node 25 ile `node scripts/ocean-land.mjs` çalıştırın.

## Ege Koyu

[13 saniyelik Metal kaydı](output/sea/sea.mp4) · [Dalga önü](output/sea/break.png) · [Kıyı, WebGPU](output/sea/shore-webgpu.png) · [Editör](output/sea/editor.jpg) · [Ölçümler ve sınırlar](output/sea/README.md)

`sea` sahnesini açın. **W** rüzgârı durdurur. Açık denizden gelen dalgalar devam eder. Kıyıda suyun nerelere kadar ulaştığını ve ıslak kumun kurumasını izleyin. Geliştirme için `npm run editor -- --scene sea` çalıştırın. Tarayıcı için `npm run web` ardından [denizi](http://127.0.0.1:5173/?scene=sea) veya [kuru koyu](http://127.0.0.1:5173/?scene=sea&water=off) açın.

[Koyun](game/sea.ts) tabanını veya sabit kayalarını değiştirince Node 25 ile `node scripts/sea-land.mjs` çalıştırın. Kum dokuları, taban ve yükseklik verileri aynı GLB’de taşınır. Dalga, akıntı, köpük ve kuruma GPU’da hesaplanır.

## Orman Nehri

[11 saniyelik Metal kaydı](output/river/river.mp4) · [Kayaların çevresindeki akıntı](output/river/top.png) · [Islak kıyı](output/river/bank.png) · [WebGPU](output/river/low-webgpu.png) · [Testler ve ölçümler](output/river/README.md)

`river` sahnesini açın. **W** ile rüzgârı durdurduğunuzda su akmaya devam eder. Editörde `npm run editor -- --scene river`, tarayıcıda `npm run web` ardından [nehir](http://127.0.0.1:5173/?scene=river) veya [kuru yatak](http://127.0.0.1:5173/?scene=river&water=off) kullanılabilir.

Nehir 36 metrede 3,6 metre alçalır. Akıntı sabit kayaların arasından geçer ve köpüğü aşağı taşır. Eğimde ekranda görülen yüzeyler yansır. Su düzleşirken gölün yansıma kamerası devreye girer. [Sahnedeki](game/river.ts) kayaları ya da yatağı değiştirince Node 25 ile `node scripts/river-land.mjs` çalıştırıp GLB içindeki akış haritasını yenileyin.

## Orman Gölü

[11 saniyelik Metal kaydı](output/lake/lake.mp4) · [Sığ kıyı](output/lake/shore.png) · [Su hizasında WebGPU](output/lake/low-webgpu.png) · [İlk ölçümler](output/lake/README.md) · [Yansıma optimizasyonu ve güncel ölçümler](output/lake/visibility.md)

`lake` sahnesini açın. **W** rüzgârı durdurduğunda dalgalar yatışır, **K** editörde ilk kameraya döner. Geliştirme için `npm run editor -- --scene lake` çalıştırın. Tarayıcı oyununda `npm run web` ile [gölü](http://127.0.0.1:5173/?scene=lake) veya [kuru yatağı](http://127.0.0.1:5173/?scene=lake&water=off) açın.

[Sahne](game/lake.ts) normal bir GLB modeli yükler. Modeldeki boş `LumaLake` düğümü su seviyesini ve yüzeyin sınırlarını verir. Kıyıyı gerçek arazi ve kayaların suyla kesişimi belirler. [Teknik açıklama](ARCHITECTURE.md#orman-gölü)

## Yüzey çakışması ve kamera hareketi

Motor uzak konumlarda hesaplama başlangıcını otomatik olarak kameraya yakın tutar. Oyun kodunda dünya koordinatlarını her zamanki gibi kullanın. Konumu TS tarafında erkenden `Math.fround` ile yuvarlamak veya `Float32Array` içine koymak hassasiyeti azaltabilir. Oyuncu, WASM ve oyun paketini birlikte güncelleyin. [Merkez ve 100 km görüntülerini karşılaştırın](output/distance/index.html) veya [hareket ölçümlerine bakın](output/distance/README.md).

[İlk kamera düzeltmesinin 12 saniyelik karşılaştırmasını izleyin](output/stability.mp4). İlk bölümde yan panellerin kırmızı kısımları önde kalmalı. Ortada aynı yerde duran iki kutunun rengi değişmemeli. İkinci bölümde kamera kayarken ince çizgileri ve kırmızı kartın arkasında açılan alanı izleyin. İki motor sürümünün Metal görüntüleri aynı hızda yavaşlatıldı.

Motor, uzaktaki yüzeylerin arasındaki küçük farkları korumak için ana kamerada ve yansımalarda **Reversed-Z** kullanır. Opak yüzeyler aynı derinliği verirse sabit çizim sırasındaki ilk örnek kazanır. Bu davranış otomatik. Tam çakışan yüzeylerde motor hangi malzemeyi istediğinizi bilemez. Farklı üçgenlerle oluşturulan eş düzlemli yüzeyler hâlâ titreşebilir.

![Aralarında 0,5 mm olan yüzeyler ve tam çakışan orta panel](output/depth-comparison.png)

## İnce duvarlar, hareket izleri ve uzak dokular

[Yakın plan videosunda](output/trail.mp4) kırmızı kartın sol kenarına bakın. Kart duvarın 6 cm önünde, sağa doğru gidiyor. Alt sıradaki görüntüler aynı kenarı 16 kat büyütür. Işık testinde kırmızı panel kameranın arkasında kalıyor. Önüne 2 cm kalınlığında bir duvar geldiğinde kameranın gördüğü sıva kendi rengine dönmeli.

![İnce bölme testi ve hareketli kartın arkasında açılan alan](output/surface-comparison.png)

Yerleşik zemine biraz gömülen nesnelerin temas gölgesi artık daha tutarlı. Taş dokusunun ince taneleri, uzakta veya yere çok yatay bakarken yumuşar. Kesik kenarlı glTF bitkilerinde motor, küçültülmüş dokularda yaprakların kapladığı toplam alanı korumaya çalışır. Bu düzeltmeler oyun kodunda ayar gerektirmez.

## Temas gölgeleri ve yansımalar

Sırayla `main`, `studio` ve `chrome` sahnelerini açın. Karşılaştırma galerisinde **Işık, gölge ve yansımalar** seçeneği sekiz sahnenin önceki ve güncel aydınlatmasını gösterir. Kamera, model ve güneş sabit kalır. **Ayrıntı** iki görüntüde aynı bölgeyi büyütür. **Kaydır** geçiş çizgisini hareket ettirir.

[Küre altındaki gölge](http://127.0.0.1:5173/compare/?scene=main&mode=lighting&view=side&zoom=1) · [Pirinç ayağın çevresi](http://127.0.0.1:5173/compare/?scene=studio&mode=lighting&view=side&zoom=1) · [Krom küredeki yansımalar](http://127.0.0.1:5173/compare/?scene=chrome&mode=lighting&view=wipe&zoom=1) · [10 saniyelik Metal çekimi](output/chrome.mp4)

![Kürenin altındaki gölgede önceki ve güncel ışık dağılımı](output/playwright/lighting-main.png)

## Cam atölyesi

`atelier` sahnesini açın. Ortadaki kürede arka duvarın çinilerine ve pencere yansımasına bakın. Kamerayı hafifçe yana kaydırınca ikisinin farklı yönlere hareket ettiğini görebilirsiniz. **V** camdan geçen ışığı kapatır ve tekrar açar. **B** netliği tezgâhın ortasına toplar.

[10 saniyelik Metal çekimi](output/atelier.mp4) · [Canlı WebGPU sahnesi](http://127.0.0.1:5173/?scene=atelier) · [Opak ve saydam görünümü karşılaştır](http://127.0.0.1:5173/compare/?scene=atelier&mode=glass&view=wipe) · [Afterlight incelemesi](reference/AFTERLIGHT.md)

![Cam atölyesinde kehribar, turkuaz ve kırmızı camın ışığı kırışı](output/atelier.png)

[Model](assets/atelier/still-life.glb) geometri, ceviz, pirinç ve çini dokularıyla birlikte [üretim betiğinde](scripts/atelier.mjs) tanımlanır. Sahne tek bir model, güneş ve kamera kullanır. Renk, camın içinde katedilen mesafeye göre değişir. Aynı özellikleri taşıyan başka bir glTF modelini de normal şekilde `scene.model` ile yükleyebilirsiniz.

### Yüzeylere yakından bakış

`atelier-detail` sahnesini açın. Ceviz tezgâhta aşınan verniği, pirinçteki oksit izlerini ve turkuaz kavanozun sırındaki ince çatlakları görebilirsiniz. `atelier` ile genel görünüme dönün. İki kamera da aynı modeli ve güneşi kullanır.

[Yakın plan çekimi](output/atelier-detail.mp4) · [Canlı WebGPU sahnesi](http://127.0.0.1:5173/?scene=atelier-detail) · [Önce ve sonra](http://127.0.0.1:5173/compare/?scene=atelier-detail&mode=before&view=wipe)

![Ceviz tezgâhta pirinç ayaklı kırmızı küre, sırlı kavanozlar ve işlemeli kumaş](output/atelier-detail.png)

Karşılaştırmada kamera ve güneş sabit. Eski kare önceki motor ve modelle çekildi. Güncel modelde [yüzey dokularına](scripts/atelier-surfaces.mjs) ek olarak kavanozların biçimi değişti ve [işlemeli kumaş](scripts/atelier-cloth.mjs) eklendi. Kumaşın kıvrımları sabit. Aşınma desenlerini model taşır. Motor başka modellere kendiliğinden aşınma eklemez.

## Uzak ağaçlar ve bitkiler

[Gövde arkasındaki bitkiler ve güneş gölgeleri](output/plant-culling.md) için motor kadrajdaki opak gövdeleri ve o anki rüzgârı kullanır. Yaprak aralıklarını açık tutar. Kameradan gizlenen bir bitki gölgesi görünüyorsa güneş geçişinde çizilir. Göl yansımasına düşen gölgeler de korunur. `--bench` çıktısında gövde arkasında elenen malzeme parçalarını, üçgenleri ve bitki çizim çağrılarını ayrı görebilirsiniz.

[Ağaçları birlikte çizme](output/tree-batches.md) ana kameranın ve göl yansımasının çizim çağrılarını azaltır. Rüzgârda birbirine değebilen dalların sırası korunur. 1080p’de aynı rotayı karşılaştırmak için `cargo run --locked --release --example plant_culling -- --scene nature --batching` çalıştırın. Göl için `nature` yerine `lake` kullanın.

[Önceki orman karşılaştırmasında](output/forest-performance.md) M3 Pro üzerinde 1080p Quality ayarlarıyla altışar turun ortalaması 46,0 FPS’ten 48,6 FPS’e çıktı. Kadraj dışında kalan ağaç parçaları için kameraya %16,56 daha az bitki üçgeni gönderildi. Gölge filtresinde okuma düzeni değişti. Örnek sayıları ve görüntü çözünürlüğü korundu. 60 FPS hedefi açık.

`nature` ile ormanı açıp patikaya yaklaşın ve geri çekilin. LOD varsayılan olarak açık. **L** ile tam ayrıntıya geçip tekrar açabilirsiniz. Yakın planda özgün model kullanılır. Uzakta gövde, dal, ot ve yaprak yüzeylerindeki üçgen sayısı kademeli olarak azalır. Çamın iğnelerini taşıyan 2.520 yüzey her seviyede kalır.

[6 saniyelik kamera hareketi](output/lod.mp4) · [Canlı orman](http://127.0.0.1:5173/?scene=nature) · [Tam ayrıntı](http://127.0.0.1:5173/?scene=nature&lod=off) · [Görüntü ve maliyet ölçümleri](output/lod.txt)

Mac'te karşılaştırma için `--scene nature --no-lod`, tarayıcıda `?scene=nature&lod=off` kullanılabilir. `--bench` kamera ve güneş gölgeleri için çizilen bitki üçgenlerini tam ayrıntıdaki sayıyla karşılaştırır. [Bitki tanıma kuralları](ARCHITECTURE.md#bitkilerin-rüzgâra-tepkisi) rüzgâr kapalıyken de geçerlidir. TypeScript kodunda değişiklik gerekmez.

### Çok uzaktaki çamlar

`ridge` ile Çam sırtı sahnesini açın. Karşı yamaçtaki ağaçlara bakarken tekerlekle yaklaşın, sonra geri çekilin. **I** yalnızca uzak ağaçların görüntü tabanlı çizimini (Impostor Rendering) değiştirir. **L** kapalıyken her iki yöntem de devreden çıkar. Normal orman patikasında ağaçlar bu özelliği etkinleştirecek kadar uzakta olmayabilir.

[Canlı yamaç](http://127.0.0.1:5173/?scene=ridge) · [Yalnızca geometrik LOD](http://127.0.0.1:5173/?scene=ridge&impostors=off) · [11 saniyelik kamera kaydı](output/impostors.mp4) · [Görüntü ve hız ölçümleri](output/impostors.txt)

![Öndeki çamların arasından görünen uzak sırtlar](output/ridge.png)

Motor aynı çamı 96 açıdan bir kez kaydeder. Her karede en yakın dört görünümü harmanlar. Güneş, sis ve rüzgâr çalışmaya devam eder. Ağaç ekranda büyüdükçe motor özgün üç boyutlu dalları kademeli olarak geri getirir. Geçişte ince dalların ve yaprakların bazı pikselleri değişebilir. Bu özellik [uygun ağaç modellerinde](ARCHITECTURE.md#çok-uzak-ağaçların-çizimi) varsayılan olarak açıktır. Mac'te `--scene ridge --no-impostors` ile karşılaştırabilirsiniz.

### Tepe ve duvar arkasındaki nesneler

`ridge` ile Çam sırtı sahnesini açıp kamerayı döndürün. **O** tuşu, tamamen örtülen nesnelerin ana kamera çiziminden çıkarılmasını (Occlusion Culling) açıp kapatır. Varsayılan olarak açıktır. Pencere veya sekme başlığındaki sayaç, görüş alanı kontrolünden sonra o karede kaç nesnenin elendiğini gösterir. Sayaç aralıklı yenilenir. Mac'te karşılaştırma için `--scene ridge --no-occlusion` kullanabilirsiniz.

[Sayaçlı 12 saniyelik kayıt](output/occlusion.mp4) · [Eleme açık](http://127.0.0.1:5173/?scene=ridge) · [Eleme kapalı](http://127.0.0.1:5173/?scene=ridge&occlusion=off) · [Hız ve görüntü ölçümleri](output/occlusion.txt)

İlk altı saniyede kamera yamaçtan yükselir. İkinci çekimde duvarın köşesini geçerken ağaçlar görünür ve elenen nesne sayısı düşer. Motor rüzgârda sallanan dalları, uzak ağaçların görüntü tabanlı çizimini ve iki temsil arasındaki geçişi hesaba katar. Gölgeler ve dolaylı aydınlatma için gerekli çizimler sürer. [Desteklenen engeller](ARCHITECTURE.md#kameradan-tamamen-örtülen-nesneler) arasında kesintisiz arazi ağları ve geniş opak yüzeyler bulunur.

## Ormanda rüzgâr

`nature` ile ormanı açın. **W** rüzgârı kapatır ve tekrar açar. Varsayılan olarak açık gelir. Aynı esinti patikadan geçerken çimenler hızlı, eğrelti otları daha yumuşak, çam tepeleri daha ağır hareket eder. Kökler yerinde kalır. Dalların ve yaprakların güneş gölgeleri de onlarla birlikte hareket eder.

[16 saniyelik Metal kaydı](output/wind.mp4) · [Canlı orman](http://127.0.0.1:5173/?scene=nature) · [Rüzgârsız orman](http://127.0.0.1:5173/?scene=nature&wind=off) · [Ölçümler](output/wind-check.txt)

Videoda ilk dört saniyede çam tepelerine, sekizinci saniyeden itibaren patikadaki gölgelere bakın. Dört planda da kamera sabit. Oynatma hızı saniyede 30 kare. Her kareyi motor üretti.

Kendi modeliniz için yerel kökü zeminde, Y ekseni yukarı bakan tek bir bitki kullanın. Örneğin `pine_01.glb`, `fern.glb` ve `grass-tall.glb` adları farklı esneklikler seçer. Modelde en az bir çift yüzlü, alfa maskeli ince yaprak malzemesi gerekir. Bir dosyanın içindeki birden fazla ağaç ayrı ayrı algılanmaz. [Desteklenen adlar ve sınırlar](ARCHITECTURE.md#bitkilerin-rüzgâra-tepkisi)

Mac'te `--scene nature --no-wind`, tarayıcıda `?scene=nature&wind=off` ile hareketsiz başlayabilirsiniz. `--sky-time` ve `skyTime` bulutların ve bitkilerin ortak saatini ayarlar. Sabit gökyüzü seçimi bitkileri durdurmaz. Aşağıdaki eski ışık ve kamera karşılaştırmaları rüzgârsızdır.

## Yapraklardan süzülen ışık

`nature` ile ormanı açın. Patika kenarındaki eğrelti otlarının aydınlık uçlarına ve arkadaki ağaç gövdelerine bakın. Yapraklar güneşin yönüne ve kendi renklerine göre ışık geçirir. Yoğun ağaç örtüsünde zemine yakın pus, kameradan uzaklaştıkça belirginleşir. İki etki de kendiliğinden çalışır.

[Karşılaştırma çizgisini kaydırın](http://127.0.0.1:5173/compare/?scene=nature&mode=before&view=wipe) · [Ormanı açın](http://127.0.0.1:5173/?scene=nature) · [Ölçümler](output/leaf-check.txt)

![Aynı açıdan orman ve arkadan aydınlatılmış eğrelti otu](output/leaf-comparison.png)

Orman örneğinde güneş yönü `[0, 2, -1]` oldu. İki sürümün görüntülerini de bu ışıkla aldık. [Eğrelti otu testinde](examples/leaf_check.rs) parlak, soluk piksellerin sayısı 1.542'den 828'e indi. Ormanda 1080p hızlı kamera hareketinde büyük parlaklık sıçramalarının oranı %8,88'den %4,34'e düştü. Ağaç tepelerinde iki piksel arayla ölçülen kontrast da 33,02'den 24,90'a indi.

## Işık huzmeleri ve netlik

`hall` ile ışık galerisine girin. Soldaki pencere aralıklarından geçip heykelin üzerinden sağ duvara uzanan güneş ışığını izleyin. **F** aynı kamerada hacimsel sis ile önceki basit sis arasında geçiş yapar. Hacimsel sis varsayılan olarak açıktır. Bu çalışma alanında başlamak için [Mac uygulamasını](#mac-uygulamasını-oluşturma) açabilirsiniz.

[Galeride 10 saniyelik çekim](output/hall.mp4) · [Canlı galeri](http://127.0.0.1:5173/?scene=hall) · [İki sis yöntemini karşılaştır](http://127.0.0.1:5173/compare/?scene=hall&mode=fog&view=wipe)

![Aynı pencere açıklıkları ve güneşle basit ve hacimsel sis](output/playwright/fog-hall.png)

**B** tuşu sığ alan derinliğini açar. Netlik düzlemi kameranın baktığı noktadan geçer. `nature` ile ormana geçin. İlk plandaki eğrelti otları ve uzaktaki çamlar yumuşarken ortadaki patika net kalır. Bu özellik başlangıçta kapalıdır. F ve B tüm sahnelerde birbirinden bağımsız çalışır.

[Ormanda alan derinliği](http://127.0.0.1:5173/compare/?scene=nature&mode=dof&view=wipe) · [Canlı orman](http://127.0.0.1:5173/?scene=nature&dof=1)

## Gökyüzü ve gün batımı

`sky` ile terası açın. Büyük bulutun sağa ilerleyişini ve küredeki yansımasını izleyin. `sunset` ile aynı kameradan gün batımına geçin. İki sahnede yalnızca güneş yönü farklıdır. **C** tuşu kamerayı koruyarak eski HDR panorama ile hareketli gökyüzü arasında geçiş yapar. Bu tuş tüm sahnelerde çalışır.

[10 saniyelik hızlandırılmış kayıt](output/sky.mp4) · [Canlı gün batımı](http://127.0.0.1:5173/?scene=sunset) · [Gündüz ve gün batımı](http://127.0.0.1:5173/compare/?scene=sky&mode=sunset&view=wipe) · [20 saniyelik bulut hareketi](http://127.0.0.1:5173/compare/?scene=sky&mode=motion&view=wipe)

![Aynı terasta iki farklı güneş açısı](output/playwright/day-dusk.png)

Bulutlar tüm sahnelerde kendiliğinden hareket eder. Güneşin yönü `scene.sun` ile belirlenir. Videoda [kayıt örneği](examples/timelapse.rs) iki yön arasında geçiş yapar ve 50 saniyelik rüzgârı 10 saniyeye sığdırır. Canlı sahnelerde otomatik gece ve gündüz döngüsü yoktur.

## Kadraj dışındaki yansımalar

`chrome` ile Krom sahnesini açın. Başlangıç açısında kameranın arkasına dizilmiş 17 kiremit renkli sütunu kürenin içinde görebilirsiniz. **R** tuşuyla yerel yansımaları kapatıp açın. Her iki durumda da ekran uzayı yansımaları (SSR), gökyüzü, gölgeler ve dolaylı ışık çalışır. `car` ile otomobile geçip ön camdaki ve kaportadaki yansımaları karşılaştırın.

[Canlı Krom sahnesi](http://127.0.0.1:5173/?scene=chrome) · [Krom karşılaştırması](http://127.0.0.1:5173/compare/?scene=chrome&mode=reflection&view=wipe) · [Otomobil karşılaştırması](http://127.0.0.1:5173/compare/?scene=car&mode=reflection&view=wipe)

![Krom kürede kamera arkasındaki sütunların yansıması](output/playwright/reflection.png)

## Dolaylı ışığı gözle deneme

`studio` sahnesini açın. Sağdaki beyaz kaideye ve zemindeki gölgesine bakın. `studio-blue` ile kameranın sağında, görüntünün dışında kalan duvarı mavinin bir tonuna çevirin. Güneş, kamera, kaide ve arkada gördüğünüz kırmızı duvar aynı kalır. Gölgede duvardan seken ışığın rengi değişir.

**G** tuşu kamerayı oynatmadan iki yöntem arasında geçiş yapar. Varsayılan hibrit GI, sahnenin içindeki 4.000 noktadan topladığı ışığı (DDGI) görüntüdeki yakın yüzeylerden hesaplanan ışıkla (SSGI) birleştirir. DDGI kapandığında gölgedeki renk farkı büyük ölçüde kaybolur. Parlak yüzeylerde duvarın yansımasını hâlâ görebilirsiniz. **R** ve **G** birbirinden bağımsızdır. Her geçişten sonra ışığın oturması için yaklaşık 30 kare bekleyin.

[Canlı ışık odası](http://127.0.0.1:5173/?scene=studio) · [SSGI ve hibrit GI](http://127.0.0.1:5173/compare/?scene=studio&mode=gi&view=wipe) · [Kırmızı ve mavi duvar](http://127.0.0.1:5173/compare/?scene=studio&mode=wall&view=wipe)

![Işık odasında sağdaki kaide ve zemine duvardan seken ışık](output/playwright/gi.png)

Galeri toplam 80 görüntü çifti sunar. **Metal ve WebGPU** seçeneği aynı sürümün iki platformdaki çıktısını karşılaştırır. Küp ve küre için iki Three.js referansı da var. UE5 karesi seçildiğinde dosya yalnızca yerel tarayıcıda açılır.

**UE5 ile karşılaştırma** için [çekim tarifini](reference/UE5.md) izleyin. [Galeride](output/compare.html) **Hizalama** iki görüntünün üzerine aynı küp ve küre sınırlarını çizer. 1920 × 1080 PNG seçildiğinde **Üçlü** görünüm açılır. **UE5 çekim bilgileri** bölümünden ayarları görüntünün SHA-256 özetiyle kaydedip tekrar açabilirsiniz. Ayrı bir bilgisayara taşımak için `npm run reference:pack` ile oluşturulan `output/Luma-UE5.html` dosyası yeterlidir. Gerçek UE5 görüntüsü hâlâ bekleniyor.

**Ufuk çizgisi** seçeneği [temel sahnede](http://127.0.0.1:5173/compare/?scene=main&mode=horizon&view=wipe) ve [fenerde](http://127.0.0.1:5173/compare/?scene=lantern&mode=horizon&view=wipe) düz zeminin uzaktaki sınırını gösterir. Kamera yere yakınken geniş zeminlerin uzak kenarları gökyüzüne yumuşak geçer. [Ölçümler](output/horizon/results.txt) küçük platformları, yakındaki kenarları ve 150 metredeki bir nesneyi de kapsar.

![Three.js ve Luma, aynı sahne](output/playwright/comparison.png)

## Geliştirme

Proje kökünden çalışın. Kurulu ortamda native için `npm run dev`, tarayıcı için `npm run web` yeterli. Temiz bir makinede önce Node.js, npm, Rust ve macOS komut satırı geliştirme araçları gerekir. Denenen ortam Apple Silicon, rustc 1.93.1 ve Node 25.9.0.

```sh
npm ci
npm run dev
```

Doğrudan otomobili açmak için `npm run dev -- --scene car` kullanın. Diğer seçenekler `main`, `architecture`, `nature`, `studio`, `studio-blue`, `chrome`, `sky`, `sunset`, `hall`, `atelier`, `atelier-detail`, `ridge`, `lake`, `river`, `sea`, `ocean`, `valley`, `physics`, `flight` ve `input`. Fener için `--model` kullanılır. DDGI'yi kapatmak için Mac'te `--ssgi`, tarayıcıda `?scene=studio&gi=ssgi` kullanın. Yerel yansımaları kapatmak için `--ssr` veya `?scene=chrome&reflections=ssr` kullanın. Sabit panorama için `--static-sky` veya `?scene=sky&sky=static` kullanın. Rüzgâr saatini 20 saniye ileriden başlatmak için `--sky-time 20` veya `?scene=sky&skyTime=20` ekleyin.

Camı opak görmek için `--scene atelier --no-glass` veya `?scene=atelier&glass=off` kullanın. Galeride basit sis için `--scene hall --simple-fog` veya `?scene=hall&fog=simple`, sığ alan derinliği için `--scene hall --dof` veya `?scene=hall&dof=1` kullanın. Yeni bir TypeScript ayarı gerekmez. Kapalı salonlarda kamerayı tam tur döndürürseniz duvarların dışına çıkabilirsiniz.

Mac paketini güncellemek için `npm run app` komutu kaynaklardan yeni bir sürüm üretir ve imzayı kontrol eder. Paket içindeki oyun kodu derleme anındaki kopyadır. Canlı kod yenileme için geliştirme komutlarını kullanın.

Web için gereken WASM hedefini ve Cargo.lock ile eşleşen CLI sürümünü bir defa kurun. Geliştirme betiği önce yerel `.tools/wasm-bindgen` dosyasına, ardından PATH'e bakar.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
npm run web
```

[Canlı sahne](http://127.0.0.1:5173/) ve [karşılaştırma](http://127.0.0.1:5173/compare/) aynı yerel sunucudan açılır. Karşılaştırma dosyası çevrimdışı da çalışır. Canlı sahne WebGPU ister. Chrome'da denendi.

- Menü veya bağlantı üzerinden sahne seçebilirsiniz. Örneğin [avlu](http://127.0.0.1:5173/?scene=architecture) bağlantısı doğrudan ilgili sahneyi yükler.
- Etkin sahnenin TypeScript dosyasını kaydedin. Oyun modülü iki platformda da otomatik değişir. Rust ve WGSL düzenlemeleri yeniden derleme gerektirir.
- Oyun durumunu saklamak için `scene.state` kullanın. Başarılı yenilemede sahne tanımı tekrar çalışır. Yüklenmiş GPU modelleri önbellekte kalır. Eski nesne tanıtıcılarını saklamayın.
- TypeScript veya ilk kurulum hatasında önceki oyun çalışır. Dosyası eksik modeller interaktif görünümde atlanır. Konsolu kontrol edin. Değiştirdiğiniz model dosyasını aynı adla yeniden yüklemek için uygulamayı yeniden başlatın.

## Oyun yazma

[Tip tanımları](ts/engine.ts) API'nin kaynağıdır. Metre, Y yukarı, sağ el koordinatları ve sRGB renkleri kullanılır. Nesne dönüşleri radyan, kameranın dikey görüş açısı derece, zaman saniyedir. Küre boyutu çapı belirtir.

```ts
import type { Scene } from '../ts/engine'

export default function main(scene: Scene) {
  scene.ground()
  scene.sun()
  const box = scene.box({ position: [-1.28, 0.9, 0], size: 1.8, yaw: -0.57 })
  scene.sphere({ position: [1.23, 0.98, 0], size: 1.96 })
  scene.onUpdate(({ time }) => box.set({ yaw: -0.57 + 0.3 * time }))
}
```

Kutuyu ve küreyi silip `scene.model('assets/sample.glb', { size: 2.5 })` ekleyerek aynı ışıkta modeli görebilirsiniz. Örnek Lantern bir metre yüksekliğe normalize edilir. Diğer modellerin özgün koordinatları ve ölçeği korunur. `size` modelde ölçek çarpanıdır. `assets/` altına yerleştirdiğiniz glTF dosyalarında dış .bin ve dokuları da göreli dizin yapısıyla birlikte kopyalayın.

Oyun kodunu DOM ve Node API'lerinden bağımsız tutun. Geliştirme sunucusu yereldir. Yalnızca güvendiğiniz oyun kodunu çalıştırın.

## Görüntü hattı

| Katman | Uygulama |
|---|---|
| Sahne | hecs, görünürlük kontrolü, aynı geometri için toplu çizim |
| Atmosfer | Tekli Rayleigh ve Mie saçılması, hareketli hacimsel bulutlar, bulut gölgeleri ve 64 katmanlı hacimsel sis |
| Işık | GGX, pürüzlülüğe göre filtrelenmiş çevre ışığı, altı yönden yerel HDR yansıma haritası ve 20 metreye uzanan ekran uzayı yansımaları |
| Gölge | Üç sabitlenmiş kademe, yakında PCSS, uzakta PCF, dördüncü katmanda zemin teması veya gökyüzü kapanması, isteğe bağlı beşinci katmanda 16 yerel gölge yüzü |
| Geometri | Reversed-Z, opak ve alfa maskeli yüzeyler için ayrı geçişler, sıralı saydamlık, hareket vektörleri |
| Cam | Ön ve arka yüzeyde ışık kırılması, renk soğurması ve pürüzlülüğe bağlı bulanıklık |
| Dolaylı ışık | Yerel DDGI, sabit sahnede ikinci ışık sekmesi, yakın yüzeylerde SSGI ve AO |
| Görüntü | Beş örnekli kübik filtreyle TAA, isteğe bağlı alan derinliği, otomatik pozlama, üç ölçekli bloom, analitik AgX yaklaşımı |

Kameranın hedefi çevresindeki yaklaşık 16 × 8 × 16 metrelik hacimde kadraj dışındaki yüzeyler de dolaylı ışığa katkıda bulunur. Sınıra yaklaştıkça çevre ışığı ve SSGI ağırlık kazanır. İnce duvarlardan ışık sızabilir. Hızlı değişimlerde ışık birkaç kare gecikebilir. Pozlama sahne parlaklığından gelir. B ile açılan alan derinliği sabit f/1,2 değerini kullanır. Diyafram, ISO ve enstantane için ayrı kullanıcı ayarları yoktur. Saydamlığın önünde veya ince kenarlarda bulanıklık hataları oluşabilir.

Yerel yansıma haritası tek noktadan kayıt alır. Yüzeyin merkezden uzaklığı arttıkça yansımanın konumu kayabilir. Saydam yüzeyler bu haritadan ışık alır ancak kendileri haritaya çizilmez. Ayna içinde ayna gibi art arda yansımalar hesaplanmaz.

Gökyüzü ve parlak yansımalar aynı hacimsel bulut hesabını kullanır. Işık geçirgenliği zemine yaklaşık olarak yansıtılır. Bulut görüntüsü 15 kare kadar geriden gelebilir. Çok pürüzlü yüzeylerde ve dağınık ışıkta HDR panorama katkısı sürer. Avludaki havuzun dalgaları sabit geometridir. Göl, nehir, deniz ve okyanus için [ayrı su sahneleri](output/water/README.md) bulunuyor.

İçe aktarıcı statik ve [iskeletli](#turna-göleti) glTF 2.0 üçgenlerini, GLB, JPEG/PNG, köşe renkleri (`COLOR_0`), normal, metalik, pürüzlülük, AO ve emisyon haritalarını destekler. Malzeme başına tek UV kümesi kullanır. `KHR_materials_emissive_strength` ile emisyon şiddetini, `KHR_materials_clearcoat` ile vernik miktarı ve pürüzlülüğünün hem katsayılarını hem dokularını okur. Cam için `KHR_materials_transmission`, `KHR_materials_volume` ve `KHR_materials_ior` okunur. Geçirgenlik ve kalınlık dokuları desteklenir. Verniğe özgü normal haritası, Draco ve KTX2 bu sürümde yoktur. Model çözme ve GPU'ya yükleme ilk gösterimde duraklamaya neden olabilir.

Cam hesabı ekranda görülen yüzeylere ve yerel yansıma haritasına dayanır. Kadraj dışında, kesişen cisimlerde ve üst üste gelen cam katmanlarında hatalar görülebilir. Camın zemine düşürdüğü renkli ışık desenleri henüz hesaplanmıyor. Ayrıntılar için [malzeme kararlarına](ARCHITECTURE.md#cam-ve-malzeme-ayrıntıları) bakın.

## İlk model yüklemesini ölçme

Mac'te her komut sahneyi yeni bir süreçte, 1920 × 1080 ve varsayılan kaliteyle açar.

```sh
npm run build
cargo run --release --locked -- --scene nature --bench-load
cargo run --release --locked -- --scene ridge --bench-load-detail
cargo run --release --locked -- --model --bench-load
```

`--bench-load` ile motor kurulumu (`setup`), ilk kare (`first`) ve ikisinin toplamı (`total`) milisaniye cinsinden yazılır. İlk 32 kareden sonra aynı kamerada 60 karenin ortalaması ve 95. yüzdeliği gelir. Ölçüm GPU bitişini bekler. İşletim sistemi dosya önbelleğini temizlemez.

`--bench-load-detail` dosya okuma, resim çözme, dokuların küçük seviyelerini üretme ve uzaktaki ağaçların ilk kayıtlarını ayırır. Ek beklemeler nedeniyle hız karşılaştırmasını normal `--bench-load` ile yapın. `later` satırı kalan 91 karede yeni bir model, dosya veya ağaç kaydı olup olmadığını gösterir.

[M3 Pro ölçümünde](output/load-check.txt) ormanın ilk karesi 516 ms’den 316 ms’ye, çam sırtınınki 372 ms’den 238 ms’ye, fenerinki 269 ms’den 159 ms’ye indi. [Yükleyici](ARCHITECTURE.md#ilk-kare-ve-model-hazırlığı) Mac’te büyük dokuları paralel çözüyor. İki platform da malzeme dokularını aynı filtreyle daha az geçici bellek kullanarak küçültüyor. İlk gösterimde hâlâ kısa süreli duraklama olabilir. Sürekli FPS artışı doğrulanmadı.

## Metal ve WebGPU görüntülerini karşılaştırma

[Çevrimdışı kare inceleyiciyi](output/platform/index.html) açıp grafikte bir kare seçin. Beyaz çizgi iki platformun önizlemelerini ayırır. Sağdaki büyütmeler aynı konumdan kesilmiş kayıpsız pikselleri gösterir. Örneğin **Orman** sahnesinde **En büyük kanal farkı** ölçüsünü seçip **En yüksek değere git** düğmesine basın. [Ölçüm raporu](output/platform/report.txt) ve [kare tablosu](output/platform/metrics.tsv) güncel çekimi ve önceki sürümlerle farkları açıklar.

Yeni bir karşılaştırma için macOS'ta `npm run test:platform` çalıştırın. Kurulu Chrome, WebGPU, `wasm32-unknown-unknown`, kilit dosyasındaki sürümle uyumlu `wasm-bindgen` ve proje bağımlılıkları gerekir. Playwright CLI ilk çalıştırmada npx üzerinden gelir. Yerel çalıştırıcı kullanacaksanız `PWCLI` ile yolunu belirtin.

Komut iki hedefi derler. Küp ve küre, fener, orman ve cam atölyesi için aynı oyun paketini, sabit zaman adımını ve kamera rotasını kullanır. 148 çift 1080p PNG, ölçümler ve ayrı bir `review/index.html` inceleyicisi `output/playwright/platform-frames-*/` altında yeni bir dizine yazılır. Her çalıştırma için yaklaşık 1 GB boş alan ayırın. Kayıt süresince oyun dosyalarını değiştirmeyin. Test eksik veya gecikmiş karelere karşı denetimler yapar. Görsel kabul için ölçümleri ve ayrıntıları ayrıca inceleyin.

## Mac performans testi

M1 MacBook ve diğer Apple Silicon bilgisayarlarda aynı testi tekrarlamak için geliştirme Mac’inde `npm run bench:pack` çalıştırın. Üretilen `output/Luma-Mac-*.zip` dosyasını hedef bilgisayarda yazılabilir bir klasöre çıkarın. Dosyaları birlikte tutup **Luma Testi.command** dosyasını çift tıklayın. Test Mac’inde npm, Rust veya ağ bağlantısı gerekmez. Uygulama yerel imzalıdır, Apple noter onayı yoktur. [Paketin kullanım notları](scripts/mac/Kullanim.txt) güç koşullarını ve rapora giren verileri açıklar.

Her çalıştırma yeni bir `Sonuc-*` klasörü oluşturur. `Luma.html` dosyası tüm ölçümleri içerir ve çevrimdışı açılır. Her sahneye üç tur ayrılır. İlk sahne sırayla değişir. Her turda 32 ısınma karesinden sonra aynı 180 kamera konumu çizilir. Tek sahnenin sıralı süreleri için `cargo run --release --locked -- --scene main --bench-frames` kullanabilirsiniz. `frames_ns` satırı süre ölçümü bitince yazılır.

### Başka bir Mac’ten gelen ölçümü kontrol etme

`npm run bench:review -- Luma.html` veya `npm run bench:review -- olcum.tsv` ile ham kare sürelerini inceleyin. Komut HTML’deki kodu çalıştırmadan dokuz turun sırasını ve ölçüleri kontrol eder. Güç ile yük aralığını, sahne başına süreleri, 60 FPS bütçesini aşan kare sayısını ve üç dosyanın SHA-256 özetlerindeki farkları gösterir. Karşılaştırma için varsayılan olarak aşağıdaki M3 Pro raporunu kullanır. Yeni bir paketle ölçüm aldıysanız ikinci argüman olarak aynı paketle üretilen referans raporunu verebilirsiniz.

Donanım adı ve uygulama, oyun paketi, fener dosyası özetleri raporun içinden gelir. Bu bilgiler cihazın kaynağını kanıtlamaz. Orman varlıkları ayrıca özetlenmez. D06 ve D07 için kaynağı, koşulları ve her sahnenin sürelerini ayrıca inceleyin.

[Önceki Mac paketinde Apple M3 Pro üzerinde alınan 1.620 kareyi inceleyin](output/mac-metal.html) · 1920 × 1080 · Quality · Metal · ayrıntılı GPU ölçümü kapalı

| Sahne | Ortalama | p95 | FPS | 60 FPS süresini aşan kare |
| --- | ---: | ---: | ---: | ---: |
| Küp ve küre | 12,96 ms | 18,02 ms | 77,2 | 64 / 540 |
| Fener GLB | 9,77 ms | 11,99 ms | 102,4 | 0 / 540 |
| Orman | 23,94 ms | 28,24 ms | 41,8 | 540 / 540 |

Ufuk düzeltmesiyle paketlenen sürümde temel sahnenin ilk turunda 59, ikinci turunda 1, üçüncü turunda 4 kare sınırı aştı. İlk tur dahil üçü de raporda. [Dönüşümlü hız testinde](output/horizon/results.txt) eski sürümün de ilk turu daha yavaştı.

Her satır 540 kareyi birlikte değerlendirir. FPS, toplam kare sayısının toplam saniyeye oranıdır. p95 için sıralı sürelerin %95’ine karşılık gelen sıra yukarı yuvarlanır. Sınır kontrolü yuvarlama öncesi 1/60 saniye üzerinden yapılır. Ölçümde işlemci her karede GPU’yu bekler. Pencere sunumu ve ilk yükleme dahil değildir. Adaptör bağlıydı, pil %39–40 arasındaydı. Güç ve arka plan yükü sonuçları etkileyebilir. **M1 MacBook doğrulaması hâlâ açık.**

## Canlı oynanış süreleri

[H06 · Yansımaları karşılaştır](output/reflections/index.html) · [Kare farkları ve ölçüm yöntemi](output/reflections/README.md). Çam Geçidi’nde değişmeyen küp yüzeyleri korunuyor. M3 Pro’da 1080p Quality ile aynı oturumda üçer çiftin ortalaması Metal’de 39,2’den 41,6 FPS’ye, Chrome’da 38,4’ten 40,9 FPS’ye çıktı. 60 FPS hedefine henüz ulaşılmadı.

[H01 başlangıç ölçümünün zaman çizelgesinde](output/live/index.html) platform ve tur seçip en yavaş kareye gidebilirsiniz. [H01 deneyi ve tekrar komutları](output/live/README.md) Metal sunumunu, Chrome geri bildirimini, CPU sürelerini ve ayrı GPU profillerini içeriyor. 1080p Quality ile M3 Pro’da Metal 38,5–39,5 FPS, Chrome 34,9–37,7 FPS aralığında kaldı. Normal oyuncunun görüntü ayarları korunuyor. Arşivden doğrulama için `node scripts/live/report.mjs --check` yeterli.

## GPU sürelerini ölçme

**H** ile ölçümü açıp kapatın. Mac'te pencere başlığı ortalama GPU süresini ve en uzun bir veya iki aşamayı gösterir. Terminalden başlattıysanız **H** ile kapatırken tam tablo yazılır. Tarayıcıda en uzun sekiz aşamayı görebilirsiniz. Ölçüm varsayılan olarak kapalıdır. Zaman sayacı desteklenmiyorsa sahne çalışmayı sürdürür.

[Çam sırtı ve canlı panel](http://127.0.0.1:5173/?scene=ridge&profile=1) · [Ayrıntılı bitki ölçümü](http://127.0.0.1:5173/?scene=ridge&profile=detail) · [Panel görüntüsü](output/playwright/gpu-profile.png) · [Metal ölçümlerini karşılaştır](output/gpu-profile.html)

```sh
npm run build
cargo run --release --locked -- --scene ridge --bench --profile
cargo run --release --locked -- --scene ridge --bench --profile-detail
cargo run --release --locked -- --scene chrome --bench-sun --profile
```

**Standart ölçüm** çizim sırasını ve geçişleri korur. **Ayrıntılı ölçüm** opak yüzeyler, yapraklar dahil alfa maskeli yüzeyler ve uzak ağaçların geçişleri için ayrı çizim geçişleri açar. Bu ayrım süreleri etkileyebilir. Hız karşılaştırmaları için aynı sahneyi ölçüm kapalıyken de çalıştırın.

Üstteki GPU süresi, ilk ölçülen geçişin başlangıcıyla son bitiş arasındaki süredir. Aşamalar örtüştüğü için satırları toplamayın. **Ham ms** geçişin zaman aralığını, **Ort. ms** ise önceki görüntünün hazır olmasını bekleyen aşamalar için bu bekleme çıkarıldıktan sonra kalan tahmini süreyi gösterir. **Etkin ms** yalnızca çalışılan kareleri sayar. Ortalama ve **p95** hesaplarına önbellekten kullanılan kareler sıfır süreyle girer. Karelerin %95'i p95 değerinde veya altında tamamlanır.

Canlı panel son 180 geçerli kareye kadar veri toplar. `--bench` 32 ısınma karesinden sonra 180 karelik bir kamera turu çalıştırır. Tek başına `--capture` ile ölçüm açılırsa kaydedilen kare raporlanır. CPU ve GPU'yu her karede eşitleyen hız testi, pencere açıkken gördüğünüz FPS'den farklı sonuç verebilir.

### Uyarlamalı ekran ışığı

[Hız ve görüntü karşılaştırmasında](output/adaptive-light.txt) aynı 14 örnek korunur. Yalnızca gerekli yüzeylerden renk okunur. Yansıma ışınının bulduğu derinlik yeniden kullanılır. Ayrı ışık geçmişi deneyi hareket farkını artırdığı için varsayılan sürüme alınmadı.

[Kararlı bölgelerde ortam kapanması](output/ambient-reuse.txt) için motor, mevcut derinlik haritasındaki tüm olası örneklerin aynı sonucu vereceği alanları bulur. Zemin temasında yalnızca boş örnekler, gökyüzü kapanmasında tamamen açık veya tamamen kapalı alanlar atlanır. Sahne değiştiğinde aynı karede tam filtreye dönülür. Metal’de doğrulamak için `cargo test --release --locked --lib retained_ambient_bounds -- --ignored` çalıştırın.

Hareketli karşılaştırma için proje dizininde `npm run build` sonrasında referans sürümle `cargo run --release --locked --example light_motion -- --record light-frames` çalıştırın. Aynı sahneleri ve aynı örnek kodunu kullanan yeni sürümde `cargo run --release --locked --example light_motion -- --compare light-frames` ile 108 kareyi karşılaştırın. Kayıt için yeni bir dizin kullanın. Ölçüm renk farklarını raporlar, görsel kabulü otomatik karara bağlamaz.

## Doğrulama

Gece Vardiyası için `npm run night:assets -- --check`, `npm run test:night:lens` ve `npm run test:night` çalıştır. Dört eşlenmiş kamerayı, editörün iki dilini, seçilen nesneleri ve tur geçişlerini ayrı incele. [Film kaydı ve tekrar üretim](scripts/night/README.md)

[Turna Göleti deneyi](output/animation/README.md#yeniden-çalıştırma) iki platformda klipleri, uzak konumları ve yükleme gecikmesini sınar. [Geçiş deneyi](output/transitions/README.md#yeniden-çalıştırma) yarıda yön değiştirme ve anlık geçişi aynı rotada karşılaştırır. [Ses deneyi](output/sound/README.md#yeniden-çalıştırma) konuma bağlı karışımı ve canlı çıkışı ayrı ölçer. [Yaşam döngüsü deneyi](output/sound/lifecycle/README.md#yeniden-çalıştırma) bekleyen indirmeleri, hatalı yenilemeyi, gizli sekmeyi ve çıkış kesintisini sınar.

**`npm run test:render`** macOS üzerinde TypeScript sahnelerini derler ve 19 deneyi baştan çalıştırır. İlk başarısız ölçümde durur. Önceden kaydedilmiş görüntülere ihtiyaç duymaz. Diğer sistemlerde yalnız CPU doku testi çalışır. Aşağıdaki komutlar ayrı testleri, 1080p görüntüleri ve performans ölçümlerini üretmek içindir.

```sh
npm test
cargo run --release --locked --example lake_check
cargo run --release --locked --example lake_culling
cargo run --release --locked --example lake_culling -- --bench
npm run test:platform -- --scene lake
npm run test:platform -- --scene river
npm run test:platform -- --scene sea
npm run test:platform -- --scene ocean
npm run test:platform -- --scene valley
npm run test:platform -- --scene valley --bank
node scripts/check-static.mjs
node scripts/valley-stream.mjs --check
node scripts/check-stream.mjs .tools/b02/run-$(date +%s)
cargo build --release --locked --example distance_check
mkdir -p .tools/b03
node scripts/check-distance.mjs .tools/b03/valley-$(date +%s)
node scripts/check-distance.mjs .tools/b03/ocean-$(date +%s) ocean
npm run test:contact
cargo run --release --locked --example ocean_check -- .tools/ocean/shots
cargo test --locked --all-targets
cargo test --release --locked --lib -- --ignored --test-threads=1
cargo run --release --locked --example wind_check
cargo clippy --locked --all-targets -- -D warnings
cargo run --release -- --capture output/metal.png --bench
for demo in car architecture nature studio studio-blue chrome sky sunset hall atelier atelier-detail; do
  cargo run --release -- --scene "$demo" --capture "output/$demo.png" --bench
done
cargo run --release -- --model --capture output/lantern.png --bench
cargo run --release -- --scene studio --ssgi --capture output/ssgi/studio.png
cargo run --release -- --scene chrome --ssr --capture output/ssr/chrome.png --bench
cargo run --release -- --scene sky --static-sky --capture output/static/sky.png --bench
cargo run --release -- --scene sky --sky-time 20 --capture output/sky-later.png
cargo run --release -- --scene hall --simple-fog --capture output/simple/hall.png --bench
cargo run --release -- --scene hall --dof --capture output/dof/hall.png --bench
cargo run --release -- --scene nature --dof --capture output/dof/nature.png --bench
cargo run --release -- --scene nature --bench-sun
cargo run --release --locked --example depth_check -- output/depth.png
cargo run --release --locked --example motion_check -- output/motion.png
cargo run --release --locked --example motion_check -- --near output/motion-near.png
cargo run --release --locked --example motion_check -- --far
cargo run --release --locked --example leaf_check
cargo run --release --locked --example lod_check
cargo run --release --locked --example impostor_check
cargo run --release --locked --example impostor_check -- --bench
cargo run --release --locked --example occlusion_check
cargo run --release --locked --example occlusion_check -- --bench
cargo run --release --locked -- --scene ridge --no-occlusion --bench
cargo run --release --locked -- --scene ridge --capture output/ridge.png --bench
cargo run --release --locked --example foliage_check -- --hd
cargo run --release --locked --example foliage_check -- --fast --hd
cargo run --release --locked --example contact_check
cargo run --release --locked --example wall_check
cargo run --release --locked --example ground_check -- output/ground.png
cargo run --release --locked --example horizon_check
cargo run --release --locked --example texture_check -- --forest
cargo run --release --locked --example exposure_check
cargo run --release --locked --example gi_check
cargo run --release --locked --example reflection_check
cargo run --release --locked --example sky_check
cargo run --release --locked --example optics_check
mkdir -p output/opaque output/dof
cargo run --release --locked -- --scene atelier-detail --dof --capture output/dof/atelier-detail.png
cargo run --release --locked -- --scene atelier --no-glass --capture output/opaque/atelier.png
cargo run --release --locked --example glass_check
cargo run --release --locked --example light_check
cargo run --release --locked --example light_check -- output/playwright
cargo run --release --example compare
```

Ölçümden önce `npm test` veya `npm run build` ile güncel oyun paketini üretin. Son komut mevcut Metal ve tarayıcı PNG'lerini okur. Tarayıcı görüntülerini otomatik yenilemez. 1920 × 1080 görünümde ve cihaz piksel oranı 1 iken `/?scene=car&capture=1` gibi bir adres açın. Bu kip yükleme bittikten sonra 1/60 saniyelik 32 adımda görüntüyü sabitler. `body[data-captured=true]` göründüğünde PNG'yi `output/playwright/` altına kaydedin. `main` için `web.png`, `lantern` için `web-model.png`, diğerlerinde sahne adını kullanın. Bu karşılaştırma yöntemi sabit örnek sahneler içindir.

### Hareket ve derinlik testleri

| Deney | [Önceki Metal](output/camera-before/) | Güncel Metal | [Chrome WebGPU](output/stability-web.txt) |
|---|---:|---:|---:|
| [En az bir panelin hatalı olduğu kareler](output/depth-check.txt) | 29/32 | 0/32 | 0/32 |
| Tam çakışan iki kutuda aynı rengin korunması | %100 | %100 | %100 |
| [İnce çizgilerde kareler arası değişim](output/motion-check.txt) | 32,513 | 6,527 | 6,528 |
| Çizgi kontrastı | 41,068 | 39,872 | 39,869 |
| Kartın arkasında kalan kırmızı iz | 0,259 | 0,019 | 0,021 |

[Derinlik testi](examples/depth_check.rs) 54,5–57,5 metre uzaklıkta, 0,5 mm aralıklı iki çift panel kullanır. Çiftlerin çizim sırası birbirinin tersidir. Her panelin ortasındaki 64 × 64 pikselin en az %99'u beklenen rengi göstermelidir. Ortada tam çakışan kutulardan hangisi görünürse görünsün rengin ilk kareyle tutarlı kalması gerekir.

[Hareket testi](examples/motion_check.rs) sabit gökyüzüyle ve DDGI kapalıyken çalışır. Kamera kare başına 0,4 piksel kayar. Beş kare aralıklı 80 çiftte, iki piksellik kayma giderildikten sonra [çizgilerin](output/motion-comparison.png) değişimi ve kontrastı karelerin ortalamasının kareköküyle (RMS) ölçülür. Son üç satır 255 üzerinden görüntü değerleridir. En alttaki satır, kartın 2–3 piksel arkasındaki ortalama kırmızı fazlasını gösterir.

[Pozlama testi](examples/exposure_check.rs) gri zemin üzerinde dört piksel genişliğinde parlak bir şeridi 128 konuma taşır. Uyum sonrası pozlama aralığı [önceki ölçümde](output/camera-before/exposure-check.txt) 0,029264 EV, [güncel ölçümde](output/exposure-check.txt) 0,000000 EV çıktı. Aydınlık ve karanlık arasında geçişte 30 ve 60 Hz sonuçları arasındaki en büyük fark 0,000003 EV oldu.

### Saydam yaprak pikselleri

Motor uygun yaprak dokularında gölgeler için yalnızca saydamlık kanalını okur. Ana görüntüde saydam bölgeler için gereksiz renk ve yüzey hesaplarını atlar. Doku çözünürlüğü ve yaprak kenarlarının görünürlük eşiği değişmez. Ek ayar gerekmez.

[Ölçümlerde](output/leaf-alpha.txt) dört orman dokusu için yaklaşık 5,33 MiB ek alan kullanıldı. M3 Pro'da 1080p orman turunun ortalama kare süresi 22,64 ms'den 22,46 ms'ye indi. İki turdaki bu küçük fark donanıma ve o anki yüke göre değişebilir. [Teknik ayrıntılar](ARCHITECTURE.md#saydam-yaprak-pikselleri) · [Canlı orman](http://127.0.0.1:5173/?scene=nature)

### Uzak yapraklar ve ince dallar

Bu bölümdeki video ve tablo, orman sahnesinin önceki güneş yönüyle yapılan TAA deneyini gösterir. Aynı testi çapraz güneş ışığıyla tekrarladığımızda elde edilen değerler [yaprak ölçümlerinde](output/leaf-check.txt) yer alır.

[Önce ve sonra videosunda](output/foliage.mp4) ağaç tepelerindeki beyaz noktaları izleyin. Aynı kamera hareketi solda eski, sağda yeni sürümde oynuyor. Görüntüler 640 × 360 çözünürlükten üç kat büyütülmüş ve dört kat yavaşlatılmıştır.

[Orman testi](examples/foliage_check.rs) aynı 17 kamera konumundan üç kez geçer. Aşağıdaki oranlar, aynı açıya dönüldüğünde parlaklığı 255 üzerinden 32 seviyeden fazla değişen piksellerin payıdır. Daha düşük değer daha az titreşim gösterir.

| Apple M3 Pro · Metal | Önce | Sonra |
|---|---:|---:|
| 1920 × 1080 · normal hareket | %9,91 | %2,43 |
| 1920 × 1080 · hızlı hareket | %11,20 | %5,92 |
| 640 × 360 · normal hareket | %16,37 | %2,99 |
| 640 × 360 · hızlı hareket | %19,21 | %5,84 |

1080p'de iki piksel arayla ölçülen ayrıntı kontrastı normal harekette 28,91'den 28,83'e, hızlı harekette 29,36'dan 28,40'a indi. [Ölçüm kaydı](output/foliage-check.txt) Chrome WebGPU sonuçlarını ve 10 metre uzaktaki opak çizgilerle yapılan ek deneyi içerir. Ağaçlar sabittir. Test kameranın hareketini ölçer.

### Yüzey ve hareket karşılaştırmaları

Aşağıdaki başlangıç ölçümleri Reversed-Z ve ilk kamera düzeltmeleri eklendikten sonra alındı. Aynı deneyler [önceki sürümle](output/surface-before/) ve güncel motorla çalıştırıldı. [WebGPU ölçümleri](output/stability-web.txt) aynı kamera ve nesne komutlarını kullanır.

| Ölçüm | Önceki Metal | Güncel Metal |
|---|---:|---:|
| [Kartın solundaki ilk pikselde mutlak kırmızı farkı](output/motion-check.txt) | 74,561 | 13,617 |
| [Aynı ölçüm, kart duvara 6 cm uzaktayken](output/motion-near-check.txt) | 170,032 | 13,242 |
| [8 m uzaklıkta taş deseninin titreşimi](output/ground-check.txt) | 1,186 | 0,395 |
| 8 m uzaklıkta taş deseni kontrastı | 3,314 | 2,786 |
| [Zemine oturan ve 12 mm gömülü ayakların temas kontrastı farkı](output/contact-check.txt) | 1,712 | 0,030 |
| [2 cm bölme arkasından kalan en yüksek renk etkisi, tüm kare](output/wall-check.txt) | %95,44 | %1,57 |

İlk beş satır 255 üzerinden görüntü değerleridir. Kartın hemen arkasındaki ilk sütunun kırmızı renk baskınlığı, 16 piksel gerideki sıvayla karşılaştırılır. Eksik ve fazla kırmızı birlikte hesaba katılır. [Zemin testinde](examples/ground_check.rs) kamera yanlamasına ilerler. 64 kare çiftinde hareket telafi edildikten sonra iki satırdaki değişim ölçülür. İnce taneler uzakta biraz yumuşar. 2,67 metrede kontrast 6,268'den 5,809'a düştü. [Temas deneyinde](examples/contact_check.rs) üç ayağın önündeki aydınlık bantlar karşılaştırılır. 12 cm havada ve tamamen gömülü iki kontrol, sahte temas gölgelerini sınar.

[İnce duvar deneyi](examples/wall_check.rs) 18, 23, 31, 47 ve 70 cm uzaklıklarda kırmızı ve nötr panelleri sırayla yerleştirir. Renk farkı bölme kaldırıldığındaki farka bölünür. Hem 64 × 64 merkez hem 256 × 256 karenin tamamı ölçülür. Sonuçlar bu beş konuma aittir. Dar boşluklarda, eğik veya kesişen duvarlarda ışık sızması hâlâ mümkündür.

[Doku deneyi](examples/texture_check.rs) glTF alfa maskelerinde görünür alanı CPU üzerinde 25 farklı ölçekte örnekler. [Başlangıç alanından en büyük sapma](output/texture-check.txt) çimende 9,46'dan 0,57'ye, çamda 8,78'den 0,51'e, eğrelti otunda 2,39'dan 0,17'ye ve çiçekte 2,53'ten 0,37 yüzde puanına düştü. Dar şeritlerde ara seviyeler arasında dalgalanma sürüyor. Bu deney tek tek yaprakların biçimini veya ekrandaki titreşimi ölçmez.

### Işık ve malzeme testleri

[Işık testi](examples/light_check.rs) [önceki Metal karelerini](output/light-before/) güncel [Metal](output/light-check.txt) ve [WebGPU](output/light-check-web.txt) kareleriyle karşılaştırır. Kürenin gölgesinde sağa doğru ilerlerken parlaklıktaki en büyük düşüş 255 üzerinden 31,09'dan 0,27'ye indi. Pirinç ayağın yanındaki yüzey komşu alçıdan 26,76 birim daha aydınlıkken güncel karede 2,72 birim daha koyu. Bu sayılar ilgili iki bölgeye ait görüntü ölçümleridir. Fiziksel ışık şiddetini ölçmezler.

[Bölme testi](examples/gi_check.rs) ışık odasından ayrı bir sahnede, kameranın arkasındaki kırmızı ve gri yüzeylerin beyaz bir yüzeye etkisini ölçer. Araya opak bir bölme girince [ölçülen kırmızı renk farkı](output/gi-check.txt) 0,16389'dan 0,00201'e düştü (%98,8 azalma). Bölme çekilince 0,17029 oldu. Yalnız SSGI ile fark 0,00000 çıktı. Bu oran yalnızca deneydeki renk değişimini ifade eder.

[Yansıma testi](examples/reflection_check.rs) kameranın arkasındaki kırmızı ve mavi panelleri ayrı ayrı kaydeder. Kürenin ortasında ölçülen [renk farkı](output/reflection-check.txt) yerel yansımalar kapalıyken 0,00000, açıkken 1,00552 oldu. Paneli yana çekince fark 0,00828'e düştü ve geri getirince 1,04184'e çıktı. Bu değerler renk sinyalidir, yüzde veya fiziksel parlaklık ölçümü olarak yorumlanmamalıdır.

[Gökyüzü testi](examples/sky_check.rs) aynı terasın başlangıç ve 20 saniye sonraki görüntülerinde gökte ve kürede renk dağılımının değiştiğini doğrular. Gün batımında her iki bölgenin daha sıcak görünmesini de sınar. [Sonuçlar](output/sky-check.txt) rüzgârın yönünü veya hızını ölçmez.

[Optik kontrolü](examples/optics_check.rs) aynı duvarda huzmenin ortası ile iki yanındaki parlaklık farkını ölçer. [Sabit karelerdeki fark](output/optics-check.txt) basit siste 2,298, hacimsel siste 6,946 oldu. Bu 255 üzerinden görüntü kontrastıdır. İkinci ölçümde B açıkken heykelin kenar ayrıntısı başlangıç değerinin %97’sini korudu. Ormandaki ön ve arka plan için aynı değerler %23,5 ve %27,7 oldu.

[Cam testi](examples/glass_check.rs) her kürenin içindeki bir bölgeyi aynı malzemenin geçirgenliği sıfırlanmış haliyle karşılaştırır. [Renk oranlarını ve iki piksel aralığındaki kontrastı](output/glass-check.txt) ölçer. Bu kontrol, optik doğruluğu veya kırılma açısını ölçmez.

### Performans ve platform karşılaştırması

#### Su sahneleri

[W06 karşılaştırmasını](output/water/index.html) çevrimdışı açabilirsiniz. Göl, nehir, koy ve okyanusta suyu açıp kapatarak aynı konumdaki kareleri sürgüyle karşılaştırın. Metal ve WebGPU turları ayrı gösterilir. [M3 Pro ölçümlerinde](output/water/README.md) göl, nehir ve koyda en uzun aşama ana kameranın geometri çizimiydi.

Mac’te `npm run bench:water` sırasıyla kamera turlarını, görüntü karşılaştırmalarını ve GPU ölçümlerini çalıştırır. Chrome, WebGPU zaman damgası desteği ve `npm run test:platform` için kullanılan araçlar gerekir. Geçici kayıtlar için birkaç GB boş alan ayırın. Tek bir susuz çekim için örneğin `npm run test:platform -- --scene lake --dry` kullanın. Yeni raporun yolu komutun sonunda yazılır.

#### Gölge haritaları

[Rüzgârlı ormanda önceki ve yeni görüntüyü karşılaştırın](http://127.0.0.1:5173/compare/?scene=nature&mode=wind&view=wipe) · [Ölçüm koşulları ve sonuçlar](output/wind-shadows/results.txt)

Motor, güneşin yönüne ve dalların esneme payına bakarak görüntüye gölge düşüremeyen nesneleri ayıklar. Kamera dışında kalan bir ağacın gölgesi patikaya uzanıyorsa ağaç gölge çiziminde kalır. Yaprakların alfa eşiği, gölge çözünürlüğü ve güncelleme sıklığı aynı kaldı.

WebGPU'da 32 karelik orman turunda uzak katmana gönderilen maskeli üçgen sayısı %66,45 azaldı. M3 Pro'da iki sürümle ikişer 1080p Metal turunda ortalama kare süresi 23,73 ms'den 22,28 ms'ye indi. Bu ölçümde hız 42,1 FPS'den 44,9 FPS'ye çıktı. Sonuçlar kamera açısına ve sahneye bağlıdır.

Güneş dönerken motor artık yakın gölge haritasının karşıladığı bazı nesneleri orta haritaya tekrar çizmez. Basit sis veya yansıma için gerekirse eksik bölgeyi tamamlar. Güneşin yalnız parlaklığını değiştirmek gölge haritalarını yenilemez.

[Orman kontrolünde](output/shadow-work.txt) güneşin döndüğü 22 kare boyunca gölge çizimine %11,45 daha az üçgen gönderildi. Duruşta yansıma için yapılan ek çizim dahil edildiğinde azalma %10,88 oldu. Metal'de tamamlanan orta haritanın 4.194.304 derinlik değeri baştan çizilen haritayla aynıydı. Bu ölçümlerden FPS artışı hesaplanamaz.

```sh
npm run build
cargo test --locked --release --lib deferred_middle_depth -- --ignored --nocapture
```

#### Ormanda hareketli güneş

[H07 · Çam Geçidi](output/gi-cache/README.md) karakter yürürken de sabit yüzeylerin kayıtlarını kullanır. Motor hareketli parçaları güncel pozlarıyla çizer ve her iki grubun ışığını yeniden hesaplar. İlk kayıt zaman ve en çok 64 MiB ek GPU belleği ister. Bölge kayarsa, sabit yüzeyler değişirse veya liste sığmazsa o karede bütün yüzeyler işlenir. TypeScript ayarı gerekmez.

[H09 · Bölge geçişlerini kare kare incele](output/regions/index.html) · [Yöntem ve bulgular](output/regions/README.md). Çam Geçidi’nde Metal’deki 30 ms üzeri 11 aralığın 10’u yeni yüzey kaydına denk geldi. Mevcut H07 çizimi korunuyor. 1080p Quality ile bu oturumda M3 Pro’da Metal 51,11 FPS, Chrome 48,25 FPS verdi.

[H08 · Bölgesel yenileme ve görüntü karşılaştırması](output/scroll/index.html) · [Deney ve sınırlar](output/scroll/README.md). Motor artık komşu bölgelerin ortak sabit yüzeylerini koruyor. Yeni ölçümde 30 ms’yi aşan aralık sayısı Metal’de 13’ten 4’e, Chrome’da 48’den 14’e indi. Metal’de en uzun aralık 41,67 ms’ye çıktı. 60 FPS için çalışmalar sürüyor.

[H11 · Yerel yansımalarda örtme ve ışık](output/reflection-cost/README.md) · [41,67 ms aralığının zaman çizelgesi](output/reflection-cost/presentation.svg). Ana kamera ve yansıma küpünün altı yüzü görünürlüğü bağımsız değerlendirir. Çam Geçidi testinde yansımaya gönderilen üçgen sayısı %14,63 azaldı. M3 Pro 1080p Quality ortalamaları Metal’de 50,87 → 52,08, Chrome’da 49,33 → 50,22 FPS. Otomobil örneğinde ilk çizimde üçgen sayısı değişmedi. Sürekli 60 FPS hâlâ açık.

[H12 · Boş yansıma alanları](output/reflection-coverage/README.md) · [Dış kaynak incelemesi](roadmap/REFERENCES.md) · [Rust ile oyun yazma](roadmap/RUST-GAME.md). A deneyi tutarlı kazanç vermedi. [H12-B](output/reflection-contribution/README.md) ile yalnız macOS’ta zemin ışığında katkısız işler atlanıyor. Çam Geçidi’nde M3 Pro 1080p Quality ortalaması 51,01 → 52,52 FPS. Chrome’da eski örnekleme korunuyor.

[Önceki sabit orman kontrolünde](output/gi-reuse-check.txt) sekiz Metal karesi karşılaştırıldı. Kayıtlı yüzeylerden hesaplanan ışıkla tam çizim arasındaki en büyük kare ortalaması 255 üzerinden 0,000723 renk farkıydı. Düşük pil ve değişken arka plan yükü nedeniyle yeni bir 1080p performans sonucu verilmedi.

```sh
npm run build
cargo test --locked --release --lib retained_forest -- --ignored --nocapture
```

#### Yüzeyleri yeniden kullanmadan önceki ölçümler

[14 Aralık deneyi](output/quality-check.txt) önceki sürümle (`fa6214a`) gereksiz gölge ve yansıma hesaplarını atlayan sürümü karşılaştırır. M3 Pro'da dört tur ortalaması, 1080p ve aynı kalite ayarlarıyla ölçüldü.

| Sahne | Önce | Sonra |
|---|---:|---:|
| Orman, hareketli güneş | 36,0 FPS | 36,3 FPS |
| Orman, sabit güneş | 52,9 FPS | 52,4 FPS |
| Cam atölyesi | 56,7 FPS | 57,0 FPS |
| Atölye, yakın plan | 54,4 FPS | 55,3 FPS |

Farklar turlar arasındaki dalgalanmaya yakın. Bu sonuçlar genel bir hızlanma göstermiyor. Hareketli güneşte her dört kareden birinde dolaylı ışık için yüzeyler yeniden kaydediliyor. Bu işlem tekrarlanınca o karelerin süresi yaklaşık 10 ms arttı. 32 örnek görüntüde iki sürüm arasındaki ortalama renk farkı, önceki sürümün kendi tekrarları arasındaki farktan küçük kaldı.

#### Önceki sürümde tüm sahneler

[Apple M3 Pro ölçümü](output/benchmark.txt) 32 ısınma karesinden sonra hareketli kamerayla 180 kare boyunca her kare sonunda GPU'yu bekler. Görüntü 1920 × 1080, pencere sunumu kapalıdır. İlk model yükleme süresi hariçtir. Aşağıda güneş sabit, bulutlar hareketli, hibrit GI ve yerel yansımalar açık. Varsayılanda hacimsel sis açık, alan derinliği kapalıdır. Karşılaştırmalarda tek değişiklik [basit sise dönüş](output/simple/benchmark.txt) veya [B ile alan derinliğinin açılmasıdır](output/dof/benchmark.txt). Yakın planda basit sis ölçülmedi. Gün batımında yalnız varsayılan ölçüldü. [Sabit panorama](output/static/benchmark.txt), [yerel yansımalar kapalı](output/ssr/benchmark.txt) ve [DDGI kapalı](output/ssgi/benchmark.txt) ölçümleri de mevcuttur.

| Sahne | Ortalama | %95 kare süresi | Varsayılan | Basit sis | Alan derinliği açık |
|---|---:|---:|---:|---:|---:|
| Yakın plan | 18,17 ms | 21,06 ms | 55,0 FPS | — | 44,5 FPS |
| Cam atölyesi | 16,91 ms | 21,20 ms | 59,1 FPS | 57,8 FPS | 46,9 FPS |
| Işık galerisi | 10,54 ms | 14,61 ms | 94,9 FPS | 91,2 FPS | 65,5 FPS |
| Küp ve küre | 10,85 ms | 13,06 ms | 92,2 FPS | 85,2 FPS | 65,7 FPS |
| Otomobil | 12,16 ms | 15,89 ms | 82,2 FPS | 79,8 FPS | 60,1 FPS |
| Avlu | 13,17 ms | 16,26 ms | 75,9 FPS | 74,4 FPS | 57,9 FPS |
| Orman | 19,13 ms | 23,23 ms | 52,3 FPS | 50,2 FPS | 43,9 FPS |
| Işık odası | 9,50 ms | 13,15 ms | 105,2 FPS | 102,8 FPS | 70,7 FPS |
| Krom | 10,76 ms | 13,22 ms | 93,0 FPS | 90,2 FPS | 67,1 FPS |
| Fener | 9,31 ms | 11,00 ms | 107,4 FPS | 109,6 FPS | 69,0 FPS |
| Teras, gündüz | 7,71 ms | 9,40 ms | 129,7 FPS | 128,1 FPS | 88,4 FPS |
| Teras, gün batımı | 8,76 ms | 11,05 ms | 114,2 FPS | — | — |

Atölyenin iki görünümünde ve ormanda 60 FPS hedefine henüz ulaşılmadı. [Cam geçirgenliği kapalıyken](output/opaque/benchmark.txt) aynı atölyede 59,8 FPS ölçüldü. [Hareketli güneş testinde](output/sun-benchmark.txt) kamera dönerken güneşin yatay açısı 180 karede 0,8 radyan değişiyor. Dinamik gökyüzüyle teras 107,7 FPS, Krom 82,0 FPS, ışık odası 88,9 FPS ve orman 35,8 FPS verdi. Her sonuç tek bir turdan gelir. Küçük farklar koşular arasında değişebilir. Pencere açıkken ekranın yenileme hızı ve pencere boyutu sonucu etkiler. [Önceki orman deneyi](output/forest-check.txt) hacimsel sisten önce yapılan optimizasyonun ölçümlerini saklar.

[Metal ve WebGPU karşılaştırmasında](output/parity.txt) on üç görüntü çiftinde kanal başına ortalama mutlak sRGB farkı 255 üzerinden 0,016 ile 0,068 arasındaydı. Işık galerisinde bu değer 0,060, cam atölyesinde 0,041, yakın planda 0,044 oldu. [Atölyedeki dört ek karşılaştırma](output/glass-parity.txt) opak görünümü, sığ odağı ve basit sisi kapsar. [Sis ve alan derinliği seçenekleri](output/optics-parity.txt) ile [rüzgâr saati ve sabit panorama](output/sky-parity.txt) ayrıca karşılaştırıldı. Bu kontrol eşleşen sabit karelerle sınırlıdır. Hareket sırasında kaliteyi veya WebGPU hızını ölçmez.

M1 MacBook'ta 1080p60 ve UE5 ile görsel yakınlık doğrulanmadı. [Referans koşulları](reference/README.md) ile aynı açıdan alınan bir UE5 PNG'sini karşılaştırma sayfasında yerel olarak açabilirsiniz.

## Proje kaynakları

- [Mimari ve geliştirme kararları](ARCHITECTURE.md)
- [Model ve doku kaynakları](assets/LICENSE.md)
- [Car Concept](assets/car/LICENSE.md) © 2024 Darmstadt Graphics Group GmbH, Eric Chadwick. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) kapsamında Luma için uyarlandı.
- [Three.js referans uygulaması](reference/three.mjs)
- [AgX katsayıları ve MIT lisans metni](src/screen/display.wgsl)
