# H12 · Boş yansıma alanlarında ışık maliyeti

20 Aralık 2026 · Apple M3 Pro · Metal ve Chrome 159 WebGPU · 1920 × 1080 Quality · [Karar](../../roadmap/V2.md#h12--onaylanan-deney) · [Deney yaması](deney.patch)

**H11 dağıtımda kaldı.** Deneyde boş pikselleri daha erken elemek Çam Geçidi’nde iki platformda da üç eşleşmenin yalnız birinde hız kazandırdı. Chrome’da 30 ms üzeri aralıklar arttı. Bu sonuç 60 FPS hedefini karşılamıyor. H12 açık. M1 ve UE5 karşılaştırmaları ertelendi.

## Canlı sunum

İki sürümü aynı oturumda ölçtük. Tablolarda solda H11 (`base`), sağda H12 deneyi (`new`) var. FPS, tam sunum aralıklarının birleşik ortalamasının tersinden hesaplandı. Yüzdelikler ms cinsinden.

| Çam Geçidi · üç çift | FPS | Ortalama ms | p95 | p99 | En uzun | 30 ms üzeri |
|---|---:|---:|---:|---:|---:|---:|
| Metal | 51,21 → 51,39 | 19,53 → 19,46 | 25,00 → 25,00 | 25,00 → 25,00 | 33,33 → 33,34 | 2 → 2 |
| Chrome | 49,23 → 48,84 | 20,31 → 20,47 | 25,23 → 25,33 | 31,40 → 31,37 | 39,38 → 34,71 | 29 → 42 |

[Her tur](timings.tsv) · [Birleşik sonuç](summary.tsv) · [Bölge geçişleri](transitions.tsv) · [Olaylar](events.tsv) · [Ham kayıt](records.json.gz)

- H11’in 16,67 ms hedefine kalan ortalama farkı Metal’de 2,86 ms, Chrome’da 3,65 ms. H12’nin farkı −0,07 ve +0,16 ms. Turlar arası değişim çok daha büyük. H11 Metal ilk turda 54,84 FPS, son turda 48,43 FPS. [Önceki oturumun](../reflection-cost/README.md) 52,08 ve 50,22 FPS sonuçları tarihli birer ölçüm.
- Metal’de ölçüm penceresindeki gönderimlerde sıfır zamanlı sunum ve eksik geri çağrı görülmedi. Chrome birleştirici sunum saatini veriyor, kare kimliğiyle bire bir eşlenmiyor. `missed` 60 Hz’e göre hesaplanan aralık açığı. Metal 347 → 340, Chrome 426 → 441. Bu sayılardan düşürülen gerçek kare sayısı çıkarılamaz.
- [Rota](../../scripts/live/route.tsv) iki saniye ısınma ve 13,2 saniye oyun. İkinci çiftte sıra ters. Panel, zaman sorgusu ve çekim kapalı. Toplam 12 yürüyüş ve 8 otomobil turu. Adaptör bağlıydı. Pil kabul edilen yürüyüşlerde %75’ten %73’e, otomobil sonunda %71’e indi. Güç, sıcaklık ve arka plan yükü sabitlenemedi.
- Hazırlıkta eksik rota, zaman aşımı ve geçerli ilk sunum alınamayan denemeler oldu. Bir Chrome turunda 10,90 saniyelik sunum boşluğu görüldü ve eş tur tamamlanamadı. Eksik çiftler dışarıda kaldı. [Ölçüm aracı](../../scripts/live/browser.mjs) yalnız kendi geçici Chrome penceresini öne getiriyor. [Oynatma sırasında gizlenme](../../scripts/live/page.mjs) deneyi durduruyor. Tamamlanan seride yavaş turlar dahil üç çiftin hepsi saklandı.

### Otomobil ve avlu duvarı

[Otomobil 105. kare · H11](quality/car-h11.png) · [H12](quality/car-h12.png) · [Turlar](car-timings.tsv) · [Tam rota](car-summary.tsv) · [Bölümler](car-phases.tsv) · [Ham kayıt](car-records.json.gz)

Kontrol için kullanıcı girdileri aynı. Otomobil WASD ile yürümüyor, son bölümde kamera hedef çevresinde dönüyor. **Kamera dönüşün sonunda avlu duvarının arkasına geçiyor.** Sabit adımda iki platformda da 31, 65, 105, 125 ve 140. görüntülerde araç görünüyor. 150 ve sonraki yedi örnek kaporta karşılaştırmasına alınmadı. [Ayrı sonuçlar](quality/car.tsv). Bu sınırlama önceki H11 çekimindeki aynı kamera hareketi için de geçerli.

| Otomobil · iki çift | İlk 10,8 s FPS | Son 2,4 s FPS | Tam rota FPS | Tam rota p95 / p99 ms |
|---|---:|---:|---:|---:|
| Metal | 88,30 → 88,34 | 119,16 → 118,74 | 93,89 → 93,84 | 16,67 / 16,67 → 16,67 / 16,67 |
| Chrome | 93,80 → 92,49 | 115,61 → 118,75 | 97,74 → 97,24 | 16,67 / 16,67 → 16,67 / 16,67 |

Canlı bölme noktası 9,1–12,5 saniyelik dönüşün ortası. Sabit adımda 139. kareyle aynı açı hedefleniyor. Zaman aralıkları duvarı kesin gördüğümüz anı belirlemiyor. Sınırı aşan tek aralık bölüm istatistiği dışında, toplamda içeride. Bu ayrımı karelere baktıktan sonra ekledik. İki platformda da modelin ısınmada yüklendiği ve ölçümde küp geometrisinin tekrar çizilmediği doğrulandı. 265 sabit adımda Metal’de 10 ışık güncellemesi, bir geometri çizimi var. Bu sahne güncelleme maliyetine az duyarlı.

## Ne denedik?

[H11 gölgelendiricisi](../../src/shaders/reflection_capture.wgsl) derinlik sıfırsa pahalı aydınlatmayı zaten atlıyor. Yüzey yenilendiğinde bu kontrolün önünde konum ve düzlem türevleri var. Tamamen boşalan yüz temizleniyor. Boş kalmaya devam eden yüz H11’de zaten atlanabiliyor.

Aynı yüzün güncel ters Z derinliğini hem örnekledik hem [salt okunur derinlik eki](https://www.w3.org/TR/webgpu/#read-only-depth-stencil) olarak bağladık. Tam ekran üçgeninde z=0 olduğundan `Less` yalnız pozitif derinliklerde geçiyor. Renk temizliği, gökyüzü, alfa kesimi, gölge, türevler, aydınlatma, çözünürlük ve filtreler korundu. [Türevler için komşu pikseller](https://www.w3.org/TR/WGSL/#helper-invocation) yine çalışabilir. Donanımın her boş pikselde programı önlediğini varsaymıyoruz.

Deney tüm yerel küplere uygulanır. Sahne adı yalnız ölçüm senaryosunu seçer. Su aynasının ayrı kamerası ve ekran uzayı yansımaları değişmedi. 8 × 8 bloklar tanı için sayıldı. Çizim sırasında ek doku, geri okuma veya bölge listesi kullanılmadı. Yeni bir GPU listesi hazırlamak dolu sahnelerde ek iş getirirdi. Üçüncü taraf kodu ve yeni kütüphane alınmadı.

### Sabit yüzey, yalnız ışık

[Ölçüm satırları](isolated.txt) · [Medyanlar](isolated.tsv) · [Hesaplama](../../scripts/live/coverage.mjs)

Metal’de sahnenin ilk adımı 160 × 90 hedefe çizildi. Yerel küp gerçek boyutta, 6 × 512 × 512. Aynı yüzey verisinden renk ve teğet düzlemi birlikte veya yalnız renk üretildi. Yüzey geometrisi, filtre ve sunum bu ölçümün dışında. İki ısınma çifti, ardından sıra değiştirerek sekiz çift, her gönderimde dört tekrar. Kuyruk başlangıçta boş. Sütunlar tekrar başına medyan ms. Son sütun aynı çift içinde iki sürenin toplamını karşılaştırıyor.

| Sahne ve çıkış | CPU komut kaydı | Gönderim ve tamamlanmayı bekleme | H12 daha kısa |
|---|---:|---:|---:|
| Çam · renk ve düzlem | 0,115 → 0,113 | 3,473 → 3,475 | 4/8 |
| Çam · yalnız renk | 0,228 → 0,231 | 3,511 → 3,496 | 3/8 |
| Otomobil · renk ve düzlem | 0,132 → 0,134 | 2,707 → 2,557 | 5/8 |
| Otomobil · yalnız renk | 0,129 → 0,136 | 3,949 → 3,498 | 6/8 |

Sekiz örnekte oynaklık yüksek. Gönderim ve bekleme saf GPU süresini vermez. İlk küpte renk alfasından ölçülen boş piksel oranı Çam Geçidi’nde %7,11, otomobilde %31,68. Tamamen boş 8 × 8 bloklar sırasıyla 1.095 ve 7.679 / 24.576. Bu oranları tüm yürüyüşe genellemiyoruz. Otomobilde yalıtılmış zamanın kısalması tüm oyunda ölçülebilir hız artışına dönüşmedi.

### GPU ve görüntü

[Dört ayrı GPU turu](passes.tsv) · [Görüntü farkları](quality/images.tsv) · [Sahnelere göre](quality/scenes.tsv) · [Adımlar](quality/steps.tsv) · [Karşılaştırma özeti](quality/summary.tsv) · [Kare imzaları ve girdiler](quality/images.json.gz)

| Çam Geçidi · tüm geçerli GPU kareleri | Geometri ms | Işık ms | Filtre ms |
|---|---:|---:|---:|
| Metal | 5,258 → 5,168 | 7,465 → 7,463 | 0,442 → 0,503 |
| Chrome | 4,898 → 5,102 | 7,086 → 7,125 | 0,403 → 0,342 |

Ölçüm pencereleri örtüşebilir ve önceki işi beklemeyi içerebilir. Süreler toplanamaz. Chrome’da başlangıç dahil 6 ve 3 gönderim için GPU kaydı alınamadı. Eksik kayıtlar ortalamaya sıfır süreyle katılmadı. Sabit yüzey deneyinden canlı bekleme süresini çıkarmak mümkün değil.

[Dönüşün 806. karesi · H11](quality/h11.png) · [H12](quality/h12.png) · [Çizim sayıları](quality/triangles.tsv)

Her sürüm ve platformda aynı oyun paketleriyle 913 yürüyüş ve 265 otomobil adımı çalıştı. Yüz seçimleri ve Metal’deki üçgen sayıları değişmedi. Her platformda 34 yürüyüş ve 13 otomobil karesi seçildi. 94 çift H11 ile H12’yi, 94 çift H12 ile tekrarı karşılaştırıyor. Bunlar sabit adım örnekleri. Tam süreli video denetimi yapılmadı.

| 0–255 ölçeğinde RGB | Metal | Chrome |
|---|---:|---:|
| H11 ile H12, ortalama mutlak fark | 0,000148 | 0,000117 |
| H12 ile tekrarı, ortalama mutlak fark | 0,000266 | 0,000163 |
| H11 ile H12, en büyük kanal farkı | 22 | 20 |
| H12 ile tekrarı, en büyük kanal farkı | 22 | 14 |

Ortalama fark tekrarın altında kaldı. Her iki platformda beşer piksel örneğinde kanal farkı 10’u geçti. Özellikle WebGPU’da tepe farkı tekrardan yüksek. Görüntülerin tamamı bire bir aynı denemez. Aracın göründüğü beş örnekteki en yüksek kanal farkı Metal’de 3, Chrome’da 4.

[Metal doku testleri](metal-tests.txt) aynı G-buffer verisinde HDR renk ve teğet düzlemlerini bayt düzeyinde karşılaştırdı. Tek piksel yeni aydınlatmada kaldı. İki küp yüzü arasına yerleştirilen alfa maskeli eğrelti otunun +X yüzünde 13, +Z yüzünde 15 pikseli vardı. Güneş yönü değişince sayılar korundu ve iki yolun çıktıları eşleşti. Kameranın arkasındaki duvarın açılması, yüzün boşalması ve vadi ayrıntısının sabit kamerada gelmesi de geçti. Bu kontrollerdeki eşitlik tüm son görüntülerin eşit olacağını garanti etmiyor.

### Dağıtıma dönen sürüm

H11 çizicisini geri aldıktan sonra 1080p’de [Dağ Vadisi](quality/valley-platform.tsv) ve [otomobil](quality/car-platform.tsv) için 37’şer adımda Metal ve WebGPU görüntülerini karşılaştırdık. Ortalama RGB farkı sırasıyla 0,020284 ve 0,019793 / 255. Otomobilde bu kez yakın, uzak ve yandan bakan ayrı bir rota kullanıldı. Bunlar iki platformun aynı sürümünü sınar. H12 hızına ilişkin bir sonuç vermez.

## Tekrarlama

Arşivleri üretmeden sınamak için `npm run check`. Yeni ölçüm için ayrı bir çalışma kopyasında [H08 derleme adımlarını](../scroll/README.md) kullan. Bu sürümdeki ölçüm araçlarıyla H11 çizicisini BASE dizinine derle. Deney kopyasında `git apply output/reflection-coverage/deney.patch` çalıştırıp NEW dizinine aynı şekilde derle. İki dizinde de `luma-live`, `distance_check`, `luma.js`, `luma_bg.wasm` bulunsun. Ölçüm WASM’ını dağıtma. Yürüyüş serimiz otomobil ölçüm seçeneği eklenmeden hemen önce çekildi. İki seride aynı çizim yolları ve WASM kullanıldı. Yerel ölçüm oyuncusunun imzası bu yüzden seriler arasında değişebilir.

```sh
cargo test --release --locked --lib renderer::shadow_test::cube -- --ignored --test-threads=1 --nocapture
node scripts/live/paired.mjs BASE NEW WALK
LUMA_LIVE_BUILD=BASE node scripts/live/run.mjs WALK/base metal-gpu web-gpu
LUMA_LIVE_BUILD=NEW node scripts/live/run.mjs WALK/new metal-gpu web-gpu
node scripts/live/scroll.mjs --coverage WALK REPORT
car_run() {
  LUMA_LIVE_SCENE=car LUMA_LIVE_BUILD="$1" node scripts/live/run.mjs "CAR/$2" "$3"
}
car_run BASE base metal-1 && car_run NEW new metal-1
car_run NEW new web-1 && car_run BASE base web-1
car_run BASE base web-2 && car_run NEW new web-2
car_run NEW new metal-2 && car_run BASE base metal-2
node scripts/live/second.mjs CAR REPORT
node scripts/live/crossings.mjs --coverage --capture BASE SHOTS/base
node scripts/live/crossings.mjs --coverage --capture NEW SHOTS/new
node scripts/live/crossings.mjs --coverage --capture NEW SHOTS/repeat
node scripts/live/crossings.mjs --coverage --report SHOTS REPORT/quality
```

Sabit yüzey raporu için ilk iki testin `H12 ` ile başlayan ölçüm satırlarını sırayla `REPORT/isolated.txt` içinde tutup `node scripts/live/coverage.mjs --report REPORT` çalıştır. Ölçüm pencereleri görünür kalmalı ve ağır deneyler sırayla çalışmalı.
