# Dağ Vadisi kıyısı ve Orman Nehri · A02

[12 saniyelik Metal turu](bank.mp4) · [WebGPU yakın planı](close-webgpu.png) · [Orman Nehri](river-webgpu.png) · [A01 ölçümü](../valley/README.md)

15 Aralık 2026 · Apple M3 Pro · Quality · 1920 × 1080 · **Z** ile Dağ Vadisi

| Önce · A01 | Sonra · A02 |
|---|---|
| [![Kıyı, önce](before-06.png)](before-06.png) | [![Kıyı, sonra](bank.png)](bank.png) |
| [![Yakından, önce](before-36.png)](before-36.png) | [![Yakından, sonra](close.png)](close.png) |

[Metal derinlik testi](depth.txt) 16 kamera konumunda tek parça ve parçalı arazi arasında ana kamera, üç güneş kademesi ve yansıma derinliklerinin eşleştiğini doğruladı.

Aynı Metal çalıştırıcısında [aynı rotanın](valley-route.tsv) 6. ve 36. kareleri. Önceki sahnenin TypeScript paketi [A01 kaydındaki](../valley/build.txt) özetle eşleşti. Göl, aydınlatma, arazi, görüş açısı ve çözünürlük sabit. Çakıl, çalı ve bitki yerleşimleri değişti.

## Ne kadar temas var?

[Gerçek GLB yüzeyiyle denetim](ground.tsv) · [Yerleşim hesabı](../../game/valley-contact.ts) · [Bağımsız ölçüm](../../scripts/check-valley-contact.mjs)

| Ölçüm | A01 | A02 |
|---|---:|---:|
| Çam sayısı | 444 | 444 |
| En az bir taban örneği zeminden yukarıda kalan çam | 183 | 0 |
| Eğimi sınırı aşan çam | 27 | 0 |
| Kaya kümesi ve içindeki bağımsız taşlar | 65 / 260 | 65 / 260 |
| Tüm köşeleri zeminin üstünde / altında kalan taş | 3 / 19 | 0 / 0 |
| Boyunun %10’undan az dikey açıklığı olan taş | 33 | 0 |
| Ot, eğrelti ve çiçek kümeleri | 191 | 295 |
| Dağ çalısı | 0 | 65 |
| Zemini kesen kenar bulunan model parçaları | 1.420 / 1.629 | 2.106 / 2.106 |

- A01’de de çamların gövdeleri yere değiyordu. En kötü örnekte kökün bir noktası topraktan 92,9 cm yukarıdaydı. A02’de her çamın yönü ve ölçeği hesaba katılarak 16 taban noktasının tamamı zemine oturtuldu.
- Önceki örneklerin adet ve ölçekleri korundu. Yerleşim sırasında sığmayan kümelere yön veya yakın konum arandı. Dört taşın her birinde 12 taban örneğinin en az 6’sı zemine giriyor. Yuvarlak kenarlar yerden yükselebiliyor. 3.120 örneğin 266’sı açıkta, en büyük açıklık 58,5 cm. Bir taşın en yüksek köşesi için boyunun en az %20’si kadar açıklık istiyoruz. Dikey açıklık, görünür alanın yüzdesini vermez.
- [Ölçümde](../../scripts/ground-check.mjs) 8.206.767 indeksli köşe konumu incelendi. Gerçek arazi üçgenlerini okuyup her parçanın bir kenarının iki ucunda yükseklik farkının işaret değiştirdiğini doğruladık. Ölçüm bir GLB düğümünü tek parça sayar. Her yaprak, alfa maskesi, rüzgârla bükülme, LOD geçişi ve nesnelerin kendi aralarındaki çakışmalar için garanti vermez.
- [1.380 çakıl](gravel.txt) bu toplamın dışında. Her biri ayrı test edildi. 569’u su düzleminin altında, 105’i su çizgisinde, 706’sı yukarıda. Tek malzeme ve 59.664 üçgen kullandık. [Çalı modeli](shrub.txt) 540 yaprak içeriyor.
- [Orman Nehri’nde](river.txt) akışı etkileyen 20 sabit kümenin 80 taşında da temas bulundu. En sığ tutunma 9,4 cm, en küçük dikey açıklık 9,6 cm. İki küçük taş nominal su seviyesinin altında. Yatak ve akış verisini bellekte yeniden ürettik. 12.700.996 baytın tümü aynı çıktı. Nehirdeki diğer dekoratif taşlar bu denetime dahil değil.

## İki platformda hareket

