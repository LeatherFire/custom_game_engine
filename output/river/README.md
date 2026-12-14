# Orman Nehri · W03

15 Aralık 2026 · [Teknik seçim](../../roadmap/RIVER.md) · [Uygulama](../../ARCHITECTURE.md#orman-nehri) · [Sahne](../../game/river.ts)

[11 saniyelik nehir turu](river.mp4) · [Editör](editor.jpg) · [Yukarıdan akış](top.png) · [Eğim](slope.png) · [Islak kıyı](bank.png) · [Su hizası, WebGPU](low-webgpu.png)

![Çamların arasında eğimden düzlüğe inen nehir](river.png)

Mac’te ya da tarayıcıda **N** ile açın. Rüzgârı **W** ile kapattığınızda akıntı sürer. Videoda ilk beş saniyede kamera düz sudan eğime geçer. Sonraki iki çekim kayaların etrafından geçen köpüğü üstten ve su hizasından gösterir. Motor her saniye için 60 adım çizdi. Kayıt her iki kareden birini içeriyor. Dosyanın 30 FPS olması oynatım hızıdır.

Kayıttaki 330 kareyi 480 × 270 çözünürlükte FFmpeg `signalstats` ile taradık. Ardışık karelerin ortalama mutlak parlaklık farkı (YDIF) en çok planlanan iki kamera kesmesinde, sıfırdan sayılan 150. ve 240. karelerde değişti. İlk çekimde ortanca 6,84 ve en yüksek değer 8,22 oldu. Bu kontrol tüm görüntüdeki büyük sıçramalara duyarlıdır. Yansımanın küçük bir bölümündeki değişiklikleri kaçırabilir.

## Sabit kamerada suyun maliyeti

Apple M3 Pro, Metal, 1920 × 1080, Quality, panel kapalı. Mac güç kaynağına bağlıydı. Adaptör gücü, sıcaklık ve arka plan yükü sabitlenmedi. Her kare sonunda GPU beklenir. Sütunlar milisaniye cinsinden. P95, karelerin yüzde 95’inin aşmadığı süreyi gösterir.

| Kamera | Kuru ort. | Sulu ort. | Sulu p95 | Fark | Ayna |
| --- | ---: | ---: | ---: | ---: | --- |
| Açılış | 23,34 | 31,66 | 33,43 | +8,32 | Açık |
| Eğim | 20,29 | 22,74 | 24,01 | +2,44 | Kapalı |
| Tepeden | 18,51 | 20,99 | 22,47 | +2,48 | Kapalı |
| Kıyı | 19,32 | 21,90 | 23,45 | +2,59 | Kapalı |
| Nehir kadraj dışında | 6,79 | 7,70 | 10,13 | +0,92 | Kapalı |
| Eğim, rüzgâr ve dinamik gök kapalı | 15,55 | 17,10 | 19,11 | +1,56 | Kapalı |

[Ham ölçüm](metal.txt) her durumda 32 ısınma ve 32 ölçüm karesi içeriyor. Ayrı sekiz GPU örneğinin her birinde yalnız açılışta ayna çalıştı. Nehir görünmediğinde hem ayna hem yüzey atlandı. Kadraj dışındaki küçük süre farkında ölçüm değişkenliği de var. GPU zaman aralıkları örtüşebilir. Açılışta geometri 8,05 ms, yansıma ışığı 5,88 ms ve yüzey 2,65 ms olarak tahmin edildi. Bunlar toplanamaz. Doğrudan su açık ve kapalı karşılaştırması 8,32 ms.

Rüzgâr ve dinamik gök kapalıyken aynı bölgede 32. ve 64. kareler arasındaki parlaklık farkının standart sapması su açıkken 19,83, kuru yatakta 0,78 çıktı (0–255). Bu kontrol hareketi doğrular. Yön için üstten görüntü ve [akış örnekleri](flow.txt) kullanıldı.

## Kamera turu

[1.440 ham kare](tour.tsv) · Kamera her turda 180 karede bir daire çizer. Her sahne için sıralama A1, B1, B2, A2. Her koşulun iki turu, toplam 360 kare üzerinden özetlendi. Çözünürlük ve Quality ayarları sabit kaldı. Panel ve GPU ölçüm katmanı kapalıydı.

| Sahne ve koşul | Ortalama | P95 | FPS |
| --- | ---: | ---: | ---: |
| Nehir A · su kapalı | 20,12 ms | 24,37 ms | 49,7 |
| Nehir B · su açık | 23,57 ms | 32,00 ms | 42,4 |
| Göl A · önceki oynatıcı 8d1f7cd | 22,14 ms | 25,88 ms | 45,2 |
| Göl B · güncel oynatıcı | 22,31 ms | 25,93 ms | 44,8 |

Nehirde suyun tur ortalamasına etkisi +3,44 ms. Eğim tek başına görünürken ayna çizilmediği için turun bütünü açılıştan ucuz. Göldeki fark +0,17 ms. İki tur bu küçük farkı doğrudan kod değişikliğine bağlamak için yetersiz.

**1080p60 hedefine ulaşılmadı.** Tur ortalamasında 16,67 ms bütçeyi 6,90 ms aşıyoruz. Yalnız suyu kaldırmak da bu sahneyi hedefe getirmiyor. Sonraki performans çalışmasında düzlüğün yansıttığı ağaçlarla ana kameranın ve güneşin bitki maliyetini ayrı ölçmek gerekiyor. Bu sonuçlar M1 ya da tarayıcı FPS ölçümü yerine geçmez.

## Akış ve kıyı

Su 36 metrede 3,6 metre alçalıyor. [Üretici](../../scripts/river-land.mjs) kıyıyı ve 20 sabit kaya kümesini 12,5 cm aralıkla örnekliyor. Kayaların akışı kapattığı 11.124 yüzey köşesinde hız sıfır. Eğimde 15.051 köşede aşağı yöndeki akış 1 m/s üzerinde. Düz bölümde örneklenen ortalama hız 0,28 m/s. Aynı girdilerle yeniden üretimde GLB özeti değişmedi. Zemin dokuları ve kayalar için [CC0 kaynakları](../../assets/nature/LICENSE.md) kullanılıyor.

Hareketli engeller akışı kendiliğinden değiştiremez. İnce çakıllar ayrı engel olarak çözülmüyor. Kıyı ıslaklığı ve köpük birer yaklaşım. Su altında kamera ve aynı sahnede birden fazla su yüzeyi desteklenmiyor.

## Metal ve WebGPU

[37 karelik rota](parity.tsv) açılıştan su hizasına ve eğime ilerler. Aynı yoldan döner ve kıyıya keser. Her iki platform aynı oyun paketini ve modelleri yükledi. [Derleme özetleri](build.txt) kayıtlı. Ortalama mutlak RGB farkı 255 üzerinden 0,03885, kareler arası değişim farkı 0,07440. Kanal farkı 32’yi aşan toplam 21 piksel örneği var. Görüntüler birebir aynı değil. En yüksek tek kanal farkı 51. Eğimde ekran dışında kalan nesnelerin ayrıntıları çevre yansımasına geçerken kaybolabilir.

[Önceki göl sürümüyle karşılaştırma](lake-check.tsv) aynı rotanın 37 karesini platform başına ayrı eşleştirir. Eski kayıt 8d1f7cd sürümündeki göldür. Ortalama RGB farkı Metal’de 0,00019, WebGPU’da 0,00046. 32 seviyeyi aşan örnekler sırasıyla 10 ve 0. Güncel gölün platformlar arası ortalama farkı 0,03124.

## Yeniden üretim

Üretim için Node 25 kullanıldı. GLB depoda hazırdır. Nehir yatağı veya kayalar değiştiyse önce ilk komutu çalıştırın.

```sh
node scripts/river-land.mjs
npm run build
cargo run --locked --release --example river_check -- .tools/river/shots
npm run test:platform -- --scene river
npm run test:platform -- --scene lake --no-build
npm run app
output/Luma.app/Contents/MacOS/Luma --scene river --bench-frames
output/Luma.app/Contents/MacOS/Luma --scene river --no-water --bench-frames
cargo run --locked --release --example lake_clip -- --river | ffmpeg -f rawvideo -pix_fmt rgba -s:v 1920x1080 -framerate 30 -i pipe:0 -an -vcodec libx264 -threads 3 -pix_fmt yuv420p -crf 20 -preset medium -movflags +faststart river.mp4
```
