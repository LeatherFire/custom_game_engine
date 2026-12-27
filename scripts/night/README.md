# 16 · Gece Vardiyası

[Girişte](../../game/night.ts) önce asansörün kartı eksik. Kartı sehpanın üzerinde ara. [Kontroller](PLAY.md) · [Ölçümler ve film](../../output/night/README.md) · [Kaynak ve lisanslar](../../assets/night/LICENSE.md)

## Odayı açmak

Depo kökünde Node 25, Rust, Git LFS ve [geliştirme araçlarını](../../GUIDE.tr.md) hazırla. Oyun çalışırken bütün varlıklar yereldir. Kayıtlı modelleri kullanmak için Blender kurman gerekmez.

```sh
npm run editor -- --scene night
```

Düzenleme kamerası serbesttir. Oynamayı başlatınca yönü [oyun kamerası](../../game/night-camera.ts) alır. `night-desk`, `night-window`, `night-plan` ve `night-tour` aynı oyun koduyla konsolu, pencereyi, planı ve sinematik turu açar. Her görünümde aynı eşya ve ışıklar vardır. Pozlar ilk karede farklıdır.

Arayüz ve oyun kaynakları sana ait ayrı bir klasörde çalışsın istiyorsan yeni bir dizin adı seç.

```sh
npm run night:demo -- "../Gece Vardiyası"
cd "../Gece Vardiyası"
node luma.mjs run
node luma.mjs diagnose --platform both --steps 32
node luma.mjs package
```

[Oluşturucu](create.mjs) J01 ile TypeScript projesi kurar. `Game.json` model ve sesleri listeler. Haritalar glTF bağımlılıkları üzerinden bulunur. [Giriş ekranı](demo.ts) iki dilde kısa bir rehber içerir. Üretim betikleri, tanı hizmeti ve editör oyuncuya girmez.

## Hangi değişiklik ne gerektiriyor?

| Değişiklik | Depo kökünde yapılacak işlem |
| --- | --- |
| Kamera, tur geçişi, denetimler veya oyun içi metin | `npm run build` ve ilgili oyun deneyi. Kameralar sabit ışık hesabına girmez. |
| Özgün geometriler, yazılar, kaplamalar ve sesler | `npm run night:assets`. `-- --check` seçeneği dosyaları yazmadan karşılaştırır. |
| Taranmış malzeme veya eşya | Aşağıdaki `scans.mjs` adımı. Taranmış eşyanın kalıcı konumunu değiştirirken gömülü matrisi de yenile. |
| Yatak ve havlu duruşu | [Kumaş](drape.py) adımını yeni bir klasörde çalıştır. İncelediğin son duruşları `fabric/` altına al ve modelleri yeniden üret. |
| Sabit geometri, yerleşim, yansıyan renk, UV adaları veya sabit lambalar | Dört ışık haritasını birlikte yenile. Değişen bütün varlıklar için [kayıt](inventory.mjs) da yenilenmeli. |
| İçerik tarayıcısı | `npm run editor:cards` ile yeni modellerin küçük resimlerini gerçek Metal çiziminden üret. |

`node scripts/night/inventory.mjs` kaynakları, dosyaları ve sabit yerleşimi [üretim kaydıyla](receipt.json) karşılaştırır. Sesler ile hareketli modeller de dosya kontrolüne girer. Sabit ışığı etkilemeseler de güncel kaynaklarla üretim kaydı oluşturulmadan kanıtı aynı sayma.

## Modelleme ve malzemeler

[Oda kabuğu](structure.mjs), [yatak](berth.mjs), [salon](lounge.mjs), [zırh](sentinel.mjs), [elektronik](instruments.mjs), [kişisel eşyalar](belongings.mjs) ve [dışarısı](weather.mjs) aynı metre ölçekli oyunda buluşur. [Geometri araçları](../interiors/geometry.mjs) eğri kesitleri, oyukları, yumuşak kenarları ve farklı yönlerdeki parçaları üretir. Köşe renkleri doğrusal, renk haritaları sRGB, normal ve yüzey bilgisi doğrusaldır. Dinamik nesneler kendi hareketlerini korur.

Kumaşların son duruşları Blender 5.2.2 LTS içinde çarpışma ve öz çarpışma, yastıklarda ayrıca iç basınç ile hesaplandı. Son konumlar 0,1 mm birimle kodlanır. [Yatak modeli](drape.mjs) dinlenme pozundan yüzeyi üretir. Oyun kumaş çözücüsü çalıştırmaz. Deney dizinini her yeni denemede değiştir.

