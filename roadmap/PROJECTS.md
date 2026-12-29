# J01 · Motor klasörüne dokunmadan yeni oyun

20 Aralık 2026 · **B onaylandı ve uygulandı.** [Deney ve ertelenen ikinci Mac kabulü](../output/projects/README.md) · [J05 ve Kehribar](RUST-GAME.md) · [AI02](DIAGNOSTICS.md) · [Plan](../ROADMAP.md)

28 Aralık 2026 · [Sahne Atölyesi](../scripts/scenes/README.md), [Sürüş Pisti](../scripts/vehicles/README.md) ve [Regent LX](../scripts/vehicles/sedan/README.md) yeni kaynak şablonlarıdır. Üçü de TS ve Rust destekler. Regent ayrı oyun kimliğiyle kurulur. Kapılar, göstergeler ve lamba malzemeleri `main` belgesinden, modeller ve sesler `Game.json` içinde kayıtlı varlıklardan gelir. [UI07](UI.md#ui07--bağımsız-oyunun-sahnesini-düzenleme) ile aynı nesne yerleşimi editörde ve oyunda kullanılır. `Game.json` içinde isteğe bağlı `scenes` dizisi bulunur. Yalnız listedeki sürümlü belgeler, kayıtlı varlıklar ve lisansları dağıtıma girer. Oyuna davranış ekleme geliştiricinin işidir. Kullanıcı açıkça projeyi çalıştırana kadar editör sahne verisiyle çalışır. [Deney](../output/scenes/README.md) ve [iki araçlı dış mekân](../output/vehicles/README.md). Bu özellikler arşivlenen Önizleme 3.1’den sonra geldi.

| Seçim | İlk teslimat | Sınır |
|---|---|---|
| A · TypeScript başlangıç projesi | Ayrı klasör, ilk sahne ve sıcak yenileme | Dağıtım ve Rust ayrı kalır. |
| **B · Ortak proje araçları** | TypeScript veya Rust ile oluşturma, çalıştırma, tanı ve paketleme | Komut satırından çalışır. |
| C · Native proje yöneticisi | Editörden proje oluşturma, açma ve paketleme | [J06-A](../output/project-center/README.md) uygulandı. |

## İlk oyun

Geliştirme makinesinde [motoru kur](../GUIDE.tr.md#geliştirme). Node 25, `npm ci`, Rust 1.93.1, Mac için Apple Silicon ve Xcode komut satırı araçları kullanıldı. Web için `rustup target add wasm32-unknown-unknown` ve `cargo install wasm-bindgen-cli --version 0.2.114 --locked` gerekir. Motorun `.tools/wasm-bindgen` kopyası varsa önceliklidir. AI02 tarayıcı deneyi WebGPU destekli Chrome ve Playwright CLI kullanır. Tanılar Cargo önbelleğini çevrimdışı okuduğundan yeni kurulumda önce ilgili hedefi derle. Yalnız güvendiğin projelerde çalış. Cargo derleme betikleri ve oyun kodu çalışabilir.

Motor dizininden yeni veya boş bir klasör seç. İkinci kez aynı adı kullanmak kaynakları değiştirmez.

```sh
npm run luma -- create "../Işık İskelesi" --lang ts
npm run luma -- create "../Gümüş Ada" --lang rust
cd "../Işık İskelesi"
node luma.mjs run
```

Menü ve puan göstergesiyle başlamak için motor dizininde `npm run ui:demo -- "../Fener Rotası" --lang ts` veya `--lang rust` kullan. [Fener Rotası](../output/ui/README.md) aynı J01 komutlarını kullanır.

Varsayılan örnekte WASD ile bakır küreyi mavi kareye götür. Üstündeki küp yükselir. Esc ile Mac penceresini kapat. Sonraki komutlar her iki oyun klasöründe de çalışır.

```sh
node luma.mjs run --platform web
node luma.mjs diagnose --platform both
node luma.mjs package
```

- Web için yazılan yerel adresi aç. Sunucuyu Ctrl+C ile kapat. Varsayılan portu proje kimliği belirler. Port doluysa diğer oturumu kapat veya `--port 5173` ile adresi açıkça seç. Önceki web kaydını görmek için aynı portu kullan. Geliştirme sunucusu yalnız o çalıştırma için seçilen dosyaları sunar.
- Motor dizininden de örneğin `npm run --silent luma -- diagnose "../Gümüş Ada" --platform both` çalışır. Oluşturmada `--name "Oyun Adı"` ile başlık ve klasör adını ayırabilirsin. Yolları kabukta tırnak içine al.
- TS giriş dosyası [src/main.ts](../scripts/projects/templates/main.ts). `import type { Scene } from 'luma'` ile mevcut [oyun API’sini](../ts/engine.ts) kullan. Başarılı değişiklik `scene.state` değerini taşır. Tip hatasında yeni paket yayımlanmaz. İlk güncellemesi reddedilen aday eski oyunu korur. Varlık ve manifest değişikliklerinde oyuncuyu yeniden başlat.
- Rust oyununu [src/lib.rs](../scripts/projects/templates/lib.rs) içinde değiştir. [src/main.rs](../scripts/projects/templates/main.rs) Mac penceresini açar. Oyunu durdurup yeniden çalıştır. Standart Cargo projesinin kendi kilidi ve `target/` dizini vardır. İlk başlık Rust pencere koduna yazılır. Sonradan ad değiştirirsen bu başlığı da güncelle.
- Her oyun geliştirme sırasında yerel motora göreli yolla bağlıdır. Motorla oyunun göreli konumu değişirse proje içindeki `luma.mjs` ile TS için `tsconfig.json` veya Rust için `Cargo.toml` yolunu güncelle. Üretilen dağıtımlarda bu klasörler gerekmez.

## Oyuncunun ilerlemesi

Yeni TS başlangıç projesi `scene.character()` için gereken `assets/animation/walker.glb` ve `licenses/walker.md` dosyalarını getirir. Kullanmayacaksan bu varlığı `Game.json` listesinden çıkar. Eski bir TS projesine eklerken yeni bir şablondan bu iki dosyayı aynı göreli yollarla kopyala ve `{"path":"assets/animation/walker.glb","license":"licenses/walker.md"}` kaydını `assets` dizisine ekle.

Bağımsız TypeScript projesinde [K1 ve H1](../GUIDE.tr.md#ilerlemeyi-kendi-oyununda-sakla) hazır. `scene.save` için aynı `Game.json` kimliğini taşıyan iki Mac kopyası aynı yerel kayıt yolunu kullanır. Tarayıcıda aynı kimlik ve origin gerekir. Oyun kopyasını ayrı bir oyun olarak dağıtırken ona yeni bir kimlik ver. Kimliği oyuncu profili veya güvenlik sınırı olarak kullanma. Adı değiştirmek tek başına kayıt ayırmaz.

[Örnek](../scripts/trail/README.md) için motor dizininde `npm run trail:demo -- "../Kıyı Nöbeti"` çalıştır. Ardından kendi projesinin içinden tanı, çalıştırma ve paketleme komutlarını kullan. Rust oyunu kendi kalıcılık çözümünü yönetir. K1, TypeScript oyun API’sine aittir.

## Tanıyı oku

`diagnose` hedef başına JSON satırı verir. `projectId`, `platform` ve proje köküne göreli `file` ile o denemenin kaydına git. Başarı 0, komut veya hazırlama hatası 1, hatalı ya da kısmi tanı 2. `run` ve `diagnose` varsayılan olarak Metal kullanır. Tanıda `--platform web` veya `both` seçilebilir.

- TS için `node luma.mjs diagnose --platform both --steps 8 --watch` ayrı bir geliştirme oturumudur. [AI02](../output/diagnostics/README.md) son denemeyi, gösterilen kareyi ve son eksiksiz kareyi ayırır. Diskte bulunup dağıtımda eksik kalacak gözlenmiş model veya ses için `ASSET_UNLISTED` bildirir.
- Rust için `cargo check` derleme hatalarını kaynak satırına bağlar. Web kütüphanesi ayrıca denetlenir. `frame: null` beklenir. Oyun içi Rust envanteri, kare yakalama ve sıcak yenileme bu sürümde yok.
- `run --smoke` Mac şablonunu 24 kare sonra kapatır. Kendi Rust girişini yazarken bu davranışı korumak istiyorsan [şablondaki](../scripts/projects/templates/main.rs) `run_frames` yolunu sakla.

## Varlıklar ve dağıtım

`Game.json` şema 1 içinde `id` proje kimliğidir. Başlık değişse de kimliği koru. Her oyun tek dil kullanır. Örnek bir bildirim aşağıda.

```json
{
  "schema": 1,
  "id": "fener-adasi",
  "title": "Fener Adası",
  "language": "ts",
  "assets": [
    {"path": "assets/liman/fener.gltf", "license": "licenses/fener.md"},
    {"path": "assets/audio/zil.wav", "license": "licenses/zil.md"}
  ]
}
```

1. Model veya WAV dosyasını oyunun `assets/` dizinine koy. TS için örneğin `scene.model('assets/liman/fener.gltf')` veya Rust için `Object::model("assets/liman/fener.gltf")` kullan. [Kaynak seçimi](../scripts/projects/resources.mjs) glTF ve GLB dosyalarında harici tamponları, kullanılan görselleri ve ortak yan dosyaları bulur. Yerel alt dizin ve boşluk için `%20` desteklenir. Ağ adresi, üst dizin ve sembolik bağlantı reddedilir.
2. Her üst düzey varlığın ve yan dosyalarının hak sahibini, kaynağını, sürümünü, değişikliklerini, atıf ve yeniden dağıtım koşullarını doğrula. Lisans bildirimini `licenses/` altına koy. Bir bildirim birden fazla dosyayı kapsayabilir. Oyun bildirimi `NOTICE.md` içindedir. Araç dosyanın okunabilir ve dolu olduğunu denetler. İçeriğin izin verdiği kullanıma geliştirici karar verir.
3. Ana listeyi geliştirici seçer. Araç bütün oyun dallarını çalıştırıp gerekli varlıkları tahmin etmez. `scene.model()` için `assets/sample.glb`, `scene.character()` için `assets/animation/walker.glb` gerekiyorsa kaynağı ve lisansı projeye ayrıca ekle. Vadiye özgü akış dosyaları gibi çalışma anında seçilen kaynakları açıkça listele. Örnek içerik otomatik eklenmez.
4. `node luma.mjs package` iki hedefi birlikte hazırlar. Yalnız bir hedef için `--platform metal` veya `--platform web` kullan. Yerel imzalı `dist/Oyun Adı.app` ve statik `dist/web/` çıkar. Tarayıcıda HTTPS veya localhost üzerinden sun. WASM için `application/wasm`, TS modülü için `blob:` yüklemeye izin veren bir içerik güvenlik politikası gerekir. Dosyayı çift tıklamak yeterli olmaz.
5. Hazırlık başarısız olursa önceki paket korunur. İçeriği değiştirilen veya başka kimliğe ait bir çıktı otomatik silinmez. `dist/` içindeki gizli özet kayıtlarını sakla. Dağıtıma yalnız uygulamayı veya web klasörünü al. Editör, MCP, AI02 derlemesi ve kaynak klasörü dağıtıma girmez.

Dağıtım sırasında [yerel yollar](../scripts/projects/distribution.mjs) derleyiciye eşlenmiş adlarla verilir. Oluşan Mac ve WASM programları bilinen makine yollarını içeriyorsa yayımlama durur. Kendi oyun kodunu, model bilgilerini, dokuları ve lisans belgelerini ayrıca denetle.

Paketleyici iki hedefin Cargo bildirimlerini ayrı üretir. Motor ve oyun dışındaki yerel veya Git bağımlılıklarında, belirsiz paket kimliğinde ve tanımadığı lisans düzeninde durur. Böyle bir bağımlılığı dağıtmadan önce kaynak ve lisans incelemesini yapıp [bildirim aracını](../scripts/projects/notices.mjs) güncelle.

[Kehribar’ın önceki biçimi](../games/amber/Game.json) tek `NOTICE.md` ve düz varlık listesiyle çalışmaya devam eder. [Teknoloji notu](TECH-WATCH.md) ve [mimari](../ARCHITECTURE.md) lisans, derleme ve sürüm sınırlarını açıklar.

## B için kabul

- [Doğrulandı](../output/projects/README.md) · Motorun sahne listesini değiştirmeden Kehribar dışında iki proje oluşturuldu. Eksik doku AI02 ile doğru projede bulundu. Türkçe ve boşluklu adlar, üzerine yazma koruması, TS sıcak yenilemesi ve Rust derleme tanısı sınandı.
- [Doğrulandı](../output/projects/packages.json) · Seçilen varlıklar, yan dosyalar ve lisanslarla hazırlanan dört çıktı oyun kaynakları olmadan açıldı. Tarayıcıda giriş denendi. Editör, MCP, tanı derlemesi ve başka oyunların içeriği çıkmadı.
- [Kullanıcı tarafından ertelendi](../output/projects/README.md#tekrarlama-ve-temiz-cihaz) · İki uygulamanın temiz Mac kurulumu ve ilk açılışı için ayrı kanıt gerekiyor. Geliştirme makinesindeki çalıştırma bu ölçütü karşılamıyor. İki makinenin `check-mac.sh` çıktılarını [compare-mac.sh](../scripts/projects/compare-mac.sh) ile eşleştir.

## J06 · C seçeneği, native proje yöneticisi

27 Aralık 2026 · **C ve J06-A** · [Native pencere ve proje deneyi](../output/project-center/README.md) · [Kullanım](../GUIDE.tr.md#proje-merkezi)

Luma Editor aynı macOS penceresinde proje merkeziyle açılır. `npm run editor -- --scene nature` doğrudan sahne çalışma alanını açar. **⌘⇧P** ile merkeze dön, **⌘N** ile yeni oyun oluştur, merkezde **⌘O** ile mevcut projeyi aç. Son projeler aranır, sabitlenir ve listeden çıkarılır. Taşınmış bir oyunu yeniden bulmak için oyun kimliği ve dil eşleşmelidir. Sabitleme korunur. Yeni konuma taşınınca güveni yeniden seçin. Listeden çıkarmak oyun dosyalarını silmez. Paketli örneklerin ilk listedeki yerleri yalnızca kayıt dosyası yokken hazırlanır. **Hazır sahneler** içinde ilk dört kart bağımsız, düzenlenebilir TS projeleridir. [İlk tıklama](../output/workbench/README.md) kullanıcı klasörüne bir kopya oluşturur. Daha sonra aynı dosyaları tekrar açar. Eski motor sahnelerinin UI03 düzenlemeleri ayrı tutulur.

| Şablon | Dil | Başlangıç |
| --- | --- | --- |
| İlk Işık | TS veya Rust | Hareket, hedef ve temel şekiller |
| Fener Rotası | TS veya Rust | UI02 menü, görevler ve duraklatma |
| Kıyı Nöbeti | TS | U05 karakter, ses ve proje kaydı |
| İki Oda | TS veya Rust | I01 sahne geçişi, kameralar, L09 ışık ve gölgeler |
| Sahne Atölyesi | TS veya Rust | D1 düzenleme, yüzeye yerleştirme ve dağıtım |
| Sürüş Pisti | TS veya Rust | Vela GT ve Kora 4×4, pist ve çarpışma testi |
| Regent LX | TS veya Rust | Damalı zemin, stüdyo, göstergeler ve çarpışma testi |
| Rıhtım 07 | TS veya Rust | Çizgi, baskı ve standart görünümlü sahil caddesi |

[Şablon deneyi](../scripts/projects/verify-templates.mjs) proje merkezinin oluşturma komutunu temiz bir motor kopyasında çağırır. [Sekiz TS ve yedi Rust projesi](../output/workbench/templates.json) için başlatıcı, varlık seçimi, sahne belgeleri ve dil kontrolleri geçti. [Çalışan oyunlar](../output/workbench/README.md#proje-ve-sahne) ve ertelenen ikinci cihaz kabulü ayrı değerlendirilir.

Yeni projenin ilk sahnesi veya kodu aynı pencerede açılır. **Kod** ve **Girdiler** araçlarına proje işlemlerinden de ulaşılır. Yalnızca güvenilen projelerde dil hizmetleri, derleme ve çalıştırma açıktır. Rust WebGPU paketlemesi başlatma işlevi eksikse çalışan sürümün üzerine yazmadan önce durur. [Derleme denetimi](../scripts/projects/build.mjs) ve [oyuncu testleri](../scripts/projects/web.test.mjs) bu durumu sınar.

[Proje oluşturma](../scripts/projects/project.mjs), [çalıştırma](../scripts/projects/run.mjs), [derleme](../scripts/projects/build.mjs), [paket koruması](../scripts/projects/publish.mjs) ve AI02 aynı `Game.json` kimliğini kullanır. [Native denetleyici](../src/editor/projects/mod.rs) tek bir arka plan işi açar. [Ortak araç](../scripts/projects/hub.mjs) kurulu SDK içinden çağrılır. Oyun klasöründeki `luma.mjs` içe aktarılmaz. CLI ile çalışan eski projeler aynı şemayla açılır.

- **Güven.** Kayıtlı klasörü göstermek için yalnızca bildirim dosyası okunur. Kullanıcı projeye veya seçtiği farklı motora açıkça güvenir. Güven diske yazılmaz. Cargo ve oyun kodu yerel yetkilerle çalışır. Başka kullanıcıların projelerini incelemeden çalıştırma.
- **Motor.** Geliştirme kökü, `output/Luma Editor.app` yanı ve önizlemenin `Mac` ile aynı düzeydeki `Engine` dizini bilinir. Diğer kurulumlarda **Ayarlar** üzerinden seç veya `LUMA_ENGINE_ROOT` ver. Yol değişikliği oturumla sınırlı. Araçlar editör sürümünü, TS yolunu veya Rust yol bağımlılığını ve kilitteki sürümü sınar. Projeyi otomatik taşımak veya yeniden yazmak için bir onay verilmedi.
- **Dosyalar.** Yeni oyun, hedef klasörle aynı üst dizinde hazırlanır. Son adım hedef mevcutsa başarısız olur. Açık işlemler `Game.json` için tek editör kilidi alır. Paket hazırlığı sırasında girdiler değişirse eski paket korunur. Bu denetim genel bir dosya sistemi kilidi sağlamaz.
- **Oynat.** Mac’te bağımsız oyuncu, web’de yalnız yerel adrese bağlı sunucu ve tarayıcı açılır. İki hedef birlikte seçildiğinde oynatma Mac’te, tanı ve paket her ikisinde çalışır. Oyun Mac’te destek varsa isteğe bağlı [MetalFX](../output/metalfx/README.md) kullanır. Oyun kaynağı normal kod editöründe düzenlenir.
- **Tanı.** Yalnız mevcut TypeScript denemesinin kimliğiyle eşleşen kareler görünür. Rust için Cargo durumu ve JSON raporu vardır. [AI02](DIAGNOSTICS.md) raporları oyunda, son proje listesi `~/Library/Application Support/Luma/Editor/projects-v1.json` içinde kalır. Deneyde `LUMA_EDITOR_PROJECTS` ile ayrı dosya seç.
- **Teslim.** WebGPU oyunları ve Mac oyunları proje yöneticisi taşımaz. J01’in temiz ikinci Mac ve Finder deneyi kullanıcının isteğiyle ertelendi. Bu bilgisayarda yapılan ölçümler J06’yı denetler.

## Motoru oyunla dağıtmak

Luma kaynak kodu [MPL 2.0](../LICENSE) kapsamındadır. TS ve Rust oyunlarını paketlerken iki hedefin de `licenses/runtime.txt` dosyasına [motorun kaynak adresi](../NOTICE) ve lisans metni eklenir. Web sayfası bu dosyaya `rel="license"` ile bağlanır. Mac’te uygulamanın `Contents/Resources` klasörüne bak. Örnek oynatıcı ve editör doğrudan `LICENSE` ve `NOTICE` taşır.

Dağıttığın motor sürümünün kaynaklarına alıcının nasıl erişeceğini belirt. Motor dosyalarında değişiklik yaptıysan karşılık gelen kaynakları da sun. Ayrı yazılan, MPL kapsamındaki kodu içermeyen oyun dosyaları farklı lisansla dağıtılabilir. Başlangıç şablonundan alınan kodu ve üçüncü taraf varlıkları ayrıca kontrol et. [Mozilla SSS](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) · [Örnek varlıklar](../assets/LICENSE.md)

## J07 · Geliştirici önizlemesi

26 Aralık 2026 · **S1 onaylandı.** U05’ten sonra temiz bir kaynak kopyasından yerel imzalı Mac editörü, bağımsız TypeScript ve Rust oyunları, oynanabilir Kıyı Nöbeti ve web dağıtımları hazırla. Sürüm, içerik özetleri, kurulum, lisans, imza ve açılış kontrollerini kaydet. Editör ve oyunlar ayrı uygulamalardır. İlk önizleme J06’dan önce kaydedildi. Aynı bilgisayardaki yeni bir klasör J01’in temiz Mac kabulünü karşılamaz.

[Geliştirici önizlemesi 1](../output/preview/README.md) için yerel arşiv açıldı. Dört uygulamanın imzaları, iki editör dili, WebGPU menüsü, üç oyunun kaynakları, altı tanı ve değiştirilmiş dosyanın reddi denetlendi. [Makine kaydı](../output/preview/review.json) ile dağıtımın sürümünü ve ZIP özetini karşılaştırabilirsin.

[Geliştirici önizlemesi 2](../output/preview-2/README.md) için aynı denetimler proje merkezine de uygulandı. Açılan arşivin `Engine` dizininden ayrı klasörlerde beş geçerli şablon ve dil birleşimi oluşturuldu. Üç oyun MetalFX kapalı ve açık çalıştı. [Kabul kaydı](../output/preview-2/review.json) ve [görüntü özetleri](../output/preview-2/screens.json) bu sürüme aittir.

[Geliştirici önizlemesi 3](../output/preview-3/README.md) ile İki Oda’nın TS ve Rust sürümleri eklendi. Yedi şablon ve dil birleşimi oluşturuldu. Beş oyunu Metal ve WebGPU’da açtık. AI03 ile on AI02 raporunu okuduk. [İlk arşivin kaydı](../output/preview-3/review.json) ve [26 görüntü](../output/preview-3/screens.json) o sürüme ait. [3.1 güncellemesi](../output/preview-3/update/README.md) [editörde adlandırma ve ışık filtrelerini](../output/studio/outliner/README.md) ekler. Her arşiv kendi adında kalır.

### Sürümü yerelde hazırlama

```sh
npm run preview:doctor
npm run preview -- "../Luma Releases"
npm run test:preview -- "../Luma Releases/Luma-0.1.0-preview.3.1-macos-arm64.zip"
```

- **Girdi.** Apple Silicon Mac, Git, Xcode komut satırı araçları, Node ve npm, Rust ve Cargo, `wasm32-unknown-unknown` hedefi ve kilitle aynı `wasm-bindgen`. Yerel derleme, eksik npm ve Cargo paketlerini edinebilir. Deney için ayrıca Chrome ve Playwright gerekir. Yalnızca güvendiğin ve kendin hazırladığın bir arşivi çalıştır.
- **İçerik.** [Derleyici](../scripts/preview/build.mjs) HEAD kaydını okur. Engine içinde Git geçmişi, özel oyun ayarları, node_modules veya derleme önbelleği yok. Arşivlenmiş LFS görüntüleri yer tutucu olarak gelir. Oyunların varlıkları tamdır. Games oyunları iki dilde düzenlemeye açıktır. Mac içinde bağımsız bir editör ve beş oyun var. Web beş ayrı statik dağıtım içerir. Açmak için [iki dilli yönergeyi](../scripts/preview/files/README.md) izle.
- **Kimlik.** Kıyı Nöbeti önizlemesinin proje kimliği `luma-shore-watch`. Mac’te paket ve aynı örneğin geliştirme oyuncusu bu kimliği paylaşır. Birden fazla oyuna kopyalarken yeni proje oluşturup kendi kimliğini koru. Tarayıcıda adres ve port da eşleşmeli.
- **Denetim.** Çıktı dizini, ZIP ve yan özet varsa korunur. `VERSION.json` ile kaynak kimliğini, `SHA256SUMS` ile düzenlemeden önceki dosyaları denetle. Bu kayıtlar dijital yayıncı imzası sağlamaz. ZIP özeti için güvenilir bir kaynağa ihtiyaç var. [Apple güvenlik bilgilerini](https://support.apple.com/tr-tr/102445) izle. Yerel ad hoc imza, dış dağıtım için Developer ID ve noter onayının yerini tutmaz.
- **Kabul.** [Deney](../scripts/preview/accept.mjs) yeni bir dizine açar, denetimi bozuk bir dosyayla da sınar. Mac imzaları, editör dil seçeneği, beş oyun, arayüzün geniş ve dar web düzeni ile iki dilde tanı doğrulanır. AI03, AI02 sonuçlarını her oyun klasöründe salt okunur alır. Beş web dağıtımı yüklenmeden önce kaynak dosyaların sunulmadığı denetlenir. Kurulumun sonunda her oyun kendi kaynaklarından da başlatılır. `test:preview` arşivden çıkan Kıyı Nöbeti ile iki hedefte birer kısa tur oynatır. Metal deneyi uygulamanın kaynaklarını ayrı ölçüm programında, WebGPU deneyi gerçek web dağıtımını ayrı Chrome oturumunda kullanır. Editör araçları oyunlardan ayrı kalır. İkinci cihaz, yükseltme ve otomatik güncelleyici kapsam dışıdır.
