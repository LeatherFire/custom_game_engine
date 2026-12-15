# B02 · Dağ Vadisi’nde bölgesel yükleme

**15 Aralık 2026** · [B kararı](../../roadmap/WORLD.md) · [Teknik notlar](../../ARCHITECTURE.md#b02--yüzey-ayrıntısını-bölgeye-göre-yükleme) · [Native editör](editor.jpg) · [Dönüş anı](reverse.png)

Kamera dağlara doğru giderken motor yakın yüzeylerin ayrıntısını önceden getirir. Arkada kalan ayrıntıyı kısa bir süre sonra bırakır. İki turda da yakındaki yüzeyler zamanında hazırdı. İlk kare daha erken geldi ve arazi tamponları küçüldü. Çizim çağrıları arttı. Kare hızında güvenilir bir artış gösteremedik.

![Bölgesel yükleme ile vadinin kıyısı](valley.png)

## Ne değişti?

İlk yüklenen taban vadinin **bütün yüksekliklerini** içerir. 524.288 üçgenin konumu sabittir. 64 küçük dosyada özgün doku koordinatları, renkler, normal ve teğetler bulunur. Bu sayede bir dosya geciktiğinde o yerde aynı geometri kalır. Bitkiler ve taşlar vadide ortak modellerini kullanır. Bu çalışma henüz sonsuz arazi veya bölgeye göre nesne oluşturma sağlamıyor.

[Kaynak dosyalar](build.txt) aynı prosedürel GLB’den üretilir. Yeni bir kütüphane, görsel kaynak veya lisans eklenmedi. Geri dönüş için 20.962.368 baytlık GLB korunuyor. Bu yüzden kurulum **12.875.136 bayt büyüdü**. Çalışma sırasında okunan veri ayrı ölçülür.

## Rota ve hazır olma

M3 Pro, 1920 × 1080, Quality, panel ve GPU profili kapalı. Metal ve [Chrome 159 WebGPU](web.tsv) aynı TypeScript paketi ve aynı [kamera konumlarıyla](route.tsv) sırayla çalıştı. Yerel dosya ve yerel HTTP kullanıldı. Mac güç kaynağına bağlıydı. Adaptörün gücü ve arka plan yükü denetlenmedi. M1 ve UE5 bu deneyin dışında.

- [Isınma](warmup.tsv) sırasında ilk kare yalnız tabanı kullanıyor. İki platformda da 0. karede 16 yakın bölgenin tamamı bekliyordu. 8. karede hepsi hazırdı. Arazi için o ana kadar toplam 6,39 MB okundu. Aşağıdaki ilk kare süresi bu sekiz ek kareyi içermiyor.
- 32 ısınma karesinden sonra aynı motorla iki kez 354 kare çizildi. Bir tur yaklaşık 428 m yatay hareket, dört bölgenin birleşiminde 40 kare bekleme, sırtta tek karede geriye bakış ve kıyıya dönüş içeriyor. Simülasyon adımı 1/60 saniye. GPU kuyruğu her adımda beklendi.
- [Bölge geçişleri](entries.tsv) her turda 17 kez gerçekleşti. Her iki platformda da [708 karenin](timing.tsv) tamamında 30 m içindeki bütün bölgeler hazırdı. Sınırda beklerken istek sayısı değişmedi. Aynı anda en fazla altı bekleyen iş görüldü. İki turda her platform 92 bölge yükledi, 76 bölgeyi bıraktı. Her turun sonunda 16 hazır, sıfır bekleyen bölge vardı.
- [Derinlik ve kaynak denetimi](checks.txt) Metal’de 17 karede ana kamera, üç güneş kademesi ve 20.650.923 yansıma derinlik örneğini tam modelle birebir eşledi. İlk kare ve kısmen hazır yüzeyler de buna dahil. Vadi kapanınca 19 hazır bölge sıfıra indi. Nehir aynı taş tamponunu kullandı. Ana sahneye dönünce taş da bırakıldı.

## Okunan veri ve bellek

[Tur özetleri](summary.tsv) · [Bellek](memory.tsv) · [Dosya istekleri](requests.tsv). MB ondalıktır. Baytlar motorun teslim aldığı arazi dosyalarını sayar. Ortak modeller, ağ başlıkları ve önbellek etkisi dahil değildir. GPU sayacı arazi için tutulan köşe ve indis tamponlarının boyutudur. Doku, geçici kopya ve sürücü belleği bu sayaca girmez.

| Ölçüm | Tek GLB | Bölgesel |
|---|---:|---:|
| İlk kareye kadar okunan arazi | 20,96 MB | 4,22 MB |
| Bir turun sonunda toplam | 20,96 MB | 11,52 MB |
| İki turun sonunda toplam | 20,96 MB | 16,66 MB |
| GPU arazi tamponları, en yüksek | 19,98 MB | 16,28 MB |
| GPU arazi tamponları, her tur sonu | 19,98 MB | 13,91 MB |
| Native süreç, en yüksek RSS | 383,68 MB | 339,17 MB |
| Native RSS, 1. ve 2. tur sonları | 179,03 / 180,04 MB | 211,09 / 210,01 MB |
| WASM doğrusal bellek, her tur sonu | 106,23 MB | 78,18 MB |

İki turda arazi dosyalarından %20,5 daha az veri geldi. En yüksek GPU arazi tamponu %18,5 azaldı. Toplam süreç belleği için sonuç karışık. Native’de en yüksek RSS düştü, tur sonu RSS arttı. WASM sayısı yalnız doğrusal belleği gösterir. İki tur uzun süreli sızıntı testi değildir. Boşaltılan bölgeler tekrar ziyaret edilirse yeniden okunur. Daha uzun bir yolculukta birikimli okuma tek GLB boyutunu geçebilir.

## Kare süreleri

İlk kare, motorun ve sahnenin hazırlanmasından ilk çizimin GPU’da tamamlanmasına kadar geçen süredir. Web’de test sayfasının açılışı ve rota indirme, Metal’de süreç başlatma hariçtir. İlk kare her modda bir kez ölçüldü. Dosya önbelleği boşaltılmadı. Süreler doğrudan platform sıralaması için kullanılmamalı. Diğer sütunlar 708 karenin birleşik sonuçlarıdır. FPS ortalama süreden hesaplanır. PNG kaydı ayrı koşularda yapıldı.

| Platform ve yükleme | İlk kare ms | Ort. ms | p95 ms | p99 ms | En uzun ms | FPS |
|---|---:|---:|---:|---:|---:|---:|
| Metal · GLB | 1.102 | 27,19 | 34,54 | 36,20 | 38,14 | 36,8 |
| Metal · bölgesel | 912 | 27,13 | 34,76 | 36,91 | 37,31 | 36,9 |
| WebGPU · GLB | 1.145 | 26,29 | 33,70 | 35,40 | 37,10 | 38,0 |
| WebGPU · bölgesel | 706 | 26,02 | 33,20 | 34,70 | 37,00 | 38,4 |

Metal’de ortalama farkı 0,07 ms. p95 ile p99 biraz yükseldi. 16,67 ms hedefi iki platformda da açık.

### Önceki sürümle aynı kamera

[İki oyuncu](players.txt) aynı oyun paketiyle panel kapalı 180 karelik standart Metal turuna girdi. Sıra [e95ccbe](orbit1.txt), [B02](orbit2.txt), [B02](orbit3.txt), [e95ccbe](orbit4.txt). Ortalama süreler 21,45 · 21,39 · 21,53 · 21,42 ms idi. B02 iki denemede 46,8 ve 46,5 FPS verdi. Standart turda dağlara çıkan uzun rotaya göre kareler daha hızlı çiziliyor. Kameraya gönderilen toplam 34.590.720 arazi üçgeni aynı kaldı. Ayrı bölge tamponlarına geçişler yüzünden çağrı sayısı 2.113’ten 5.946’ya çıktı.

## Görüntü ve arıza deneyi

[Özgün model](metal-full.png) · [Bölgesel yükleme](valley.png) · [WebGPU dönüşü](web-reverse.png) · [Gecikme sırasında kıyı](web-fault.png) · [Çekim sayaçları](captures.tsv)

[Kare başına farklar](comparisons.tsv) her çift için 11 adet 1920 × 1080 görüntünün 8 bit RGB kanal değerlerinden hesaplandı. MAE bütün kanal farklarının mutlak ortalaması, tepe ise tek kanaldaki en büyük fark. `gt3`, `gt10`, `gt32` eşiklerin aşıldığı piksel sayılarını gösterir.

| Karşılaştırma | En yüksek kare MAE / 255 | Tepe / 255 |
|---|---:|---:|
| Metal · tek GLB ve bölgesel | 0,00209 | 13 |
| WebGPU · tek GLB ve bölgesel | 0,00395 | 42 |
| WebGPU · tek GLB ve gecikme | 0,00237 | 13 |
| Metal ve WebGPU · bölgesel | 0,03026 | 42 |

WebGPU’da 17. karede 45 pikselde 10’dan büyük fark vardı. Bunların birinde fark 32’yi aştı. Bu karşılaştırma küçük yerel farkları dışlamaz. Görüntü örnekleri tüm ara kareler için garanti vermez.

[Arıza turunda](fault.tsv) ilk bölge isteği boş döndü. Diğer yanıtlar en az 12 simülasyon karesi geciktirildi. **68/354 karede** yakın ayrıntının bir kısmı yetişmedi. Kamera hazır taban üzerinde devam etti. Bölge 51 ilk kez 0. adımda başarısız oldu, 281. adımda yeniden istendi ve 293. adımda geldi. Tur sonundaki 16 yakın bölge hazırdı. Bu sayılar gerçek bir internet bağlantısı ölçümü değildir.

[Web oyuncusu](player.txt) ayrıca gerçek oyun sayfasıyla sınandı. İlk açılışta bir taban ve 16 ayrı bölge okundu. Deney sunucusu bozuk taban gönderince oyun tek GLB’yi istedi. Akış kapalıyken de yalnız GLB geldi. Üç durumda da sahne açıldı.

### İlk denemeden ne öğrendik?

[İlk Metal görüntüsünde](trial-metal.png) uzak yamaçların ışığı kayboldu. [İlk karşılaştırmada](trial-images.tsv) ilk karenin ortalama hatası 7,26449 / 255 idi. Metal’de `Snorm16x4` ile okunan yön bileşenlerinin sırası sorun çıkardı. İki platformu da `Float16x4` biçimine geçirdik. Deneye aynı platformdaki kare çiftleri için 0,12 / 255 ortalama hata sınırı eklendi.

[İlk yükleme politikası](trial.tsv) iki turda 130 bölge okuması yaptı ve 21,80 MB ile tam modelin boyutunu geçti. 30 metrelik yakın alanı koruduk. Önden yüklenen alanı daralttık. Kameranın 46 m çevresini ve gitmesi beklenen noktanın 36 m çevresini kullanıyoruz. Aynı rotada 92 bölge okuması yeterli oldu.

## Tekrarlama

Mac’te depo kökünden Node 25, Metal, Chrome ve projenin WASM araçlarıyla çalıştırın. Çıktı dizinleri yeni olmalı. Diğer performans ölçümlerini aynı anda çalıştırmayın.

```sh
npm test
npm run test:contact
node scripts/valley-stream.mjs --check
cargo test --locked --release --lib streaming_keeps_camera_sun_mirror_and_releases_pages -- --ignored --nocapture --test-threads=1
node scripts/check-stream.mjs .tools/b02/route-$(date +%s)
node scripts/check-stream-player.mjs .tools/b02/player-$(date +%s)
cargo run --release --locked -- --scene valley --bench-frames
cargo run --release --locked -- --scene valley --no-stream --bench-frames
```

[Ölçüm betiği](../../scripts/check-stream.mjs) · [Metal örneği](../../examples/stream_check.rs) · [Web oyuncusu deneyi](../../scripts/check-stream-player.mjs) · [Üretim doğrulaması](../../scripts/stream.test.mjs)
