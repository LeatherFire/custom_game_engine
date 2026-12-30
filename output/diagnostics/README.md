# AI02-B · Hangi sürümü görüyorum?

27 Aralık 2026 · [Beş denemeyi incele](index.html) · [TypeScript kataloğu](capabilities.json) · [Karar ve AI03](../../roadmap/DIAGNOSTICS.md) · [Yol haritası](../../ROADMAP.md)

**Tanı raporu her denemede üç soruyu yanıtlıyor.** Hangi kod denendi? Hangi kare gösteriliyor? En son ne zaman bütün modeller yüklendi? Betik hatasında önceki PNG korunuyor ve `stale` işareti geliyor. Tam bir görüntü hiç üretilmediyse `lastGood` boş kalıyor.

## Kendi sahnen

Proje kökünde tek komutla başla. Birinci komut varsayılan Metal sahnesini, ikinci komut otomobili iki platformda izler.

```sh
npm run --silent diagnose -- game/main.ts
npm run --silent diagnose -- game/car.ts --platform both --watch
```

- Aynı projede `Scene` alan bir kurulum işlevini varsayılan olarak dışa aktaran bir TS dosyası ver. [Küp ve küre](../../game/main.ts) örnektir. Oyun API’sinde veya sahne listesinde değişiklik gerekmez.
- Her hedef için bir JSON satırı yazılır. `file` alanındaki `.tools/ai02/session-…/metal/latest.json` veya `web/latest.json` dosyasını aç. PNG ve API yollarını bu dosyanın klasörüne göre çöz. Tek istekte kısmi görüntü veya hata için çıkış 2. Uyarıda çıkış 0.
- `--platform metal`, `web` veya `both` seç. `--steps 8` varsayılan, 1–120 arası. Her denemede zaman sıfırdan başlar. Başarılı değişiklikler arasında `scene.state` taşınır. Durum sayacı hatalı adayın değişikliklerini devralmaz.
- `--watch` oturumunda TS veya varlık değişiklikleri yeni bir deneme başlatır. Terminalde Enter yeni rapor ister, Ctrl+C kapatır. Her istek kendi kayıtlarını saklar. Uzun denemelerde disk kullanımına dikkat et.
- Bu komut kendi geliştirme oturumunu çalıştırır. Açık oyuncuya veya editör penceresine bağlanmaz. Tüm istemciler aynı TS kaynağından derlenir. Metal için Apple Silicon Mac, web için Chrome, WebGPU, WASM hedefi ve `Cargo.lock` ile eşleşen `wasm-bindgen` gerekir. Önce motordaki `.tools/wasm-bindgen`, ardından PATH kullanılır. Node 25 ile sınandı. Cargo bağımlılıkları yerelde olmalı. İlk Playwright CLI çalıştırması internet isteyebilir.
- `npm run diagnose:api` ile [25 tip, 89 üye ve 27 metodu](capabilities.json) kaynak satırlarıyla yeniden çıkar. Metotlar üye sayısına dahildir. Tip bildirimleri kapsanan oyun API’sini gösterir.
- `npm run --silent diagnose:rust -- games/amber/Cargo.toml` ayrı bir Cargo denetimi yapar. [Kehribar](../../games/amber/README.md) geçti. [Hatalı Rust örneği](../../scripts/diagnostics/cargo.test.mjs) E0308 için dosya, 2. satır ve 19. sütunu doğruluyor. Derleme denetimi kare üretmez. Rust oyununun çalışma anındaki envanteri bu kapsamın dışında. Yalnız güvendiğin projeleri çalıştır. Cargo derleme betikleri çalışabilir.

## Deney

U05-B ile `scene.save` ve `Character` bildirimi eklendi. Tanı oturumu kayıt yuvasını açmaz. Bir oyuncunun gerçek kaydı denemeyle değişmez. Konum geri bildirimi oyunla aynı karakter adımından gelir. [Kıyı Nöbeti kayıt ve hareket deneyi](../trail/README.md) gerçek oyun paketini ayrıca sınar.

