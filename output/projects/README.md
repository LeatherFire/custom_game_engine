# J01-B · Motorun dışında iki oyun

20 Aralık 2026 · Apple M3 Pro, macOS 26.6, Chrome 159 · [Başlangıç ve karar](../../roadmap/PROJECTS.md) · [Komutlar](../../scripts/luma.mjs) · [Paket kayıtları](packages.json) · [Mac deneyi](mac.tsv)

**TypeScript ve Rust projeleri kendi klasörlerinde oluşturuldu.** Oyunların kaynak dizinlerini ve Rust projesinin derleme çıktılarını sildikten sonra iki Mac uygulaması ve iki web dağıtımı açıldı. Temiz bir Mac’te kurulum henüz doğrulanmadı. Bu nedenle J01’in kabulü açık.

![Işık İskelesi, Chrome’da ilk görünüm](ts-play-start.png)

## J07 ile ikinci cihaz hazırlığı

27 Aralık 2026 · Kullanıcı ikinci Mac ve Finder doğrulamasını erteledi. J01 açık kalıyor. [J06](../project-center/README.md) proje merkezinin aynı Mac’teki kontrolleri bu kabulün yerine geçmez.

26 Aralık 2026 · [Sürüm kaynağı](https://github.com/LeatherFire/custom_game_engine/tree/79412f548a7e776c497af9d2bb847d2e65e15408) · [Dört paket](j07/packages.json) · [İlk Mac kaydı](j07/mac.tsv) · [ZIP’ten açılan kopya](j07/unpack.tsv) · [Sıcak yenileme](j07/hot.json)

[Dağıtım yolu denetiminden](../../scripts/projects/distribution.mjs) önceki U05 denemesinde macOS programında TypeScript için 711, Rust için 771 ev dizini yolu eşleşmesi vardı. Yeni dağıtımlarda iki Mac ve iki web çıktısındaki toplam 58 dosyayı taradık. Bu bilgisayarın ev dizinine ait eşleşme yok. Rust derlemesi ve TS oyunu ayrı proje dizinlerinden çalıştı. Hata tanısında gerçek dosya ve satır bilgileri korunuyor.

| Deneme | İlk durum | Sonuç |
|---|---|---|
| Işık İskelesi · TypeScript | [Metal’de eksik doku](j07/ts-error-metal/frame-1.png) · [WebGPU’da eksik doku](j07/ts-error-web/frame-1.png) | [Metal’de fener](j07/ts-ok-metal/frame-1.png) · [WebGPU’da fener](j07/ts-ok-web/frame-1.png) |
| Gümüş Ada · Rust | [Metal’de E0308](j07/rust-error-metal.json) · [WebGPU’da E0308](j07/rust-error-web.json) | [Metal derlemesi](j07/rust-ok-metal.json) · [WebGPU derlemesi](j07/rust-ok-web.json) |
| Chrome’da TypeScript | [Açılış](j07/ts-play-start.png) | [D ile hareket](j07/ts-play-move.png) |
| Chrome’da Rust | [Açılış](j07/rust-play-start.png) | [D ile hareket](j07/rust-play-move.png) |

İki uygulama için yerel aktarım arşivi `J01-Apple-Silicon-79412f5.zip` hazırlandı. SHA-256 özeti `e2afe7ef465f916545eddd729be7f0f322697eace7c1eada751821081d3025d2`. Bu arşiv, geliştirici önizlemesinden ayrı olarak yalnız iki test uygulamasını, yönergeyi, lisansları, ilk ölçümü ve [açılış](../../scripts/projects/check-mac.sh) ile [karşılaştırma](../../scripts/projects/compare-mac.sh) betiklerini içerir. Uygulamalar çıkarıldığında iki imza ve ikili özetleri, TypeScript oyun kodu ve 24 Metal karesi aynı M3 Pro’da yeniden doğrulandı.

Temiz ikinci Mac’te önce elle açılışı, donanımı, macOS sürümünü ve varsa güvenlik uyarısını kaydet. Sonra arşiv içindeki yönergeyi kullan. Yeni ölçümün bilgisayar ve satır sırası farklı olabilir. Uygulama kimliği ve özetler ilk kayda uymalıdır. Aynı bilgisayardaki ikinci açılış J01’i kapatmaz.

```sh
node scripts/projects/report.mjs output/projects/j07
/bin/sh scripts/projects/compare-mac.sh output/projects/j07/mac.tsv output/projects/j07/unpack.tsv
```

## U05 sonrası yeniden deneme

26 Aralık 2026 · [Yeni paketler](u05/packages.json) · [Mac açılışları](u05/mac.tsv) · [Sıcak yenileme](u05/hot.json)

Bağımsız TS şablonuna yerleşik karakter ve bildirimi eklendi. Mac uygulaması ayrıca kayıt kimliği taşır. Aynı deneyi yeniden yaptık. TS için Mac’te 17, web’de 16 dosya doğrulandı. Rust için sayılar 12 ve 13 olarak kaldı. İki uygulama 24 kare çizdi. Sekiz görüntü incelendi. Eksik dokuyla paketleme durdu. Sıcak yenileme hatalı kodu reddetti, düzeltmeden sonra yeni sürümü açtı. Aşağıdaki ilk deney ve temiz cihaz için kayıtları sakladık. Yeni kayıtları `node scripts/projects/report.mjs output/projects/u05` ile denetle.

| Başlangıç | Hareket | Tanı |
|---|---|---|
| [TypeScript](u05/ts-play-start.png) | [D tuşu](u05/ts-play-move.png) | [Eksik doku](u05/ts-error-web/frame-1.png) · [Düzeltme](u05/ts-ok-web/frame-1.png) |
| [Rust](u05/rust-play-start.png) | [D tuşu](u05/rust-play-move.png) | [E0308](u05/rust-error-metal.json) · [Düzeltme](u05/rust-ok-metal.json) |

## Ne yaptık?

1. [Deney](../../scripts/projects/verify.mjs) motor dizini dışında **Işık İskelesi** ve **Gümüş Ada** oluşturdu. İkinci oluşturma girişimleri reddedildi. Örnek sahne listeleri, temel sahne, motor kilidi ve Kehribar bildiriminin özetleri değişmedi. [TS](../../scripts/projects/templates/main.ts) ve [Rust](../../scripts/projects/templates/lib.rs) başlangıç oyunları WASD ile küreyi mavi karenin üzerine taşımayı hedefliyor.
2. İki oyun için de [aynı deney girdisini](../../scripts/projects/fixture.mjs) ekledik. [Khronos Lantern](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/Lantern/README.md#legal) Microsoft, sbtron, 2017, CC0 1.0. [Özgün GLB](../../assets/LICENSE.md#lantern) özetini doğruladık. Geçici kopya glTF, dış tampon ve ayrı renk dokusu olarak hazırlandı. Şablon feneri kendiliğinden eklemez.
3. TS’de renk dokusunu kaldırdık. Mac ve tarayıcı tanı oturumlarında model eksikken diğer nesneler göründü. Paketleyici de eksik dokuyu reddetti. Dosya geri gelince iki platformda modeli ve gölgesini gördük. Her deneme ayrı oturumda yapıldı. Önceki görüntünün korunduğu uzun oturum [AI02-B](../diagnostics/README.md) deneyidir.
4. Rust’ta bilerek yanlış türde bir sabit ekledik. İki Cargo denetiminde de `E0308`, `src/lib.rs` satır 71, sütun 17 geldi. Düzeltme geçti. Rust tanısı derleme düzeyindedir ve kare kimliği vermez.
5. İki hedefin dağıtımlarını kaynak klasörlerinden dışarı taşıdık. Silinen geçici oyun dizinleri dışında motor geliştirme makinesinde kaldı. [Denetim betiği](../../scripts/projects/check-mac.sh) uygulamaları ayrı boş çalışma dizinleri, geçici HOME, TMPDIR ve sınırlı ortamla açtı. İki yerel imza doğrulandı. Metal’de uygulama başına 24 kare sunuma gönderildi ve çıkış kodu 0 oldu. Bu bir fiziksel sunum süresi ölçümü değildir.
6. [Chrome deneyi](../../scripts/projects/browser.mjs) her web klasörünü ayrı bir yerel sunucudan yeni bir tarayıcı oturumunda açtı. WebGPU yüzeyi 960 × 600, biçimi bgra8unorm. D tuşu 24 tarayıcı güncellemesi boyunca basılı kaldı. İki oyunda da bakır küre sağa gitti. Başlangıç ve hareket sonrasındaki dört görüntü incelendi. Tarayıcı hata kaydı boş. Giriş zamanı sabitlenmedi, hareket uzaklığından dil veya hız karşılaştırması çıkarılamaz.

| Deney | Metal | Chrome WebGPU |
|---|---|---|
| TS eksik doku | [Tanı](ts-error-metal/attempt-1.json) · [Kısmi görüntü](ts-error-metal/frame-1.png) | [Tanı](ts-error-web/attempt-1.json) · [Kısmi görüntü](ts-error-web/frame-1.png) |
| TS düzeltme | [Tanı](ts-ok-metal/attempt-1.json) · [Görüntü](ts-ok-metal/frame-1.png) | [Tanı](ts-ok-web/attempt-1.json) · [Görüntü](ts-ok-web/frame-1.png) |
| Rust derleme | [Hata](rust-error-metal.json) · [Düzeltme](rust-ok-metal.json) | [Hata](rust-error-web.json) · [Düzeltme](rust-ok-web.json) |
| Işık İskelesi dağıtımı | [24 kare](mac.tsv) | [Başlangıç](ts-play-start.png) · [D sonrası](ts-play-move.png) |
| Gümüş Ada dağıtımı | [24 kare](mac.tsv) | [Başlangıç](rust-play-start.png) · [D sonrası](rust-play-move.png) |

TS tanı görüntüleri 768 × 512 çözünürlükte 8 sabit adımdan sonra alındı. Eksik kaynak `assets/paint.png`, model `assets/lamp.gltf`, nesne 4, düğüm `LanternPole_Body`. Doku değişince giriş kodunun özeti sabit kaldı, içerik anahtarı değişti. İki hedefte aynı durumun içerik anahtarı eşleşti. Düzeltmeden sonra altı nesne kaydedildi.

[Sıcak yenileme](../../scripts/projects/hot.mjs) ayrı bir TS projesinde gerçek JavaScriptCore ve Chrome oyuncularını çalıştırdı. [Kayıtta](hot.json) TS2322 derlemeyi durdurdu. Reddedilen aday kayıtlı durumu değiştirmeye çalıştı. Geçerli aday hâlâ ilk değeri okuyup ikinci değeri yazabildi. Son reddedilen aday ikinci değeri okudu. Rust değişiklikleri yeniden derlenir.

## Paket içeriği ve süreler

| Oyun | Mac dosya / bayt | Web dosya / bayt | İki hedefi paketleme | Chrome bekleme |
|---|---:|---:|---:|---:|
| Işık İskelesi · TS | 14 / 32.142.908 | 14 / 26.039.367 | 17,00 sn | 907 ms |
| Gümüş Ada · Rust | 12 / 32.105.902 | 13 / 26.042.067 | 111,69 sn | 627 ms |

[Paket listesi](packages.json) her dosyanın SHA-256 özetini, zamanları, web isteklerini ve görsellerin özetlerini içerir. Her ikisinde de yalnız model, iki yan dosya, oyun bildirimi, seçilen model lisansı, gökyüzü, ses, fizik ve hedefe özgü Cargo bildirimleri ile oyuncu dosyaları bulunur. Seçilmemiş WAV ve onun lisansı, Kehribar içeriği, editör, MCP, geliştirme sunucusu ve tanı özellikleri paketlere girmedi. TS’nin Mac ve web oyun kodu bayt bayt aynı. Rust web oyununda oyun kodu WASM içindedir.

Her hücre tek gözlemdir. TS motorun mevcut derleme önbelleğini, Rust ayrı bir proje dizinini kullandı. Rust’ta önce geliştirme profiliyle Cargo tanısı alındı. Dağıtım profili başlangıçta boştu. Cargo kaynakları önbellekteydi. Chrome süresi sayfaya gitme isteğinden yükleme yazısının kapanmasına ve doku isteğinin tamamlanmasına kadar ölçüldü. Tam görünen ilk kareyi veya oynanış FPS’sini ölçmez. Adaptör bağlıydı. Güç ve arka plan yükü sabitlenmedi. M1 ve UE5 ayrı açık hedeflerdir.

## Tekrarlama ve temiz cihaz

Yeni geçici klasörlerde ikinci çalıştırma da geçti. İki koşunun sekizer görüntüsü incelendi. Yukarıdaki paketler ve süreler ilk koşuya ait. Yerel aktarım arşivi `J01-D1utmL.zip` için SHA-256 `366ddecaa60301a74ff0d9da479a28c06904813e0ec25f1b775406164d6d9e14`. Arşiv açıldığında iki imza doğrulandı. Dört paketin 53 dosyası [kayıtlarla](packages.json) eşleşti. İkili dağıtımlar Git dışında tutuluyor.

Mevcut yolları da yeniden çalıştırdık. `npm test` ile 110 test, Rust kütüphanesinde 227 test ve ayrıca 35 donanım testi geçti. Tanı özelliği açık Rust koşusunda 228 test geçti. Bu koşu önceki testleri de içeriyor. [AI02’nin beş denemesi](../diagnostics/README.md) ve [Kehribar’ın 256 adım, 24 görüntü çifti](../rust-game/README.md#yeniden-üretme) yeniden doğrulandı. Editör derleme denetimi geçti.

```sh
npm run test:projects
node scripts/projects/report.mjs
```

İlk komut Apple Silicon Mac, sistem araçları, Node, Rust, WASM hedefi, uyumlu wasm-bindgen, Chrome ve Playwright CLI ile yeni bir geçici dizin oluşturur. Kayıtları ve uygulamaları orada bırakır. Eski kanıtları değiştirmez. İkinci komut depodaki arşivi çevrimdışı denetler. Yeni koşuyu kabul etmeden önce sekiz PNG’yi, JSON kayıtlarını, mac.tsv ve süreleri incele.

**J01’in açık adımı** aynı iki uygulamayı motor, Node ve Rust bulunmayan temiz bir Apple Silicon Mac’e taşımak. Finder’dan açılışı, güvenlik uyarısını, aktarım biçimini, makine ve işletim sistemi sürümünü kaydet. Ardından [betikle](../../scripts/projects/check-mac.sh) uygulama özetlerini karşılaştır. Deney dizininde şu komut çalışır.

```sh
/bin/sh check-mac.sh "ts/Işık İskelesi.app" "rust/Gümüş Ada.app" > mac.tsv
```

Bu adım için burada ikinci bir temiz Mac veya hazırlanmış temiz macOS sanal makinesi yoktu. Yerel imza Developer ID, noter onayı veya mağaza dağıtımı kanıtı sağlamaz. [Apple’ın dağıtım deneyi](https://developer.apple.com/forums/thread/130560) güvenlik önbelleğinin de sonuçları etkileyebileceğini açıklıyor.
