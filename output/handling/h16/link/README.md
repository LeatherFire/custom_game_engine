# H16-B · CAMetalDisplayLink

**Karar.** Normal editörde mevcut sunum yolu korundu. H16 açık. Altı geçerli sürüşte de 33,33 ms’den uzun sunum aralığı görülmedi. [Önceki](../continuous/README.md) 95,83 ms’lik olayı burada kontrol sürümünde de yeniden üretemedik. İki kare sınırı ilk deneye göre gecikmeyi azalttı. Mevcut yola kıyasla girişten ekrana P95 hâlâ Regent’te 7,14 ms, pistte 8,37 ms daha uzun. En yavaş 32 karenin hızı iki sahnede de mevcut yolla aynı. Tek koşudaki ortalama FPS farkları kalıcı bir kazanç göstermiyor.

## Sürüş sonuçları

| Sürüş | FPS | En yavaş 32 kare, FPS | En uzun aralık, ms | 33,33 ms üzeri | Sıfır zaman | Giriş → GPU ortanca, ms | Giriş → ekran P95, ms | Yol sapması RMS, mm | Diğer GPU işleri, ms/sn |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Regent A | 88,00 | 85,33 | 16,67 | 0 | 0 | 3,94 | 40,18 | 11,29 | 32,45 |
| Regent B1 | 88,14 | 83,48 | 16,67 | 0 | 5 | 25,47 | 65,34 | 12,83 | 56,72 |
| Regent B2 | 88,46 | 85,33 | 16,67 | 0 | 0 | 8,61 | 47,32 | 11,13 | 39,35 |
| Pist A | 62,77 | 56,47 | 25,00 | 0 | 0 | 8,73 | 48,46 | 22,39 | 38,36 |
| Pist B1 | 62,92 | 54,86 | 25,00 | 0 | 0 | 40,14 | 81,81 | 24,15 | 34,62 |
| Pist B2 | 63,98 | 56,47 | 25,00 | 0 | 0 | 14,02 | 56,83 | 22,34 | 30,63 |

A, mevcut yol. B1, CAMetalDisplayLink. B2, aynı bağlantı ve iki kare sınırı. Yol sapması, pedal aynı konumdayken 1 m/s üstündeki araçta ortalama hızla beklenen mesafe ile ekrana ulaşan iki konum arasındaki farktan hesaplanır. Giriş anı, uygulamanın tuşları okuduğu zamandır. Sıfır zaman, Metal’in görüntülenme zamanını sıfır bildirdiği karedir.

Geçerli sıra Regent A, Pist A, Pist B1, Regent B1, Regent B2, Pist B2. Adaptör bağlıydı, pil okumaları %70 düzeyindeydi. Bir Regent B1 ve iki B2 denemesinde odak kayboldu. Bunlardan biri pencere görünmüyorken sonlandırıldı. Hiçbiri geçerli karşılaştırmaya girmedi. Başlangıçtaki odaksız bir veya iki düzenleme karesi tanı kaydında saklandı. Kabul edilen sürüşlerin ve son frenlerin tamamı odaklıydı. Pencere açma, odak kaybı, kapanış ve oyun testleri eşzamanlı ağır işlemlerle birleştirilmedi.

Yüksek gecikmenin önemli kısmı GPU başlamadan önce oluştu. B1’de girişten ilk GPU çalışmasına kadar geçen ortanca süre pistte 40,14 ms, B2’de 14,02 ms, A’da 8,73 ms. Sonraki denemede aynı GPU yükünde önceki uzun boşluğu yeniden üretip her karenin sunum komutunun zamanlanmasını ve sistemin hedef sunum anını gerçek sunumla eşleştirmek gerekiyor.

## MetalFX

1440 × 900 bağımsız Rust oyuncusu. Her sahnede sıra kapalı, açık, açık, kapalı. Satırdaki iki değer aynı ayarın iki denemesidir. Her koşu 150 oyun güncellemesi içerir. Açıkken 148 ara kare üretilir. Adetler ısınma dahil, hızlar ilk 24 oyun güncellemesinden sonra hesaplanır. Oyun adımı hızı simülasyon saniyesi başınadır. [B1 Yörünge](present.json) · [B1 Koru](grove.json) · [B2 Yörünge](limit/present.json) · [B2 Koru](limit/grove.json)

| Yol | Sahne | MetalFX | Gösterilen gerçek | Gösterilen ara | Sıfır zaman | Sunum/sn | Oyun adımı/sn |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| B1 | Yörünge | Kapalı | 145 / 144 | 0 / 0 | 5 / 6 | 109,33 / 116,22 | 109,66 / 118,11 |
| B1 | Yörünge | Açık | 148 / 148 | 147 / 146 | 3 / 4 | 120,00 / 119,52 | 60,00 / 60,00 |
| B1 | Koru | Kapalı | 145 / 145 | 0 / 0 | 5 / 5 | 59,28 / 59,28 | 58,83 / 59,05 |
| B1 | Koru | Açık | 147 / 147 | 0 / 0 | 151 / 151 | 52,58 / 52,39 | 52,44 / 52,26 |
| B2 | Yörünge | Kapalı | 146 / 146 | 0 / 0 | 4 / 4 | 120,00 / 120,00 | 120,00 / 120,00 |
| B2 | Yörünge | Açık | 147 / 148 | 147 / 147 | 4 / 3 | 120,00 / 120,00 | 60,00 / 60,00 |
| B2 | Koru | Kapalı | 147 / 147 | 0 / 0 | 3 / 3 | 59,29 / 59,52 | 59,26 / 59,47 |
| B2 | Koru | Açık | 149 / 147 | 96 / 87 | 53 / 64 | 80,66 / 78,30 | 49,17 / 49,07 |

