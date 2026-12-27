# L09 · Nokta ve spot ışıklarında gölge

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Metal ve Chrome 159 WebGPU · [B ve P1 kararı](../../roadmap/INTERIORS.md) · [Teknik ayrıntılar](../../ARCHITECTURE.md#l09-b--seçili-lambalarda-gölge)

**Plak Odası’nda koltuğun altına ve pikabın ayaklarına bakın.** Aynı kamerada aynı 18 ışığın altısında gölgeyi açtık. [Çevrimdışı karşılaştırmayı](index.html) çalıştırmak için depoyu Git LFS ile indirin ve bu klasördeki `index.html` dosyasını açın. Çizgiyi sürükleyin veya ok tuşlarını kullanın. TR ve EN seçenekleri var.

| Gölge kapalı | Gölge açık |
| --- | --- |
| ![Metal, koltuk ve sehpalar](rooms/metal-listening-plain.png) | ![Metal, koltuğun gölgesi halıda](rooms/metal-listening-on.png) |
| [WebGPU · Oda](rooms/web-listening-plain.png) | [WebGPU · Oda](rooms/web-listening-on.png) |
| ![WebGPU, pikap](rooms/web-listening-detail-plain.png) | ![WebGPU, pikap ayaklarının gölgesi](rooms/web-listening-detail-on.png) |
| [Metal · Yakın plan](rooms/metal-listening-detail-plain.png) | [Metal · Yakın plan](rooms/metal-listening-detail-on.png) |

[Editördeki ışık filtresiyle](../studio/outliner/README.md) altı gölgeli ışığı bir arada bulabilir, atlas dolduğunda yer bekleyen bir lambanın nasıl etkinleştiğini görebilirsin.

## Kendi sahnende dene

```sh
npm run editor -- --scene listening
```

**Sahne ağacı → Nokta ışık #L14 → Ayrıntılar → Işık → Gölge üret** ile abajurun altındaki kaynağı kapatıp aç. Lambayı hareket ettir ve **Bu kare** satırını izle. **Atlas** toplam kullanımı gösterir. Masa lambasını veya masayı taşı, ardından geri al. Editör düzenlemesi oyun dosyasına yazılmaz.

| [Türkçe · 6 yüz saklandı](rooms/shadow-point-tr.png) | [English · 1 face reused](rooms/shadow-spot-en.png) |
| --- | --- |
| ![Nokta #L14](rooms/shadow-point-tr.png) | ![Spot #L02](rooms/shadow-spot-en.png) |

- [TypeScript](../../ts/engine.ts) ile `scene.pointLight({ position: [0, 2, 1], shadow: true })` veya `scene.spotLight({ position: [0, 3, 1], target: [0, 0, 0], shadow: true })` kullan. `lamp.set({ shadow: false })` gölgeyi kapatır. Tek başına renk değişikliği ayarı korur.
- [Rust](../../scripts/diagnostics/shadows.rs) ile `s.spawn_light(Light::point().at([0., 2., 1.]).shadow(true))` kullan. `set_light` bütün ışığı yeniler. Zincirin sonunda gölge ayarını yeniden belirt. Eski ışık tanımları ve kayıtları varsayılan olarak gölgesizdir.
- [AI02 ve MCP](../../roadmap/DIAGNOSTICS.md#l09--gölge-kapasitesi) için `shadow` istek, `shadowFaces` ayrılan yüz, `shadowFacesUpdated` o karede yenilenen yüz sayısıdır. Atlas doluysa istek saklanır. Aracı oyun paketine eklemek gerekmez.

## Aynı ışıkların etkisi

[I01](../interiors/README.md) ilk oda kaydıdır. Sonrasında abajurun yan ve alt ışığı ayrıldı, tavan kaynakları metal gövdelerin dışına taşındı, şiddet ve renk ayarlandı. Bu nedenle **I01 ile L09 farkını gölge ölçümü olarak kullanmadık.** Yeni düzende altı nokta ve on iki spot var. Güneş şiddeti sıfır. Nokta #14 ve #17 ile spot #2, #8, #16 ve #18 gölge üretiyor. [Aynı kurulum paketinin](rooms/route.tsv) altı işleminde yalnız gölge seçimi değişiyor. Konum, menzil, açı, renk, şiddet, kamera ve zaman sabit. [İki açı ve nesneler](rooms/inventory.json)

Metal ve WebGPU arasında sekiz eş karede en yüksek ortalama mutlak RGB farkı **0,0691 / 255**. Hiçbirinde bir kanaldaki fark 32’yi aşmadı. Geniş açıda gölgeyi açmak Metal’de ortalama kanal değerini 52,86’dan 47,94’e düşürdü. Pikapta 40,24’ten 37,55’e düştü. En az bir kanalı 32’den fazla değişen piksel oranı Metal’de sırasıyla %3,85 ve %2,62. Fark hem aydınlatılan yüzeyi hem de mevcut yansıma ve dolaylı ışık yollarına yansıyan sonucu içerir. [Ayrıntılı sonuçlar ve SHA-256](rooms/results.json)

İlk tarayıcı denemesinde model keşfi bittikten sonra sahne yeniden kurulurken gölge tekrar açıldı. Fark 4,91’e çıktı. Bu denemeyi geçersiz saydık. [Tarayıcı deneyi](../../scripts/interiors/browser.mjs) her kurulum paketini ve son kurulumu kontrol ediyor. İki platformda da 32. kare çekildi.

### Tam kalite ve süre

Quality, 1920 × 1080, ölçüm paneli kapalı. Kare başına simülasyon adımı 1/60 saniye. Her çekimden sonra 120 karede CPU’daki adım başlangıcı ile GPU kuyruğunun bitişi arasındaki süreyi ölçtük. Sıra her iki açıda kapalı, açık, açık, kapalı. Tabloda **ortanca / p95** milisaniye cinsinden. [960 Metal örneği](rooms/metal.tsv) · [960 WebGPU örneği](rooms/web.tsv)

| Hedef ve açı | Kapalı 1 | Açık 1 | Açık 2 | Kapalı 2 |
| --- | ---: | ---: | ---: | ---: |
| Metal · Oda | 15,96 / 38,03 | 23,33 / 60,71 | 15,79 / 24,48 | 15,83 / 20,99 |
| Metal · Pikap | 13,68 / 20,51 | 15,93 / 39,31 | 16,15 / 56,58 | 15,92 / 56,34 |
| WebGPU · Oda | 19,25 / 62,80 | 14,40 / 19,80 | 15,50 / 18,00 | 16,30 / 60,30 |
| WebGPU · Pikap | 13,50 / 46,00 | 13,30 / 39,40 | 13,30 / 44,80 | 12,25 / 13,30 |

Adaptör bağlıydı. Blender aynı makinede çalışıyordu. Aynı ayarı tekrar ölçmek bile ortancayı 7,54 ms değiştirdi. Bu veriden kararlı bir ek maliyet, canlı FPS veya hız kazancı çıkaramıyoruz. İlk ayırma ve derleme, ekran sunumu ve hareketli lambaların sürekli yükü bu tabloya dahil değil. Gölge yüzlerini saklamak derinlik çizimini azaltıyor. Aydınlatma aşamasında görünürlük örneklemesi devam ediyor. M1 ve eşlenmiş UE5 karşılaştırmaları ertelendi.

[İkinci tur](rooms/repeat/results.json) aynı rotada ve aynı kamera ayarlarında tekrarlandı. [Metal](rooms/repeat/metal.tsv) geniş açı ortancaları sırasıyla 16,00, 24,02, 16,03 ve 22,93 ms. [WebGPU](rooms/repeat/web.tsv) aynı sırada 14,30, 18,10, 18,10 ve 14,10 ms verdi. Tarayıcıda bu turda fark yaklaşık 4 ms. İlk turdaki fark ters yöndeydi. Blender yükü tekrar yükseldi. İki turda da en yüksek ortalama platform farkı 0,0691 / 255 kaldı. İkinci turun ölçümleri ve dosya özetleri tutuldu. Yukarıdaki görüntüler ilk turdan.

### Eski sahnelerde ne değişti?

[Gün ışığı karşılaştırması](daylight.json) yerel ışık istemeyen iki kamerayı I01 arşivinin 32. karesiyle karşılaştırır. Her iki hedefte ve iki açıda en büyük kanal farkı 3/255. Metal’de geniş açı ve yakın plan ortancaları sırasıyla 17,42 → 16,43 ms ve 15,02 → 16,20 ms. WebGPU’da 24,55 → 23,75 ms ve 12,70 → 12,60 ms. Önceki koşudaki arka plan yükü de sabit değildi. Yalnız eski görüntüler, özetler ve yeni dosya kimlikleri arşivde. Yeni ölçümü `npm run test:interiors` ile aldıktan sonra `node scripts/interiors/daylight.mjs <deneme>/review` ile piksel karşılaştırmasını tekrarla.

[Standart dört sahnede](platform.tsv) küp ve küre, fener, orman ve cam atölyesi için 37’şer Metal ve Chrome karesi incelendi. Kamerayı ilerletme, geri alma, durdurma ve kesme dahil. Ortalama platform farkı sırasıyla 0,0211, 0,0175, 0,0758 ve 0,0414 / 255. Hareket ve tekil piksellerde fark kalıyor. `npm run test:platform` tam çözünürlükte görüntüleri yerel klasöre yazar.

## Gölge doğru yerde mi?

[TypeScript deneyi](../../scripts/diagnostics/verify-shadows.mjs) boş bir projede mavi bir kutuyu ışıkla duvar arasına koyuyor. Her sahne için 32. karede AI02 kaydını ve MCP yanıtını okuyor. [26 durum × iki hedef](cases/cases.json). Merkez ölçümü duvardaki 18 × 18 pikselin ortalama RGB değeridir. Dört çevre alanı, kameranın veya bütün ışığın yanlışlıkla kapanmasını yakalar.

| Deney | Metal | WebGPU | Gözlem |
| --- | --- | --- | --- |
| Nokta gölgesiz | [Kare](cases/metal-plain.png) | [Kare](cases/web-plain.png) | 164,850 ve 164,844 |
| Altı yüz | [+X](cases/metal-px.png) [−X](cases/metal-nx.png) [+Y](cases/metal-py.png) [−Y](cases/metal-ny.png) [+Z](cases/metal-pz.png) [−Z](cases/metal-nz.png) | [+X](cases/web-px.png) [−X](cases/web-nx.png) [+Y](cases/web-py.png) [−Y](cases/web-ny.png) [+Z](cases/web-pz.png) [−Z](cases/web-nz.png) | Altısında da merkezde en yüksek değer sıfır |
| İki yüzün birleşimi | [Kapalı](cases/metal-seam-plain.png) · [Açık](cases/metal-seam.png) | [Kapalı](cases/web-seam-plain.png) · [Açık](cases/web-seam.png) | 128,28 ve 128,30’dan sıfıra |
| Spot | [Kapalı](cases/metal-spot-plain.png) · [Açık](cases/metal-spot.png) | [Kapalı](cases/web-spot-plain.png) · [Açık](cases/web-spot.png) | 209,35 ve 209,34’ten sıfıra |
| Engeli son karede taşı ve kaldır | [Taşı](cases/metal-partial.png) · [Kaldır](cases/metal-erase.png) | [Taşı](cases/web-partial.png) · [Kaldır](cases/web-erase.png) | Yalnız 1/6 yüz yenilendi. Kaldırınca merkez 182,55 ve 182,53 |
| Son karede ışığı taşı veya koni açısını değiştir | [Nokta](cases/metal-animate.png) · [Spot](cases/metal-cone.png) | [Nokta](cases/web-animate.png) · [Spot](cases/web-cone.png) | 6/6 veya 1/1 yenilendi |
| Renk ve şiddeti değiştir | [Kare](cases/metal-relight.png) | [Kare](cases/web-relight.png) | 0/6 yenilendi |

[Rust oyununda](rust/rust.json) aynı ışık kimliği X = 100000,0005 m konumunda önce gölgesiz, sonra gölgeli nokta ve gölgeli spot olarak çalıştı. D ve A oyun girişleriyle geçiş yapıldı. Nokta ve spotta merkez her iki platformda sıfırdı. Spotun çevresi daha karanlık kaldı.

| [Metal · Gölgesiz](rust/rust-metal-plain.png) | [Metal · Nokta](rust/rust-metal-point.png) | [Metal · Spot](rust/rust-metal-spot.png) |
| --- | --- | --- |
| ![WebGPU, eski ayar](rust/rust-web-plain.png) | ![WebGPU, nokta](rust/rust-web-point.png) | ![WebGPU, spot](rust/rust-web-spot.png) |

### Kapasite ve yenileme

- 64 etkin kaynak içinde küçük kimliğe öncelik verilir. [67 kaynak](cases/metal-pressure.png) denemesinde #65–67 ışık sınırının dışında kaldı. #3 ve #8 yanmaya devam etti fakat atlas doluydu. #2 kaldırılınca #3 altı yüz aldı. #8 ve #65 gölgesiz kaldı. AI02 her iki durumda `LOCAL_LIGHT_LIMIT` ile `LOCAL_SHADOW_LIMIT` kimliklerini ayrı bildirdi.
- [Metal derinlik deneyi](../../src/renderer/shadow_test/local.rs) öncesi ve sonrasında üç güneş ile bir kapanma katmanı bayt bayt aynıydı. Noktanın altı yüzünde 2.116’şar, spotta 10.404 derinlik örneği doldu. Kutu hareketi ve silme sonrasında aynı yüzleri sıfırdan ürettik. Tüm katmanın baytları kısmi güncellemeyle eşleşti.
- 100 km’de animasyonlu turna 30.251, rüzgârlı eğrelti 42.718 derinlik örneğini değiştirdi. Maske açıkken 38.387, yaprak dikdörtgenlerini opak sayınca 55.402 örnek doldu. Bu ham derinlik deneyi yalnız Metal’de yapıldı.
- **Sınırlar** 2048² ek derinlik katmanında 16 × 512² yüz, ilk istekte 16 MiB ek kalıcı alan. Bir spot bir, bir nokta altı tam yüz alır. Boş yer kalmazsa ışık yanmaya devam eder. Geniş konide yüz başına ayrıntı düşer. Yarı saydam ve geçirgen malzemeler gölge haritasına yazılmaz. Sanal sayfa, ışık boyuna göre değişen yarı gölge ve renkli geçirgen gölge bu kapsamda yok.

### Filtre kararı

[Ölçüm](filter/edges.json) için 768 × 512 görüntüde aynı 86 sütunda %50 gölge sınırının ikinci farkının kareli ortalama kökünü hesapladık. Düşük değer daha düz kenar anlamına gelir. Genişlik %10 ve %90 geçişleri arasındaki ortalama piksel sayısı. Çizgilenme, kutunun aydınlık yüzünde komşu sütunların ortalama gri değerinin ikinci farkıyla hesaplandı. [Yöntem](../../scripts/diagnostics/shadow-filter.mjs)

| İki yüzün birleşimi | Kenar RMS, px | Genişlik, px | Çizgilenme |
| --- | ---: | ---: | ---: |
| [Metal · Dört karşılaştırma](filter/four-metal-seam.png) | 0,4422 | 3,77 | 0,0738 |
| [Metal · Dokuz ağırlıklı](filter/nine-metal-seam.png) | 0,1586 | 6,16 | 2,7247 |
| [Metal · Eğim düzeltmeli](cases/metal-seam.png) | 0,1556 | 6,14 | 0,0781 |
| [WebGPU · Dört karşılaştırma](filter/four-web-seam.png) | 0,4426 | 3,77 | 0,0715 |
| [WebGPU · Dokuz ağırlıklı](filter/nine-web-seam.png) | 0,1597 | 6,16 | 2,7302 |
| [WebGPU · Eğim düzeltmeli](cases/web-seam.png) | 0,1564 | 6,14 | 0,0771 |

Dört örnekte kenar daha dar ve belirgin biçimde basamaklıydı. Dokuz örnek kenarı düzeltti, eğik yüzeyde çizgilenme oluşturdu. [Alıcı düzlem düzeltmesi](../../src/shaders/local_shadow.wgsl) çizgilenmeyi giderirken daha geniş geçişi korudu. Bu tek test bütün bakış açıları için eşik garantisi vermez.

## Tekrarlama

```sh
npm run test:shadows
npm run test:shadow-room
cargo test --locked --release --lib local_shadow -- --include-ignored --nocapture --test-threads=1
npm run test:lights
npm run test:interiors
npm run test:room
```

Yeni çalıştırmalar ayrı deneme klasörleri üretir. Deneyleri sırayla çalıştır. [Derleme araçlarına](../../GUIDE.tr.md) ek olarak Chrome, Playwright CLI ve FFmpeg kullanılır. Kayıtlı görüntüleri yeniden okuyarak denetlemek için aşağıdaki komutları çalıştır.

```sh
node scripts/diagnostics/verify-shadows.mjs --check --pixels
node scripts/diagnostics/shadow-filter.mjs --check --pixels
node scripts/interiors/report.mjs --check --shadows --pixels
```

[Luma MPL 2.0](../../LICENSE) · [Özgün iç mekânlar](../../assets/interiors/LICENSE.md) · [Bitki kaynakları](../../assets/nature/LICENSE.md) · [Turna](../animation/README.md)
