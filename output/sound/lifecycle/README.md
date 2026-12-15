# S02 · Yenileme, duraklatma ve sesin geri gelmesi

15 Aralık 2026 · [A kararı](../../../roadmap/SOUND.md#s02--ses-ve-yaşam-döngüsü) · [Teknik notlar](../../../ARCHITECTURE.md#s02--sahne-ve-sesin-yaşam-döngüsü) · [Turna Göleti](../../../game/flight.ts) · [Sesli uçuş](../flight.mp4)

Oyun hâlâ aynı dört `scene.sound()` çağrısını kullanıyor. S02’de hatalı bir kaydın çalışan sahneyi silmesini, eski seslerin yeni sahneye taşınmasını ve geçici kesintilerde ortam sesinin kalıcı olarak kaybolmasını sınadık. Sistem çıkışını ve ses seviyesini değiştirmedik. Testler sırasında sadece uygulamanın son çıkışı kısıldı.

## Yeniden yükleme ve kaynaklar

| Sınama | Gözlem |
|---|---|
| [Mac · JavaScriptCore](../../../src/script.rs) | İlk açılış ve 24 geçerli yenileme boyunca sahne başına dört bağlantı. Aralara 96 hatalı aday verildi. Sözdizimi, kurulum, ilk güncelleme ve bozuk ses komutu ayrı ayrı reddedildi. Eski oyun yeni kare üretmeye devam etti. |
| [Chrome · WebGPU](web.json) | Üç geciktirilmiş WAV isteği sahneden çıkınca iptal edildi. Dönüşte dosyalar birer kez alındı. Sekiz ek açılış ve üç düzeltmede hazır dosyalar için ek istek olmadı. Üç bozuk sürüm sıfırlama üretmedi. Hata ve düzeltme sonrasındaki sekizer tamponda sinyal vardı. X ile çıkınca son sekiz tampon sessizdi. |
| [Karıştırıcı kapasitesi](checks.txt) | Ses işleme bekletilirken tek döngülü sahne 256 kez sıfırlandı. Kira’nın 128 yeri doldu. İşleme devam edince tek ses kaldı. İki kanalda da RMS 0,088388 ve en yüksek örnek 0,125 oldu. |
| [Tek seferlik sesler](checks.txt) | Duraklama sırasında gelen 240 olay birikmedi. Çıkış açılışı geciktirilirken saniyede 60 olaydan 120’si denendi. En çok 15 tanesi bekledi, 250 ms oyun süresini geçenlerin hiçbiri sonradan çalmadı. |
| [Uzun duraklama](checks.txt) | 48 kHz’de 120 saniyelik çevrimdışı işlemede 5.760.000 stereo örnek çifti sessizdi. Kısılma tamamlandıktan sonra konum farkı sıfırdı. Dönüşte bir ses çaldı. Kaynak kaldırılınca etkin ses ve Luma dosya önbelleği sayıları sıfırlandı. |

İlk duraklama kontrolü konumu 13,33 ms erken örnekledi. Kira konumu bir sonraki tamponun başında yayımlıyor. [Test](../../../src/audio/tests.rs) şimdi önce duraklatılmış durumu ve sessiz tamponu doğruluyor, sonra iki dakikayı ölçüyor. Bu sayımlar etkin sesleri ve dosya önbelleğini kapsar. İşletim sistemi belleği için uzun süreli sızıntı ölçümü yapılmadı.

## Ses çıkışı

**Mac.** [CoreAudio deneyi](checks.txt) ilk açılışta aygıt bulunamamasını yazılımla üretti. Bir saniyelik bekleme dahil 1,154 saniyede dört sesin saati de ilerledi. Ardından tamponların durması denetimli olarak tetiklendi. Aynı varsayılan aygıt üzerinde gerçek CoreAudio akışı yeniden açıldı. Dört ses 12,7 ms içinde tekrar etkinleşti. Bu tek koşunun süresi kesinti algılama eşiğini içermez. Su için aynı PCM belleği kullanıldı. Su ve rüzgâr yaklaşık 0,197 saniyeden, iki klip güncellenen 1,0 saniye konumundan devam etti.

[Denetleyici testi](../../../src/audio/native.rs) 1,5 saniyelik yönlendirme aralığında ve 600 saniyelik duraklamada ikinci çıkış açılmasını önlüyor. Etkin oyunda iki saniye tampon ilerlemesi görülmezse kurtarma devreye giriyor. Başarısız denemeler arasında 1, 2, 4, 8 ve 8 saniye bekleniyor. Bu süreleri testte sanal saatle ilerlettik.

**Tarayıcı.** [Deney](../../../scripts/check-audio-lifecycle.mjs) ilk oturumda Web Audio saatini 3,5 saniye askıya aldı. Bir tıklamadan sonra aynı ses bağlamı sekiz sesli tampon üretti. Playwright’ın odak benzetimi arka sekmeyi görünür tuttuğu için gizlenmeyi ayrı, geçici profilli bir Chrome sürecinde iki gerçek sekmeyle sınadık. Tarayıcının ürettiği iki görünürlük olayının arasındaki süre 30,576 saniyeydi. İlk 350 ms sonrasındaki 20 tamponun tümü sessizdi, sekme geri açılmadan önce bağlam askıdaydı. Dönüşte sekiz tamponun sekizinde de etkileşime gerek kalmadan ses geldi. Her oturumda tek bağlam kullanıldı. [Ham gözlemler](web.json) iki oturumu ayrı gösteriyor.

[Normal oynatma](live.json) sırasında Chrome’da 1920 × 1080 WebGPU ve 48 kHz çıkışla beş saniyede 117 tampon gözlendi. Sessiz, geç, geçersiz veya arası boş kalan tampon yoktu. En düşük zamanlama payı 35,1 ms.

**Açık sınırlar.** Fiziksel kulaklık takıp çıkarma, Bluetooth yönlendirmesi, duyulan gecikme ve kalıcı olarak kapatılmış bir tarayıcı ses bağlamının yeniden oluşturulması doğrulanmadı. Çalışan bir döngünün WAV dosyasını aynı yolda değiştirmek, önbelleği kendiliğinden yenilemez. B seçeneğindeki tek ses kontrolleri eklenmedi.

## Kalite ve süre

[S01](../README.md) ve S02 için üç rota, iki platform ve iki konum karşılaştırıldı. [Düzeyler](levels.tsv) ve [örnek farkları](summary.tsv) korundu. 0 ve 100 km’deki 12 ham PCM kaydı önceki sürümle bayt bayt eşleşti.

Apple M3 Pro, Metal, panel kapalı, 1920 × 1080, Turna Göleti, aynı kamera ve grafik ayarları. Her tur 180 kare. Her iki sürüm de sesli ölçüm derlemesiyle çalıştı. CoreAudio etkin ve Kira ana çıkışı sessizdi. AC güç bağlı, pil %77 civarındaydı. Arka plan yükü sabitlenmedi.

| Sıra | Sürüm | Ortalama | p95 | FPS |
|---|---|---:|---:|---:|
| 1 | [S01 · 39b451e](before1.txt) | 29,43 ms | 31,37 ms | 34,0 |
| 2 | [S02](after1.txt) | 29,49 ms | 31,37 ms | 33,9 |
| 3 | [S02](after2.txt) | 29,36 ms | 31,17 ms | 34,1 |
| 4 | [S01 · 39b451e](before2.txt) | 29,39 ms | 31,13 ms | 34,0 |

İki turun ortalaması 29,41 ms ve yaklaşık 29,43 ms. Koşuların kendi aralarındaki değişim daha büyük. Bu ölçümden hız artışı veya düşüşü çıkaramıyoruz. 60 FPS hedefi açık. M1 ve UE5 doğrulamaları ertelendi.

## Yeniden çalıştırma

Depo kökünde, güncel Chrome, Node, Playwright CLI ve wasm-bindgen ile çalıştırın. Test sunucusu yereldir. Tarayıcı deneyi geçici profilini kapandığında kaldırır. [S01 adımları](../README.md#yeniden-çalıştırma) ham PCM üretimini ve sesli performans derlemesini anlatıyor. Aşağıdaki canlı deney için normal dağıtım WASM’ını kullanın.

```sh
npm test
cargo test --locked --release --lib -- --nocapture --test-threads=1
cargo test --locked --release --lib -- --ignored --nocapture --test-threads=1
cargo build --locked --release --lib --target wasm32-unknown-unknown
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
node scripts/check-audio-lifecycle.mjs .tools/s02/yeni
node scripts/check-sound-live.mjs .tools/s02/oynatma
npm run check
```
