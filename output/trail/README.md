# Kıyı Nöbeti · U05-B

[Oyunu oluştur](../../GUIDE.tr.md#kıyı-nöbeti) · [Oyun kodu](../../scripts/trail/src/main.ts) · [İskele ve kıyı](../../scripts/trail/src/shore.ts) · [K1 ve H1 kararı](../../roadmap/PARITY.md#u05--oyun-apisi)

Oyuncu gölün üzerindeki iskelede Çam, Dalga ve Güneş levhalarına sırayla ulaşır. Son iskelede diğer gezgin nöbeti devralır. Dil, mola, devam, silmeyi iptal etme ve yeniden başlama oyunun kendi arayüzündedir. Aynı TypeScript projesi iki platforma paketlenir.

![Çam işareti](metal-pine.png)

## Sonuç

26 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome/159.0.0.0 · 1280 × 800 · [Kare özetleri ve ölçümler](summary.json)

| Hedef | Bitiş | Etkin süre | Geçen süre | Mesafe | Adım olayı | Kare | En uzun aralık |
|---|---:|---:|---:|---:|---:|---:|---:|
| [Metal](metal.json) | 19 | 629,3 sn | 647,2 sn | 887,2 m | 1.094 | 20.967 | 334,6 ms |
| [WebGPU](web.json) | 17 | 612,1 sn | 644,6 sn | 793,6 m | 980 | 25.367 | 321,8 ms |

Toplam süre, mesafe, adım ve kare sayısını ilk Çam kaydından oyuna döndükten sonra ölçtük. İlk bitiş Çam’dan başladı. Sonraki her bitiş üç işareti de içeriyor. En uzun aralık, o oyuncu oturumunda iki kare arasındaki en yüksek süreyi gösterir. Görüntü alma ve dosyaya yazma da oyunu bekletebilir. Metal’de aynı anda en çok 4 ses gözlendi. İki adım kaydı 48 kHz mono ve 280 ms. Kaynak dosyalar ayrı dinlendi. Canlı karışımın işitsel kalitesi ve fiziksel kulaklık denenmedi.

[Mac uygulaması](packages.json) 48,75 MiB, WebGPU paketi 42,77 MiB. İmza yerel. Uygulama 24 kareyle açıldı. İki pakette aynı oyun kodu ve varlık özetleri doğrulandı. [AI02](diagnostics.json) iki platformda 40 adım sonunda 831 nesne gördü. Hata yok. Dört rüzgâr uyarısı korundu. Eğrelti, çiçek, çimen ve çamın hareketi hâlâ dosya adına bağlı.

İlk kısa denemede konumun ondalık son hanesindeki fark tam eşitlik testini bozdu. Denetim artık bir mikrometre toleranslı. Dar pencerede iki basamaklı mesafe değiştiğinde menü düğmesi kayıyordu. Mesafe ayrı açıklama satırına taşındı. Tabloda bu değişikliklerin ardından alınan tam koşu var. [Kılavuzdaki tek karakter örneği](../../GUIDE.tr.md#kıyı-nöbeti) ayrıca yeni TS projesinde çalıştırıldı. İlk denemede eksik gezgin dosyası iki hedefte de bildirildi. Şablona model ve bildirimi eklenince iki tanı başarılı oldu.

[U05’ten sonra tekrarlanan J01 deneyi](../projects/README.md#u05-sonrası-yeniden-deneme) iki dilde ayrı proje oluşturma, tanı, sıcak yenileme ve dağıtım denetimlerini içerir.

### Son Mac açılış denetimi

Yukarıdaki tam koşudan sonra Fener Rotası’nın örtülü test penceresinde zaman aşımı görüldü. [Pencere düzeltmesinin](../ui/README.md#u05-ile-yeniden-deneme) ardından [yeni paketi](after-smoke.json) oluşturduk. Oyun kodu, varlıklar ve dağıtım WASM’ı aynı özetleri verdi. Değişen Mac uygulaması için 24 karelik başlangıç, bir tam rota ve hata durumları yeniden sınandı. Bu kısa tekrar tablodaki süreye eklenmedi.

## Deney

- **Ortak rota.** Menü dilini değiştir, uzaktan levhaya tıkla, mola ver, hareketi doğrula. Korkuluğa dayan ve geri gitme tuşu basılıyken mesafe ile adım sayısının sabit kaldığını doğrula. İlk işareti kaydet. Oyun kodunu yeniden aç, kayıtlı iskeleden devam et. Dalga ve Güneş levhalarına yürü. Her levhada gerçek model seçimi ve kayıt değerini denetle. Selam bitince silmeyi iptal et, sonra onayla. Aynı karakter ve sahneyle tekrar yürü.
- **Metal.** [Deney](../../examples/trail_check.rs) uygulamanın Resources dizinindeki JS ve varlıkları JavaScriptCore ile açar. [Üretim oyuncusuna](../../src/game_native.rs) programlı giriş verir. 1280 × 800 okunabilir Metal hedefine çizer, her kare GPU’yu bekler. Oyun yüklenirken yeni bir JavaScriptCore örneği açılır. Fiziksel klavye, Finder ve ekranın sunum hızı bu ölçüme dahil değildir. İmzalı uygulama ayrı olarak boş çalışma dizini ve geçici HOME ile açılır.
- **WebGPU.** [Playwright](../../scripts/trail/browser.mjs) normal web dağıtımını yerel HTTP üzerinden ayrı Chrome oturumunda açar. Klavye ve fareyi kullanır. İlk işaretten sonra aynı adresi yeniden yükler. Çalışan oyuncuyu değiştirmeden test sayfasında poz, komut ve duraklama sayaçlarını gözler. 360 × 640 kayıtları pencere boyutunu sınar, dokunmatik cihaz deneyi değildir.
- **Ses.** İki ortam döngüsüne ek olarak yatay harekette yaklaşık her 80 cm’de bir sağ ve sol tahta vuruşu üretilir. Süre değil fizik mesafesi ölçülür. Metal’de CoreAudio çıkışı sessiz ana kanalda çalışır. Ses sayısı bir dinleme testi değildir. Koşu, kemikten ayak teması ve yüzeye göre ses seçimi yok.
- **Sınırlar.** 600 saniye koşulu her platformda yüklemeden sonraki etkin oyun zamanı için geçerlidir. Molalar ve menüler sayılmaz. Sayaçlar kare hızını veya M1 ve UE5 kabulünü ölçmez. İlk yükleme, ölçüm amaçlı yakalama ve yeniden başlatma sürelerini performans ölçümü gibi kullanmayın.

## Kayıt ve hata denetimi

Oyun yalnız sürüm, tamamlanan işaret sayısı ve dil tercihini saklar. Hatalı kayıt korunur. [Metal hata deneyi](metal-quota.png) geçici dosya adını önceden doldurur. [Chrome hata deneyi](web-quota.png) yalnız test sekmesinde tarayıcının kota hatasını canlandırır. İki durumda da eski kayıt iki işarette kalmalıdır. Bozuk JSON ile yürümek mümkündür. Oyuncu açıkça silmeyi seçene kadar oyun bu verinin üzerine yazmaz. Birden çok yuva, hesap ve bulut eşitlemesi yoktur.

| Başlangıç | Yürüyüş | Bitiş |
|---|---|---|
| [Metal menüsü](metal-menu.png) | [Selam](metal-salute.png) | [Nöbet tamam](metal-finish.png) |
| [English](web-english.png) | [Dar pencere](web-narrow.png) | [Silme onayı](web-confirm.png) |
| [Son işaret](web-load.png) | [Dalga](web-wave.png) | [Güneş](web-sun.png) |
| [Bozuk kayıt](metal-protected.png) | [Tanı](diagnostics.json) | [İki paket](packages.json) |

## Tekrarlama

```sh
npm run test:trail -- --quick
npm run test:trail
```

Uzun deney sırasında başka ağır test çalıştırma. Komutun yazdığı geçici dizindeki kareleri ve raporları incele. Kabul için yalnız incelenmiş tam koşunun `proof` klasörünü kullan.

```sh
node scripts/trail/report.mjs --reviewed /path/to/proof
npm run check
```

[Tahta ve levha üretimi](../../scripts/trail/props.mjs) · [Başlangıç yerleşimi ve adım sesi](../../scripts/trail/assets.mjs) · [Varlık izinleri](../../scripts/trail/NOTICE.md)