```sh
export BLENDER=/Applications/Blender.app/Contents/MacOS/Blender
"$BLENDER" --background --factory-startup --disable-autoexec --threads 4 --python-exit-code 1 --python scripts/night/drape.py -- .tools/cloth-study
"$BLENDER" --background --factory-startup --disable-autoexec --threads 4 --python-exit-code 1 --python scripts/night/drape.py -- .tools/cloth-study towel
```

Sekiz CC0 malzeme ile beş eşyanın [kaynak listesi](sources.json) URL, üretici ve SHA-256 özetlerini taşır. [İndirme ve çözme](scan-codec.mjs) yalnız istenirse çalışır. `ffmpeg` 7.1.1 ile hazırlanmış renk, pürüzlülük ve normal haritalarını yeniden üretir. Farklı FFmpeg derlemelerinin çıktısı bayt düzeyinde değişebilir. Önbellek yolu `LUMA_NIGHT_SOURCES` ile değiştirilebilir. Önbellek hazırsa `--fetch` kullanma. Bu işlem taranmış GLB ve haritaları günceller.

```sh
node scripts/night/scans.mjs --fetch
npm run night:assets
```

## Sabit ışık üretmek

[Üretici](static.mjs) oyun paketini bellekte kurar, gerçek model konumlarını okur ve ikinci UV kümesini ekler. [Paketleyici](../bake/atlas.mjs) eğri kenarları yüzey boyunca ölçer, adaları gerekirse döndürür, her kenarda dört piksel boşluk ve yarım piksel örnekleme payı bırakır. Uygun [CC0 modellerinde](collection.mjs) ayrık UV’ler korunur. Örtüşen defter UV’leri sabit ışık için kullanılmaz.

[Cycles](../bake/cycles.py) ayrı bir arka plan sürecinde 17 sabit alan kaynağıyla doğrudan ve seken yayınık ışığı hesaplar. Dört sekme, sabit tohum 16 ve 192 örnek kullanılır. Malzemenin ortalama yansıtma rengi sekmeleri etkiler. Alıcının kendi rengi, PBR haritaları ve parlak yansıma oyuncuda hesaplanır. [Hareketli parçalar ve açılıp kapanan ışıklar](practicals.json) sabit ışık hesabının dışındadır. Yalnızca yerleşim ve geometri kullanılır. Kamera görüntüsü yüzeye yansıtılmaz.

```sh
export OIDN_DENOISE="/path/to/oidn-2.5.1/bin/oidnDenoise"
npm run night:bake -- .tools/night-light-01 --linear
npm run night:bake -- --install .tools/night-light-01
npm run night:assets -- --check
```

İlk komut boş bir çalışma alanı oluşturur ve modelleri yeniler. `--linear` seçeneği ham kayan noktalı dizileri inceleme için saklar. Hızlı ışık denemesi için ayrı klasörde `--samples 8` kullanılabilir. `--install` seçeneği dört haritayı da dizin, model, boyut ve girdi kontrollerinden sonra değiştirir. Üretim kanıtlarını kısa denemelerle değiştirme.

