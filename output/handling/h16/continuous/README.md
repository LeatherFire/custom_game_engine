# H16 · Sürekli sürüş ve görüntü sunumu

**Kapsam.** 1 Ocak 2027, Apple M3 Pro, Metal, Quality, 1920 × 972 editör görünümü, üç yüzey. MetalFX, görüntü okuması ve GPU profil paneli kapalı. Önceki A sürümü `edb5acf`, B sürümü H16 ve R13 değişiklikleri. Aynı iki projede altı gaz ve fren çevrimi, 24 saniye sürüş ve 4 saniye tam duruş kullanıldı. Tablodaki FPS, sürüşün tamamında ekrana ulaşan farklı Metal sunumlarından hesaplanır. Yalnız CPU döngülerinin sayılması veya aynı sunumu iki kere saymak engellenir.

[Ham kayıt](h16.gz) · [Zamanlar, hareket ve gecikme](h16.json) · [33,33 ms üzerindeki aralıklar](gaps.json)

## Sekiz geçerli sürüş

| Proje ve koşu | FPS | En yavaş 32 kare, FPS | En uzun aralık, ms | 33,33 ms üzeri | Girişten ekrana P95, ms | Diğer GPU istemcileri, ms/sn |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Pist A · 1 | 52,30 | 40,85 | 66,67 | 6 | 57,42 | 295,27 |
| Pist A · 2 | 50,46 | 43,15 | 33,33 | 0 | 65,12 | 293,90 |
| Pist B · 1 | 49,45 | 42,67 | 95,83 | 1 | 57,37 | 445,75 |
| Pist B · 2 | 49,01 | 43,15 | 33,33 | 0 | 65,53 | 424,93 |
| Regent A · 1 | 84,70 | 78,37 | 16,67 | 0 | 40,38 | 81,30 |
| Regent A · 2 | 85,60 | 76,80 | 25,00 | 0 | 40,26 | 36,63 |
| Regent B · 1 | 72,33 | 67,37 | 25,00 | 0 | 48,92 | 346,66 |
| Regent B · 2 | 86,32 | 76,80 | 41,67 | 1 | 40,35 | 39,05 |

Sıra ilk turda Pist A, Regent A, Regent B, Pist B, ikinci turda Pist B, Pist A, Regent B, Regent A. Sürüşte ve son frende odak korundu. Odak kaybedilen üç sürüş denemesi dışarıda bırakıldı. Sistem adaptör bildirdi ancak pil %80’den %69’a düştü. Güç, sıcaklık ve diğer GPU işleri kontrol edilemedi. Son sütun diğer istemcilerin komut sürelerini toplar. İşler örtüşebileceği için bu değer bir kullanım yüzdesi vermez.

**H16 açık.** Dört sürüşte 33.334 µs üzerindeki boşluklar 6’dan 2’ye indi ama en uzun aralık 66,67’den 95,83 ms’ye çıktı. Diğer istemcilerin sürelerinin en yakın olduğu ikinci Regent çiftinde 85,60 ve 86,32 FPS ölçüldü. Pistte yüzey beklemesi çıkarılmış girişten gönderime P95 süreleri 9,32 → 8,12 ve 10,63 → 7,04 ms oldu. Ekrana ulaşan FPS iki pist çiftinde de düştü. Bu ölçümler sürekli hızlanmayı veya dış yükün tek başına sorumlu olduğunu göstermiyor.

Sekiz uzun aralığın her birinde ilgili karenin GPU işi, sunumdan aralık süresinin en az %90’ı kadar önce bitmişti. 95,83 ms’lik boşluğun sonunda gösterilen karede bu fark 99,40 ms. 90 ms civarındaki yüzey beklemesi iki kare sonraki istekte görüldü. Yüzey kuyruğuna ve sunum zamanına ayrı bakmak gerekiyor.

## Neler değişti

- Daha önce temizlenmiş ve hâlâ boş olan yansıma yüzleri merkez değişiminde gereksiz yere yeniden çizilmez. İçerik kaybolduğunda veya kayıt geçersizse yüz temizlenir. Tüm yüzlerin aydınlatması geçerliliğini korur.
- Hacimsiz cam HDR kopyasını okur. Arkadan çıkış araması yalnız kalın ve geçirgen yüzeyler için hazırlanır. Bir araç göçtüğünde sağlam çizim grupları tam hasar programına geçmez.
- Aktif pencerenin çizim isteği kaybolursa editör 32 ms sonra isteği yineler. Bu bir FPS sınırı değildir. Beklemede modu korunur. Bu uyanma GPU’yu veya görüntü sunumunu zorlayamaz. İlk eski Regent denemesi park sırasında AppKit beklemesinde kaldı ve ölçüme alınmadı. Tekrar denemede tamamlandı. Bu özel kilitlenmenin kaynağı doğrulanmadı.

