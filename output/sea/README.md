# Ege Koyu · W04

15 Aralık 2026 · [Teknik karar](../../roadmap/SEA.md) · [Çizim ve simülasyon](../../ARCHITECTURE.md#ege-koyu) · [TypeScript sahnesi](../../game/sea.ts)

[13 saniyelik Metal kaydı](sea.mp4) · [Editör](editor.jpg) · [Açılış](sea.png) · [Tepeden](top.png) · [Açık su](open.png) · [Kum hizası](shore.png) · [Yakından WebGPU](shore-webgpu.png)

![Kıyıya ulaşan dalga, kamera turunun 1,6. saniyesi](break.png)

**D** tuşuyla koya geçin. **W** ile rüzgârı kapattığınızda küçük dalgalanmalar yatışır ve açık denizden gelen dalgalar devam eder. Videoda ilk beş saniyede kamera kıyıya yaklaşır. Ardından dört saniye tepeden izler ve son dört saniyede kayalara döner. Kayıt sırasında her saniye için 60 kamera karesi ve 120 kıyı simülasyonu adımı hesaplandı. Her iki kareden biri 1080p dosyaya yazıldı. Videonun 30 FPS oynatım hızı performans ölçümünden bağımsızdır.

## Akıntı, köpük ve ıslak kum

[Yükseklik alanı](bed.txt) 48 × 30 metre ve 92.785 örnekten oluşur. Tabanın üretilmesinde 84 sabit kaya kümesi hesaba katıldı. [GPU testi](solver.txt) aynı sahnede 810 kare boyunca her 15 karede sayısal su durumunu okudu. Kameranın pozlaması bu kontrole etki etmez.

- Kıyının ortasında hem karaya hem denize akış ölçüldü. 715 kum hücresinde su 1,5 cm’yi aştı. Bunların 290’ında tekrar 3 mm veya altına indi. 274’ünde nemin sıfıra inmeden azaldığı da görüldü.
- Seçili deniz tarafında 1,2 m’den yüksek 2.267 kaya hücresi kuru kaldı. Kırılma ve köpük şiddeti ile sıçramalar kaydedildi. Bu test ince çakılların her birine çarpışma garantisi vermez.
- Kamera göğe çevrildiğinde yüzey çizimi durdu. Kıyı hesabı sürdü. Kamera geri döndüğünde yüzey yeniden çizildi. Deniz sahnesinde düz göl aynası çalışmadı.

Aşağıdaki şerit, sabit tepeden bakışta görüntünün orta 12 pikselini her 0,1 saniyede bir yan yana koyuyor. Soldan sağa 11,4 saniye geçiyor. Üst taraf deniz, alt taraf kum. Eğik beyaz izler ilerleyen ve geri çekilen köpüğü gösterir. [Üç konumdaki parlaklık örnekleri](swash.tsv) su derinliğini doğrudan ölçmez.

![Üç dalga dönemi boyunca aynı kıyı şeridi](swash.png)

## Apple M3 Pro · Metal · 1920 × 1080 Quality

Mac güç kaynağına bağlıydı. Adaptör gücü, sıcaklık ve diğer uygulamaların yükü sabitlenmedi. Panel kapalı. Her kare sonunda GPU beklenir. Editör ekranındaki kısa süreli panel değeri farklı bir ölçümdür. P95 karelerin yüzde 95’inin aşmadığı süreyi gösterir.

[Hareketli kamera](tour.tsv) her turda 180 karede bir daire çiziyor. Her satır iki turdan toplam 360 kareyi özetliyor. Sıra her sahne için A1, B1, B2, A2. Deniz için A kuru, B su açık. Nehir için A önceki oynatıcı, B güncel oynatıcı. Aynı makinede aynı kamera ve çözünürlük kullanıldı.

| Koşul | Ortalama | P95 | FPS |
| --- | ---: | ---: | ---: |
| Koy A · kuru | 19,47 ms | 25,18 ms | 51,4 |
| Koy B · su açık | 22,16 ms | 27,90 ms | 45,1 |
| Nehir A · önceki sürüm | 24,22 ms | 33,63 ms | 41,3 |
| Nehir B · güncel sürüm | 24,22 ms | 33,68 ms | 41,3 |

**Koyun tur ortalaması 60 FPS bütçesini 5,49 ms aştı.** Su açık ve kapalı karşılaştırmasındaki ortalama fark 2,68 ms. Kuru sahne de hedefin üzerinde. Su dışındaki geometri, ışık ve bitki maliyetleri ayrıca incelenmeli. M1, UE5 ve tarayıcı FPS’si hakkında bu ölçümden sonuç çıkarılamaz.

[Sabit kamera ölçümü](metal.txt) her koşul için 32 ısınma ve 24 ölçüm karesi içeriyor. Son iki sütun dört ayrı GPU örneğinin tahminidir. Geçişler örtüşebilir. Bütün değerler ms.

| Kamera | Kuru ort. | Sulu ort. | Sulu p95 | Yüzey | Kıyı hesabı |
| --- | ---: | ---: | ---: | ---: | ---: |
| Açılış | 14,51 | 17,79 | 19,20 | 3,33 | 0,13 |
| Kum hizası | 15,65 | 19,06 | 20,67 | 3,42 | 0,20 |
| Açığa doğru | 10,79 | 15,45 | 17,54 | 3,80 | 0,12 |
| Tepeden, rüzgâr ve dinamik gök kapalı | 11,22 | 14,40 | 16,03 | 1,90 | 0,15 |

## Platform ve sürüm karşılaştırması

[37 Metal ve WebGPU kare çifti](parity.tsv) aynı kamera ve [aynı oyun paketini](build.txt) kullanır. RGB kanallarındaki ortalama mutlak fark 255 üzerinden 0,03455. Kareler arası değişimin ortalama farkı 0,06570. En yüksek tek kanal farkı 54. Toplam 12 piksel örneğinde en az bir kanalın farkı 32’yi aştı.

[Önceki nehir kaydıyla](river-check.tsv) aynı rotadaki 37 kare karşılaştırıldı. Ortalama mutlak RGB farkı Metal’de 0,00050 ve WebGPU’da 0,00045. [Göl denetimi](lake.txt) göl görünürken üç geçişi ve görüntü dışındayken bunların durduğunu doğruladı.

## Sınırlar

B seçeneğiyle kıyıdaki suyun her noktada tek yüksekliği var. Kırılan dalga köpük ve damlalarla görünür. Kendi üzerine kapanan dalganın ek yüzeyi C aşamasına kalır. Küçük sıçramalar geri besleme yapmaz. Deniz altı kamerası, hareketli engeller ve açık okyanus kapsam dışı. Ekrandan çıkan bir kayanın yansıması ayrıntı kaybedebilir. Sahne başına tek su yüzeyi desteklenir.

## Yeniden üretim

Node 25 ile ilk komut yalnız taban veya kaya yerleşimi değiştiğinde gerekir. GLB hazır olarak depoda tutulur.

```sh
node scripts/sea-land.mjs
npm run build
cargo test --locked --release --lib sea_preserves_dry_rocks -- --ignored --nocapture --test-threads=1
cargo run --locked --release --example sea_check -- .tools/sea/shots
npm run test:platform -- --scene sea
npm run app
output/Luma.app/Contents/MacOS/Luma --scene sea --bench-frames
output/Luma.app/Contents/MacOS/Luma --scene sea --no-water --bench-frames
cargo run --locked --release --example lake_clip -- --sea | ffmpeg -f rawvideo -pix_fmt rgba -s:v 1920x1080 -framerate 30 -i pipe:0 -an -vcodec libx264 -threads 3 -pix_fmt yuv420p -crf 20 -preset medium -movflags +faststart sea.mp4
```