| Rota | Eşlenmiş kare | Ortalama RGB farkı | Ardışık değişim farkı | 32’yi aşan piksel |
|---|---:|---:|---:|---:|
| [Vadi kıyısı](valley-metrics.tsv) | 37 | 0,033967 | 0,064921 | 116 |
| [Nehir](river-metrics.tsv) | 37 | 0,039343 | 0,075339 | 72 |

Metal ve WebGPU aynı [dosyaları](valley-build.txt) kullandı. Son sütun 37 karedeki toplamdır. Mutlak RGB farkı 0–255 ölçeğindedir. Renkler birebir eşleşmedi. Farkların tek bir nedenini doğrulamadık. [Vadi](valley-route.tsv) kıyıya inip su çizgisini izler. [Nehir](river-route.tsv) ilk kıvrımdaki kayalardan geçer. Video ayrı bir Metal kaydıdır. 60 Hz simülasyondan her ikinci kare alınarak saniyede 30 kare kaydedildi.

## Performans

[Tur özetleri](summary.tsv) · [Ham süreler](timings.tsv) · [GPU aşamaları](stages.tsv) · [Bitkiler](plants.tsv) · [Arazi](terrain.tsv) · [Çalıştırıcı ve paketler](build.txt) · [Tarayıcı](web.tsv)

| Platform | Sürüm | Ortalama | p95 | FPS | 16,67 ms içinde |
|---|---|---:|---:|---:|---:|
| Metal | A01 | 21,20 ms | 26,80 ms | 47,18 | 45 / 360 |
| Metal | A02 | 22,50 ms | 28,61 ms | 44,44 | 7 / 360 |
| WebGPU | A01 | 21,30 ms | 27,30 ms | 46,96 | 42 / 360 |
| WebGPU | A02 | 21,81 ms | 27,00 ms | 45,84 | 17 / 360 |

Her sürümde 32 ısınma karesinden sonra 180 karelik iki tam kamera turu ölçüldü. Sıra A01, A02, A02, A01. Panel kapalıydı. Test her karede GPU’yu bekler. Profil sayaçları başka turlarda açıldı. Süreler aynı gün yeniden ölçülen eski sürüme göre Metal’de 1,30 ms, WebGPU’da 0,52 ms arttı. Ana kameradaki bitki üçgenleri Metal turunda 303,7 milyondan 366,3 milyona çıktı. Arazi çizimi sabit kaldı. Yeni ayrıntıların tümü birlikte ölçüldü. Tek tek etkilerini bu sonuçtan ayıramayız.

İlk hazır kareye kadarki iki açılışın ortalaması [Metal’de](load.tsv) 856 ms’den 974 ms’ye, [WebGPU’da](web-load.tsv) 751 ms’den 727 ms’ye geldi. Tarayıcı testi HTML hazırken başlar. Başlangıç süreleri değişken, özellikle eski Metal sürümünde iki ölçüm 999 ms ve 713 ms çıktı. Metal süreç tepe yerleşik belleği ortalama 349,1 MiB ve 363,5 MiB oldu. Adaptör bağlıydı, pil %73 gösterdi. Arka plan yükü, sıcaklık ve önbellek sabitlenmedi. 60 FPS açık hedef. M1 veya UE5 doğrulaması yapılmadı.

## Tekrarlama

Depo kökünde Node 25 ve [platform testi araçlarını](../../GUIDE.tr.md#doğrulama) kullanın. Önceki sürüm için c0b069d Git kaydı gerekir.

```sh
mkdir -p .tools/a02/base
git archive c0b069d game | tar -xf - -C .tools/a02/base
node scripts/footprint.mjs --check
node scripts/shrub.mjs --check
node scripts/gravel.mjs --check
node scripts/check-valley-contact.mjs .tools/a02/base/game
node scripts/check-river-contact.mjs
npm run build
cargo test --release --locked --lib valley_tiles_preserve_depth -- --ignored --test-threads=1
npm run test:platform -- --scene valley --bank
npm run test:platform -- --scene river --no-build
cargo build --release --locked --bin luma-engine --example lake_clip
node scripts/valley-bench.mjs .tools/a02/bench-valley --contact
target/release/examples/lake_clip --bank | ffmpeg -f rawvideo -pix_fmt rgba -s:v 1920x1080 -framerate 30 -i pipe:0 -an -vcodec libx264 -threads 3 -pix_fmt yuv420p -crf 17 -preset fast -movflags +faststart bank.mp4
```

Önceki kaynak klasörü olmadan güncel vadi ve nehrin tüm temas denetimlerini çalıştırmak için `npm run test:contact` yeterli.