[Open Image Denoise 2.5.1](https://github.com/RenderKit/oidn/releases/tag/v2.5.1) komut satırı aracı CPU’da `RTLightmap` ile doğrusal HDR verisini süzer. Blender’ın kendi görüntü filtresi bu işlemin yerine geçmez. [Kodlayıcı](../bake/irradiance.py) ışığı PNG’ye yazar ve tekrar açarak baytları karşılaştırır. Test için Blender’ın NumPy ve OpenImageIO içeren Python’ını kullan.

```sh
/Applications/Blender.app/Contents/Resources/5.2/python/bin/python3.13 -B scripts/bake/test_irradiance.py
```

## Başka bir mekânda kullanmak

`LUMA_lightmap`, glTF malzemesinde isteğe bağlı bir Luma uzantısıdır. Standart gövde, normal ve renk verileri korunur. `extensionsUsed` listesine girer. [Khronos standardı](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html) kapsamında kayıtlı bir malzeme özelliği değildir.

```json
{
  "extensions": {
    "LUMA_lightmap": {
      "texture": { "index": 2, "texCoord": 1 },
      "matrix": [1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1],
      "range": 4
    }
  }
}
```

- `matrix` modelin hesap sırasındaki mutlak dünya dönüşümünü sütun sırasıyla taşır. Bir kopyanın konumu, dönüşü veya boyutu değişirse normal canlı ışığa döner. Eski yerine getirince tekrar haritayı okur. Diğer modellerde kalan sabit gölge ve renk katkısı yeni üretime kadar sürer.
- `TEXCOORD_1` her köşe için [0, 1] aralığında `VEC2` olmalı. Çakışmasız adaları içerik üreticisi hazırlamalı. Sabit ışığı yalnız uygun opak, katı, ışık yaymayan yüzeylere ver. Hareketli iskelet, geçirgen cam ve yayım gibi özel durumlar için [tanıyı](../../src/model_check/material.rs) denetle.
- `range` 0,125–256 arasında doğrusal ölçek. Harita yayınık yüzeye gelen ışığın π’ye bölümünü taşır. RGB, sRGB olarak saklanır. Alfa varsa doğrusal bölendir. Okuma `sRGBToLinear(rgb) × range / max(alpha, 1/255)`. RGB haritalarda alfa 1’dir. PNG’yi saydam resim gibi önceden alfayla çarpma.
- [Örnek üretici](../bake/cycles.py) bu deponun düzleştirilmiş, tek ağlı GLB dosyalarını okur. Her glTF hiyerarşisini otomatik açmaz. Mevcut haritayı kullanmak için oyunda normal `scene.model` veya Rust modeli yeterli. Luma’nın yükleyicisi ve ışık hesabı oda adına bakmaz.

## Blender çalışması ve film

```sh
node scripts/night/make.mjs --models --layout --check
node scripts/night/study.mjs
"$BLENDER" --background --factory-startup --disable-autoexec --threads 4 --python-exit-code 1 --python scripts/night/stage.py -- .tools/night/study.json .tools/study-16.blend
npm run test:night:lens
npm run test:night
npm run night:film -- .tools/night-movie-01 3840 60
```

[Blender dosyası](stage.py) düzenlenebilir bir model ve ışık çalışmasıdır. [Tur çıktısı](study.mjs) 60 Hz’de oyunun verdiği kamera ve nesne hareketlerini kaydeder. [Blender eğrileri](tracks.py) açılışta kod çalıştırmadan yağmur, geçişler, mekanik saat, fan, zırh, tavan ışıkları, ekran değişimi ve netleme hareketini gösterir. Dört sabit kamera ve zaman çizelgesindeki on iki işaret kontrol edilebilir. Betik dosyayı yeniden açıp görüntülerin gömüldüğünü ve kesimlerde pozların uyuştuğunu denetler. Durağan çalışma için `study.json` yerine `scene.json` ver. Blender’ın ışığı ve malzeme yorumu Luma’dan farklıdır. Cycles camın iki yüzünü de geçtiği için dosyadaki `Wet film · Cycles` düğümü yağmur pürüzlülüğünü 0,226 ile çarpar. Damlaların normal şiddeti 0,174’tür. Şehir cephelerinin yayım katsayısı 0,418 ile çarpılır. Bunlar Blender’daki önizleme ayarlarıdır. Oyun dosyaları aynı kalır. Canlı etkileşimler ve mekânsal ses oyunda çalışır. [Film](film.mjs) ise Mac’te oyunu JavaScriptCore ile 1/60 saniyelik adımlarla ilerletir. Her kareyi [Metal oyuncusundan](../../examples/night_check.rs) alır. Her adımda 800 stereo örnekle oda sesini karıştırır. `ffmpeg` ve `ffprobe` görüntü ve sesi paketler, akışları ve süreyi denetler. 60 kare/s ana kayıtla 30 kare/s küçük kopya aynı zaman çizgisini kullanır. Çevrimdışı kayıt hızı canlı performans ölçümü sağlamaz.

[Test](verify.mjs) tam kalite Metal ve WebGPU karelerini, [etkileşimleri](route.mjs) ve süreleri yeni bir `output/playwright/i02-*` klasörüne yazar. Önce kareleri ve geçişleri incele. Ham ara görüntüler aynı klasördeyken `node scripts/night/report.mjs --pixels KLASÖR/review` ile farkları yeniden hesaplayabilirsin. Yalnız onaylanan `review` kayıtları [kanıt klasörüne](../../output/night/) gider. `node scripts/night/stability.mjs --pixels` iki şeritteki 16 kareyi sayar ve tepe, parlaklık, yatay komşu ve zamansal farkları tekrar hesaplar. Bu test `ffmpeg` gerektirir.

## Paketi ve girdiyi denetlemek

`npm run test:night:project` yeni bir bağımsız oyun oluşturur, iki hedef için paketi hazırlar ve AI02 raporlarını salt okunur MCP ile karşılaştırır. Mevcut pakette tekrarlamak için önce o projede `node luma.mjs diagnose --platform both --steps 32` ve `node luma.mjs package` çalıştır. Sonra depoda `npm run test:night:project -- --built "../Gece Vardiyası"` kullan. Tarayıcı deneyi rehberin iki dilini, konsolu, lambayı, kartı, turu ve serbest yürüyüşe dönüşü gerçek web oyuncusunda dener. Üç durum değişiminde tarayıcı ilk model isteğini tıklama sonrasında göndermelidir. Tanı aracına oyun kumandası bağlanmaz.