Özgün [Khronos Lantern](../../assets/LICENSE.md#lantern) Microsoft, sbtron, 2017, CC0. [Deneyde](../../scripts/diagnostics/fixture.mjs) geçici bir kopyayı glTF, tampon ve ayrı renk dokusuyla hazırladık. Modelin ve dokunun özgün dosyalarına dokunulmadı. Model kimlikleri 2 ve 3 aynı kaynağı kullanır.

| Deneme | Sonuç | Gösterilen | Son eksiksiz | Kayıtlar |
|---|---|---|---|---|
| 1 · Açılış | İki fener, zemin ve düşen küre | 1 | 1 | [Metal](metal/attempt-1.json) · [WebGPU](web/attempt-1.json) |
| 2 · paint.png kaldırıldı | RESOURCE_MISSING, iki fener yüklenemedi | 2, kısmi | 1 | [Metal](metal/attempt-2.json) · [WebGPU](web/attempt-2.json) |
| 3 · Boyut metne çevrildi | TS2322, game/room.ts satır 9 | 2, eski | 1 | [Metal](metal/attempt-3.json) · [WebGPU](web/attempt-3.json) |
| 4 · İlk güncelleme hata verdi | SCRIPT, game/room.ts satır 5 | 2, eski | 1 | [Metal](metal/attempt-4.json) · [WebGPU](web/attempt-4.json) |
| 5 · Doku ve kod düzeltildi | İki fener geri geldi, küre yeşil, etkin hata yok | 5 | 5 | [Metal](metal/attempt-5.json) · [WebGPU](web/attempt-5.json) |

İkinci denemede betik aynı kalıyor. Doku kaybolduğu için sahne sürümü değişiyor. Hata `LanternPole_Body` düğümüne, `LanternPost_Mat` malzemesine ve `/images/0/uri` alanına gidiyor. Sonraki iki başarısız denemede yeni PNG kaydedilmiyor. İlk açılışta doğrudan hata ve sonrasında düzeltme ayrıca [birim testinde](../../scripts/diagnostics/session.test.mjs) ve Metal izleme oturumunda sınandı.

Her iki hedefte 8 × 1/60 saniyelik simülasyon sonunda düşen kürenin merkez yüksekliği 0,502082 m. Tarayıcıdaki iki yükleme turu simülasyonu ilerletmedi. Nesne kimlikleri ve konumlar tam eşleşti. Yatay konumlar 0,07 → 0,30 → 0,53 m. Reddedilen iki aday sayacı ilerletmedi.

## Ajan için alanlar

| Alan | Kullanım |
|---|---|
| `schema`, `session`, `platform`, `scene` | Şema 1. Oturumlar ve hedefler arasında yalnız sayısal kimlikle eşleştirme yapma. |
| `attempt.id`, `files`, `sourceSha256`, `bundleSha256` | Son denemenin kaynak listesi ve derlenen paketin özeti. Derleme başarısızsa paket boş. |
| `attempt.status`, `issues`, `frameId` | ok, warning, partial veya error. Etkin tanılar yalnız bu denemeye ait. Yeni kare üretilemediyse kimlik boş. |
| `displayed.id`, `revision`, `png`, `sha256` | Gösterilen karenin benzersiz kimliği, içerik anahtarı, göreli dosyası ve PNG özeti. İlk deneme başarısızsa displayed boş. |
| `displayed.inventory` | Kamera, güneş, canlı nesneler, modeller, yan dosyalar ve ses tanımları. [Oyun arayüzünde](../ui/README.md) `ui` ayrıca görünür öğeleri, rolleri, sınırları ve odağı taşır. Canlı nesne ekranda görünmeyebilir. Sesin duyulduğunu bu kayıt kanıtlamaz. |
| `stale`, `lastGood` | Eski görüntü gösteriliyorsa işaretlenir. Son eksiksiz karenin kaydına ayrı gidilebilir. Uyarılı ama tüm modelleri yüklenmiş kare buna dahil olabilir. |
| `timings` | Derleme, isteğe yanıt, yükleme ve çizim, envanter, PNG ve özet süreleri. Alanlar kısmen örtüşür. |

## Ölçüm

30 Aralık 2026 · M3 Pro, Quality, 768 × 512, panel kapalı. UI16 katalog yenilemesi sırasında her hedefte üç yeni kare alındı. Güç ve arka plan yükü sabitlenmedi. Aralıklar yalnız bu üç gözleme aittir.

| İşlem | Metal | Chrome WebGPU |
|---|---:|---:|
| Envanter çıkarma | 0,076–12,299 ms | 0,1–1,8 ms |
| PNG alma | 8,693–11,288 ms | 84–95 ms |
| Kullanılan dosyaların ve PNG’nin özeti | 12,127–17,17 ms | 7,897–8,856 ms |
| Çizim isteği ve araçlarla iletişim | 481,461–1.438,028 ms | 2.062,864–2.509,874 ms |

İstek, TS derlemesini ve ayrı özet adımını içermez. Metal’de ilk isteğe cihaz kurulumu girebilir. Web’de Playwright komutunun iletişim süresi dahildir. Tarayıcı kurulumu ayrıdır. Oturum her denemede model önbelleğini boşaltır. Sonuçlar oyun FPS’sini ölçmez. M1 ve eşlenmiş UE5 karşılaştırması açık.

## İlk AI02 teslimindeki diğer kontroller

- Otomobil sahnesinde iki platform da 56 canlı nesne ve aynı içerik anahtarını verdi. Q03’ün `SAMPLER_OVERRIDE` uyarısı boya malzemesine bağlı kaldı. Geliştirme denetimi bu uyarıyla oyunu durdurmuyor.
- 12 dış model, dört hata denetimi ve iki bitki adı her iki hedefte tekrar çalıştırıldı. [Q03 arşivindeki](../models/results.json) 36 model raporuyla tam eşleşme sağlandı.
- Tanı özelliği açıkken 228 Rust testi, normal derlemede 227 Rust testi geçti. Ortak testleri iki kez saymıyoruz. Ayrıca 35 donanım ve 94 JavaScript testi geçti. Mac oyuncusunun ve editörünün imzaları kontrol edildi. Üretim WASM arayüzünde `diagnostic_inventory` ve `diagnostic_begin` bulunmuyor.

## Kanıtı yenile

```sh
npm run diagnose:api
npm run test:diagnostics
node scripts/diagnostics/report.mjs --reviewed DIZIN
node scripts/diagnostics/gallery.mjs
npm run check
```

İlk iki komuttan sonra geçici dizindeki altı PNG’yi incele. Yalnız kabul edilen koşunun dizinini `DIZIN` yerine kullan. Ölçüm tablosunu yenile. [Kayıt denetimi](../../scripts/diagnostics/report.mjs) dosya ve görüntü özetlerini, kritik tanıları, durum aktarımını ve iki hedefteki nesneleri sınar. Son komut arşivi çevrimdışı okur.

## N03 ile ek denetim

[Gölet deneyi](../../scripts/diagnostics/verify-animator.mjs) aynı kaynaktan iki turna kullanır. Hatalı durum tanımı ve geçersiz elle seçim ayrı ayrı `partial` ve `ANIMATION_CLIP` üretti. Yalnız ikinci nesnenin kimliği verildi. Düzeltilmiş sürümde iki platform da `ok` döndürdü. [Sonuçlar](../animator/diagnostics.txt)