## Hareketsiz editör

Regent LX’te **Sürekli çizim** ile 105 saniye istendi. Yeni çalıştırmada 86. saniyede odak kaybolduğu için tam oturum kıyası yapılmadı. İki dosyada da ilk bir saniyeden sonraki kesintisiz ilk dakika ayrıca çıkarıldı. [Ham kayıt](idle.gz) · [Özet](idle.json). Aynı dakikada A/B için 119,72 / 113,45 FPS, en yavaş 32 karede 106,67 / 89,30 FPS, en uzun aralık 33,33 / 25,00 ms. Tam dakika boyunca 30 FPS düzeyine düşüş görülmedi. Editörün varsayılan **Beklemede** davranışında hareketsiz görüntü yeniden sayılmaz.

## Eşlenmiş görüntüler

[Eski kare](before.png) · [Yeni kare](after.png) · [Piksel farkı](quality.json) · [Çizim sayıları](replay.json) · [İki sürüşün adımları](replay.gz). Ayrı Rust deneyi değişken adımla 360 kare çizdi. Kamera, girdi, hız, zaman, ayrıntı seviyesi ve GI dizileri aynı. Yansıma tanısında yalnız geometri çizilen yüzlerin maskesi değişti. Merkez 312 kez oynadı. 308 karede birer boş yüz korundu. Geometri geçişindeki yüz sayısı 1.878’den 1.570’e indi. Geçiş sayısındaki bu fark FPS artışı anlamına gelmez.

15 tam karede 13.824.000 pikselin 1.967’si farklı, en büyük kanal farkı 2/255. 215 kesitte 24.841.100 pikselin 21.768’i farklı, en büyük kanal farkı 1/255. Tam eşitlik denetimi bu yüzden başarısız. Kareler 1280 × 720, canlı zaman ölçümünden ayrı. Çözünürlük, görünür ayrıntı ve ışık bütçeleri korunuyor.

[Kontrol tekrarında](control.json) eski ikiliyi değiştirmeden aynı girdilerle yeniden çalıştırdık. Tam karelerde 1.637, kesitlerde 16.747 piksel farklıydı. En yüksek farklar yine 2/255 ve 1/255. İlk karşılaştırmada değişen piksel sayısı daha yüksek. İncelenen örneklerde görünür ayrıntı kaybı saptanmadı. Bu sonuç bütün sahnelerin bit düzeyinde özdeş kalacağını göstermez.

## Tekrarlama

İki kaynak ağacında [ölçüm ikilisini](../../../../scripts/live/build-metal.mjs) ayrı üret. [Önceki ölçüm](../README.md) ile aynı komutu iki sahnede her sürüm için kullan. Hedef dizinleri `regent-a`, `regent-b`, `circuit-a`, `circuit-b` olarak adlandır. İkinci çiftte her adın sonuna `2` ekle. Güç kaynağını deneyin başında ve sonunda ayrı `-power` dosyasına yaz. İsim, işlem numarası ve kişisel ayarları paylaşma.

```sh
node scripts/vehicles/editor-live.mjs PROJECT NEW_DIR --binary PROBE --long --drawables 3 --activity
node scripts/vehicles/h16.mjs RUNS --save NEW_EVIDENCE
node scripts/vehicles/h16-gaps.mjs --save NEW_EVIDENCE
node scripts/vehicles/h16-idle.mjs NEW_EVIDENCE BEFORE_IDLE AFTER_IDLE
node scripts/vehicles/h16-replay.mjs NEW_EVIDENCE BEFORE AFTER
node scripts/vehicles/h16.mjs --check output/handling/h16/continuous
node scripts/vehicles/h16-gaps.mjs --check output/handling/h16/continuous
node scripts/vehicles/h16-idle.mjs output/handling/h16/continuous
```

Hareketsiz deneyde `--long` yerine `--idle 105` kullan. Piksel karşılaştırmasını her sürümde `drive_quality` ile ayrı çıktı dizinleri oluşturup `node scripts/vehicles/h16-quality.mjs BEFORE AFTER NEW.json` üzerinden tekrarla. Eşitlik çıkış kodu, görsel inceleme ve süre sonuçları birbirinden bağımsızdır.