B1 yolunda Koru’da ara karelerin hiçbiri görünmedi. B2’de 96 ve 87 ara kare ekrana ulaştı. Bu nedenle başarılı üretim veya komut gönderimi tek başına kabul için yeterli olamaz. Görsel artefakt, kamera kesmesi ve yeniden boyutlandırma bu zamanlama deneyinin kapsamı dışındadır.

## Deneyin sınırları

Apple M3 Pro, macOS 26.6, 1 Ocak 2027. [Önceki sekiz sürüş](../continuous/README.md) ayrı karşılaştırmadır. Bu sayfadaki A, `8f6d7c8` ile gelen iyileştirmeleri içeren normal Metal yüzey yolunu, B doğrudan CAMetalDisplayLink yolunu gösterir. İkisinde de görüntü ve oyun komutları aynı wgpu kuyruğuna gider. Yerel wgpu-hal kopyası dışında değişiklik gerekmez. Dağıtılan editör ve oyunlara deney bağlantısı kurulmaz.

**Yüzeyin kaynağı.** A, CAMetalLayer’dan yüzey ister. B, ekran yenilenirken verilen yüzeyi kullanır. [Bağlantı](../../../../scripts/live/display-link.m) tek yuva tutar. Alım anında hedef süresi dolmuş yüzeyi teslim etmez. `preferredFrameLatency` değeri 2, ekran hızı sistem tercihidir. Boyut değişiminde bağlantı yeniden kurulur. Her oturumun sonu, yüzey sayısı ve zaman aşımı denetlenir. `late`, Metal komutunun zamanlanma bildiriminin CPU hedefinden sonra geldiği durumları sayar. Bildirimin kendisi de gecikebildiği için bu sayı ile kaçırılan ekran yenilemeleri bire bir eşlenemez.

B1, CAMetalDisplayLink’in sağladığı yüzeyleri ek sınırlama olmadan işler. B2, aynı üç yüzeyle en fazla iki sunum komutunun GPU’da beklemesine izin verir. Komut tamamlandığında bir sonraki yüzey alınabilir. Boyut uyuşmazlığında bırakılan yüzey kuyruğa eklenmez. Bu kontrol oyun ve kamera zamanını değiştirmez.

**Ölçüm.** Editör Quality, 1920 × 972, üç yüzey, 24 saniye sürüş, altı gaz ve servis freni çevrimi, ardından dört saniye tam duruş. Profil paneli, görüntü kaydı ve MetalFX kapalı. FPS, farklı pozitif Metal sunum zamanlarından hesaplandı. Sıfır, eksik veya mükerrer sunumlar FPS’yi artırmaz. Arka plan GPU sütunu diğer istemcilerin komut sürelerini toplar. Süreler örtüşebilir. Güç, sıcaklık ve dış yük sabitlenmedi.

[Ham zamanlar](h16.gz) · [Hareket, gecikme, yüzey oturumları](h16.json) · [Uzun aralıklar](gaps.json)

## Tekrarla

macOS 14 veya üzeri ve MetalFX için macOS 26 üzerinde destekli donanım kullan. `regent` ve `circuit` için ayrı, değiştirilmemiş proje dizinleri hazırla. Her aşamayı tek başına çalıştır. Aynı editör ikilisini ölçüm sırasında yeniden derleme.

```sh
work="$(mktemp -d)"
node scripts/live/build-metal.mjs --editor
node scripts/live/build-metal.mjs --editor --display-link
for trial in regent-a circuit-a circuit-b regent-b regent-b2 circuit-b2
do
  case "$trial" in
    regent-*) game="$regent" ;;
    circuit-*) game="$circuit" ;;
  esac
  unset LUMA_LINK_IN_FLIGHT
  case "$trial" in
    *-b2) probe=.tools/h16-link/luma-drive; export LUMA_LINK_IN_FLIGHT=2 ;;
    *-a) probe=.tools/h01/luma-drive ;;
    *-b) probe=.tools/h16-link/luma-drive ;;
  esac
  pmset -g batt > "$work/$trial-power"
  node scripts/vehicles/editor-live.mjs "$game" "$work/$trial" \
    --binary "$probe" --drawables 3 --long --activity > "$work/$trial.log" 2>&1 || exit 1
  pmset -g batt >> "$work/$trial-power"
done
node scripts/vehicles/h16.mjs "$work" --display-link --save "$work/result"
node scripts/vehicles/h16-gaps.mjs --save "$work/result"
unset LUMA_LINK_IN_FLIGHT
npm run test:frame-gen -- "$work/result" --display-link
npm run test:frame-gen -- "$work/result" --display-link --grove
LUMA_LINK_IN_FLIGHT=2 npm run test:frame-gen -- "$work/result/limit" --display-link
LUMA_LINK_IN_FLIGHT=2 npm run test:frame-gen -- "$work/result/limit" --display-link --grove
```

Ham çalışma klasörü yerel kalır. Paylaşılacak sonuçta yalnız göreli süreleri, araç ölçümlerini, bağlantı sayaçlarını ve toplu yükü sakla. Odak kaybolan sürüş veya duruşu geçerli sayma.
