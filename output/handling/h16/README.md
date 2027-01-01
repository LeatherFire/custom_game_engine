# H16 · Metal’de sürüşün ekrana gelişi

**Regent LX’te kareler arasındaki yol sapması azaldı.** Uzun FPS düşüşünün nedeni hâlâ açık. [H15’te görülen uzun boşluklar](../README.md#iki-veya-üç-metal-yüzeyi) bu dört sürüşte tekrarlanmadı. İki sürümde de 33,33 ms’yi aşan sunum aralığı sıfırdı. Kısa bir turdan sürekli 120 FPS sonucu çıkarılamaz.

## Gerçek pencere

1 Ocak 2027, M3 Pro, Metal, Quality, 1920 × 972 görünüm, üç Metal yüzeyi. Adaptör bağlı, pil %72–75 aralığında. MetalFX kare üretimi, GPU profil paneli ve görüntü okuması kapalı. [Ham zamanlar](h16.gz) · [Hesaplanan değerler](h16.json) · [Denetim](../../../scripts/vehicles/h16.mjs).

| 24 saniyelik sürüş | Gerçek FPS | En yavaş 32 kare, FPS | En uzun aralık | Yol sapması RMS | Yol sapması P95 | Giriş → ekran P95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Regent A | 85,96 | 83,48 | 16,67 ms | 14,58 mm | 32,28 mm | 40,27 ms |
| Regent B | 86,66 | 83,48 | 16,67 ms | 11,19 mm | 19,96 mm | 40,18 ms |
| Pist A | 61,92 | 51,89 | 25,00 ms | 26,56 mm | 67,20 mm | 56,35 ms |
| Pist B | 62,90 | 56,47 | 25,00 ms | 24,61 mm | 63,10 mm | 48,55 ms |

A, `53b9d63` üzerine aynı ölçüm kodu eklenmiş editör. B, H16 ve R12 adayı. Sonradan üst darbenin kabine nüfuzu sınırlandı ve en az 50 ms süren tekil karelerde önceden biriken zaman payının korunması sağlandı. Bu sürüşlerde üst darbe ve 50 ms’lik kare yoktu. Oyun aynı sahnede altı kez gaz verip frenledi. Sonraki dört saniye boyunca araç durdu. Regent 27,96 / 28,12 m, pist 82,37 / 81,59 m yol aldı. Deney yalnız bu düz rota için ölçüldü.

- Başarılı kayıt sırası Regent B, pist A, pist B ve Regent A. Pencere odağını sürüşte veya son fren sırasında kaybeden üç deneme bütünüyle elendi. Geçerli kayıtlardaki ilk bir veya iki düzenleme karesi pencere odaklanmadan önceydi. Düzenleme, stüdyo, park ve son bekleme evreleri karşılaştırmaya girmez.
- Başka işlemlerin GPU sayaçlarında saniye başına Regent A/B için 47,67 / 31,15 ms, pist A/B için 34,44 / 33,29 ms kaydedildi. Isıl durum ve arka plan yükü yalıtılmadı. İlk pist A turunun son kısmında ayrıca yerel proje dosyaları hazırlandı. Küçük FPS farklarının nedeni bu ölçümle ayrıştırılamaz.
- Sunum aralığı Metal’in farklı sunum zamanları arasındaki farktır. Giriş zamanı uygulamanın girdiyi okuduğu andır. Fiziksel tuş gecikmesi ölçülmedi. GPU aralığı bir karenin ilk komut başlangıcıyla son komut bitişini kapsar. Arada boşluk olabilir. Dört kayıtta da eksik GPU ve sunum zamanı yok.
- Yol sapması, ardışık iki gösterimdeki mutlak şasi Z farkı ile ortalama hız × ekranda geçen süre arasındaki farktır. Aynı pedal durumunda, 1 m/s üzerindeki 860 / 870 ve 901 / 908 aralık kullanıldı. İstatistik fren geçişlerini dışlar. FPS hesabı sürüşün tamamını içerir. RMS karelerin ortalamasının karekökü, P95 sıralanmış örneklerin yüzde 95 sınırıdır.
- B’de gerçek güncellemeler arasındaki değişim en fazla 6 ms zaman payıyla yumuşatılır. Gerçek süre ve sunum sayaçları korunur. B’de ölçülen en büyük oyun saati farkları 5,76 ve 3,54 ms. Sunum saatine göre en yüksek sapma Regent’te 16,73 → 8,36 ms, pistte 9,07 → 12,53 ms oldu. Her tekil aralık iyileşmedi.

### Hareketsiz editör

Regent LX’in 105 saniyelik sürekli çizim denemesinde 11.884 kare kaydedildi. Pencere hiç odaklanmadı, hiçbir kare için pozitif Metal sunum zamanı gelmedi. Deney sonunda macOS oturumu kilitliydi. Bu kayıt görünür FPS veya boşluk ölçümü için kullanılamaz. Ölçüm aracı ikiden az farklı sunumda odak ve sunum sayılarını bildirip durur. Kayıt için aşağıdaki Regent komutunda `--long` yerine `--idle 105` kullan ve pencereyi görünür tut.

## Görüntü kontrolü

[Eski çizim](before.png) · [Yeni çizim](after.png) · [Piksel sayımı](quality.json). A ve B’de [drive_quality](../../../examples/drive_quality.rs) aynı 360 adımı bağımsız Rust oyuncusunda çizdi. Damalı zemin, 1280 × 720, değişken adım, gaz, fren ve duruş. Kamera, hız, girdi, ayrıntı seviyesi, GI ve yansıma kaydının SHA-256 özeti ikisinde de `2433449d602cacee9c2b13cad0b1ce3bd9b33c780fa35a288c59eef9e0569415`.

15 tam karede 13.824.000 pikselin 2.086’sı ve 215 yakın kesitte 24.841.100 pikselin 22.843’ü farklı. İki grupta da en büyük kanal farkı 8 bitte **1**. Tam eşitlik testi bu farkları bildirerek 1 ile çıkar. 183, 212 ve 350. kareler görsel olarak da incelendi. Çözünürlük, gölge, yansıma ve aydınlatma ayarları değişmedi. Bu karşılaştırma görüntü kalitesi içindir. Editörün canlı zamanlamasını ve hasarlı bir modelin görünümünü ayrı değerlendir.

[Kontrol deneyi](control.json) için A ikilisi aynı adımlarla tekrar çalıştırıldı. İki A koşusunda aynı oyun kaydına rağmen 15 tam karede 2.607 piksel, 215 yakın kesitte 26.655 piksel değişti. En büyük kanal farkı sırasıyla 2 ve 3 oldu. Tam eşitlik testi bu karşılaştırmada da başarısız. A ile B arasındaki farklar bu tek tekrardakinden küçük. Bu deney tüm sahnelerde bit düzeyinde eşitlik göstermez.

## Tekrarlama

İki temiz çalışma dizininde aynı ölçüm kancalarını kullan. A için `53b9d63` sürümüne bu kaydın `scripts/live/build-metal.mjs`, `src/presentation_probe.rs` ve `src/editor/drive_trace.rs` dosyalarını taşı. `src/main.rs` içinde yalnız `luma_editor_check` için giriş zamanını ve `trace_drive` parametrelerini ekle. Her ikisinde de `node scripts/live/build-metal.mjs --editor` çalıştır. İkilileri ayrı tut. Hazır proje kopyalarında düzenleme yapma. Denemeleri sırayla, her seferinde boş çıktı dizinleriyle çalıştır.

```sh
node scripts/vehicles/h16.mjs --self-test
node scripts/vehicles/h16.mjs --check output/handling/h16
pmset -g batt > "$work/regent-a-power"
node scripts/vehicles/editor-live.mjs "$regent" "$work/regent-a" --binary "$probeA" --drawables 3 --long --activity
# Aynısını regent-b, circuit-a ve circuit-b için ilgili proje ve ikiliyle tekrarla.
node scripts/vehicles/h16.mjs "$work" --save "$work/sonuc"
cargo build --release --locked --features editor,diagnostics,audio-check --example drive_quality
# İki ikiliyi Regent dizininde çalıştır. İlk argüman olarak ayrı çıktı dizinleri ver.
node scripts/vehicles/h16-quality.mjs "$work/before" "$work/after" "$work/quality.json"
# A ikilisini tekrar çalıştırıp ayrı dizine kaydet.
node scripts/vehicles/h16-quality.mjs "$work/before" "$work/repeat-base" "$work/control.json"
```

Sonraki denemede H15’teki uzun sürekli çizimi ve sürüşü güç durumu değişirken ayrı izle. Uzun kareyi yüzey beklemesi, işlemci, GPU ve ekrana ulaşma süreleriyle birlikte kaydet. M1, WebGPU ve eşlenmiş Unreal performansı hakkında çıkarım yapılmadı.
