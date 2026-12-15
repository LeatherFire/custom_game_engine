# S01 · Turna Göleti sesleri

[Üretici](../../scripts/flight-audio.mjs) Luma için üç özgün sesi sabit tohumlarla sentezler. Haricî kayıt, örnek paketi veya üretim kütüphanesi kullanılmaz. Her dosya 48.000 Hz işaretli PCM16 WAV biçimindedir. Ölçüler dosyanın kendi düzeyini gösterir. Oyunda yön ve uzaklık kanat sesinin iki kanala düşen payını değiştirir.

| Ses | Kanal | Süre | Kanal başına örnek | RMS | Örnek tepesi |
|---|---|---:|---:|---:|---:|
| [Kanatlar](wings.wav) | Mono | 2,00 sn | 96.000 | −23,5 dBFS | −3,43 dBFS |
| [Su](water.wav) | Stereo | 9,75 sn | 468.000 | −37 dBFS | −14,75 dBFS |
| [Rüzgâr](wind.wav) | Stereo | 10,25 sn | 492.000 | −40 dBFS | −23,97 dBFS |

[Turnanın](../animation/README.md) iki dış kanat ucunun ortalama yüksekliği `Flight` klibinde 0,625 ile 0,667 sn arasında en hızlı azalır. Kanat sesinin tepesi 0,656 sn'dedir. Alt dönüş 1,13 sn civarında, daha hafif yukarı vuruş 1,63 sn civarındadır. Her kuş sesini kendi klip zamanından başlatır. Ek faz kayması gerekmez. `Glide` sırasında kanat vuruşları susar.

Suda kısa çalkantılar ve yükselirken sönen kabarcık sesleri, rüzgârda daha uzun esintiler ve ince yaprak hışırtıları duyulur. İki ortam aynı anda başlatılırsa döngü başlangıçları 399,75 saniye sonra tekrar buluşur. Sınırı aşan her ses, kalan bölümü döngünün başına eklenerek tamamlanır. Dosyanın sonunda toplu bir kısma uygulanmaz.

Depo kökünde Node 25 ile `node scripts/flight-audio.mjs` üç dosyayı üretir. `node scripts/flight-audio.mjs --check` bellekte yeniden üretip baytları karşılaştırır. Kanal dengesi, düzeyler, kanat vuruşu ve döngü sınırı da denetlenir. Döngü adımı, son örnekle ilk örnek arasındaki mutlak farkın o kanaldaki ardışık farkların RMS değerine oranıdır. Bu sayısal kontroller işitme testinin yerini tutmaz.
