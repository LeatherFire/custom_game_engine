# H01 · Çam Geçidi’nde canlı oynanış

15 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome 159.0.8154.59 · 1920 × 1080 Quality

[Zaman çizelgesini aç](index.html) · [Tur sonuçları](summary.tsv) · [Rota evreleri](phases.tsv) · [Uzun aralıklar](stalls.tsv) · [Doğrulama](checks.tsv)

**Ana sorun çoğu karenin 60 FPS bütçesine sığmaması.** Kameranın döndüğü bir anda 58,33 ms’lik bir aralık da var. İki platformda ilk araştırılacak iş yerel yansımaların her karede yenilenen yüzeyleri. Bu deney oyuncunun görüntüsünü veya hızını değiştirmedi. Hedef için kare başına 16,67 ms gerekiyor.

## Varsayılan görüntü

| Tur | FPS | Ort. ms | p50 | p95 | p99 | En uzun ms | >50 ms | 60 Hz açığı¹ | İlk gönderim / geri bildirim ms² | Tepe RSS MiB³ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Metal 1 | 38,48 | 25,99 | 25,00 | 33,33 | 33,33 | 33,33 | 0 | 283 | 996 / 1264 | 259 |
| Metal 2 | 39,53 | 25,30 | 25,00 | 33,33 | 33,33 | 50,00 | 0 | 270 | 559 / 863 | 314 |
| Metal 3 | 39,28 | 25,46 | 25,00 | 33,33 | 33,33 | 58,33 | 1 | 273 | 478 / 712 | 313 |
| Chrome 1 | 37,32 | 26,79 | 24,92 | 33,14 | 33,44 | 39,34 | 0 | 299 | 657 / 998 | 1215 |
| Chrome 2 | 34,86 | 28,69 | 29,49 | 34,33 | 38,52 | 41,90 | 0 | 331 | 634 / 864 | 1184 |
| Chrome 3 | 37,72 | 26,51 | 24,93 | 33,21 | 33,42 | 37,75 | 0 | 293 | 722 / 1066 | 1131 |

1. FPS, ölçülen aralıkların toplam süresiyle hesaplanır. Yüzdelik için küçükten büyüğe dizilen örneklerde yukarı yuvarlanan sıra kullanılır. 60 Hz açığı, toplam süre × 60 Hz yuvarlandıktan sonra ölçülen aralık sayısı çıkarılarak tahmin edilir. Değişken yenileme hızı ve 8,33 ms adımları mümkün. Fiziksel ekranın kaçırdığı yenileme sayısı bilinmiyor. 50 ms sınırı yuvarlamadan önce uygulanır. Metal 2’de 49,99987 ms ölçüldü.
2. İlk tam sahnenin gönderimi ve ilk pozitif sunum geri bildirimi ayrı. Metal başlangıcı oyuncunun girişinde, Chrome başlangıcı sayfa gezintisinde. Chrome ikinci sütun için hazır işaretinden sonra başlayan ilk tam sunumun geri bildirimini kullanır. İkisinin aynı kare olduğunu garanti edemeyiz. İlk turları soğuk önbellek testi saymayın.
3. Açılış ve ısınma dahil 200 ms’de bir dışarıdan süreç ağacının RSS toplamı alındı. Kısa tepeler kaçabilir. Chrome’a tarayıcı, GPU süreci ve alt süreçler dahil. Paylaşımlı sayfalar birden fazla sayılabilir. GPU kaynaklarının tek başına bellek tüketimi veya iki motor arasındaki bellek farkı bu tablodan çıkarılamaz.

Metal’de ortalamadan yaklaşık 8,6–9,3 ms, Chrome’da 9,8–12,0 ms kısaltmak gerekiyor. p95 için iki platformda da yaklaşık yarıya inmek lazım. Bu tek örnek, gerçek M1 ve UE5 karşılaştırması ertelenmiş durumda.

## Takılma hangi anda oldu?

[Metal 3’te 9,49. saniye](metal-peaks.tsv), kamera turu. #432 görüntüsü 9431,97 ms’de sunuldu. #433 gönderildi, Metal bu kare için sıfır sunum zamanı bildirdi. #434 ancak 9490,30 ms’de sunuldu. Arada 58,33 ms var. #433’te yüzey edinme 21,97 ms, giriş ve oyun kodu 0,023 ms, çizim hazırlığı 2,63 ms. Olay tek turda görüldü. Aynı dönüşün her zaman takıldığını veya o karenin belli bir shader yüzünden sunulmadığını söyleyemeyiz.

[Chrome 2](phases.tsv) genel olarak daha yavaş. 33,4 ms üstünde 32 aralık var. Diğer Chrome turlarında altışar tane var. En uzun aralık basamaklar evresinde 41,90 ms. Zaman etiketleri giriş planına göre verilmiştir. Karakterin temas algılayıcısından gelmez. Kuyruk nedeniyle görünen sahne girdiyi birkaç kare geriden takip edebilir.

## CPU ve GPU

[CPU tablosu](cpu.tsv) kare başına çağrıların duvar saati süresini verir. Metal’de yüzey bekleme 22,55–23,19 ms, giriş ve JavaScriptCore 0,037–0,038 ms, Rust çizim çağrısı 2,55–2,63 ms, sunum çağrısı yaklaşık 0,02 ms. Gönderimden gösterime ortalama 63–65 ms geçiyor. Bu aralıklar örtüşür. Yüzey beklemesi GPU ve sunum kuyruğunu birlikte yansıtır. Chrome’da giriş ve JS 0,019–0,028 ms, WASM tick 1,53–1,87 ms. Tick yüzey alma, fizik, komut oluşturma ve sunumu da içeriyor. Tarayıcı GPU sürecindeki CPU işi ayrıca ölçülmedi.

[Standart ve ayrıntılı GPU kayıtları](gpu.tsv) · [Evre başına GPU](gpu-phases.tsv)

| Ortalama GPU penceresi | Metal · 525 kare | Chrome · 501 kare |
|---|---:|---:|
| Yansıma yüzeylerini çizme | 14,35 ms | 14,95 ms |
| Yerel yansımaları aydınlatma | 9,40 ms | 10,82 ms |
| Dolaylı ışık yüzey kaydı | 7,21 ms | 7,99 ms |
| Ana kamera geometrisi | 6,02 ms | 4,71 ms |
| SSGI + AO + SSR, önceki girdiler hazır olduktan sonra | 3,86 ms | 3,61 ms |
| İlk GPU başlangıcından son bitişe | 30,32 ms | 25,45 ms |

Bu tabloda GPU sayaçları ayrı turlarda çalıştı. Aynı karedeki geçişler, hatta ardışık kareler örtüşebilir. En erken ve en geç zaman damgaları arasındaki süre sunum aralığını aşabilir. **Satırları toplamayın.** Ham pencereler, uygun geçişlerde önceki bağımlılıkların bitimi çıkarılarak yapılan tahminler ve gözlenen etkin kare sayıları ayrı kaydedildi. Ek ayrıntı turu geometri geçişini böler, bu da bellek trafiğini değiştirir. Opak ve maskeli yüzeylerin tahminleri sırasıyla Metal’de 6,06 ve 0,91 ms, Chrome’da 4,30 ve 2,26 ms. Bunlar olası kazançlar değildir.

[Yansıma kaydı](../../src/renderer.rs) ve aydınlatma iki standart profilde de bekleme dahil her ölçülen karede çalıştı. Çizim yolu, geometri değiştiğinde altı küp yüzünü yeniden işler. Hareketli merkezin ve karakterin ne kadarının gerçekten yeniden çizim gerektirdiği henüz ayrıştırılmadı. İlk Chrome denemesinde dört zaman sorgusu kümesi yetersiz kaldı ve 548 denemenin 343’ü atlandı. Yalnız WASM iz kaydında kapasiteyi 16’ya çıkardık. Son iki Chrome profilinin her birinde açılışta üç örnek atlandı. Ölçülen rotada Metal 525/525 ve 511/511, Chrome 501/501 ve 482/482 geçerli GPU örneği verdi. Atlanan kareler sıfır süreli sayılmadı.

## Ayrı tanı deneyi

[Yalnız tanı amaçlı karşılaştırmalar](diagnostic.tsv) ana altı tura dahil edilmedi. Her platformda üç ek çift çalıştırıldı. İlk çiftte Metal tam görüntüyle, Chrome yalnız ekran yansımasıyla başladı. İkinci çiftte sıra tersine çevrildi. Üçüncü çiftte ilk sıra tekrarlandı. Mevcut `--ssr` ve `reflections=ssr` anahtarları kullanıldı. Yerel yansımayı devreden çıkarmak kadraj dışında kalan içeriği değiştirir.

| Platform | Tam görüntü ms | Yerel yansıma kapalı ms | Eşli fark ms |
|---|---|---|---|
| Metal | 25,22 · 25,35 · 25,19 | 18,88 · 19,13 · 18,98 | 6,35 · 6,22 · 6,21 |
| Chrome | 26,82 · 26,52 · 26,53 | 20,39 · 20,66 · 20,55 | 6,44 · 5,86 · 5,98 |

Farklar yuvarlamadan önce hesaplandı. Altı çiftte de tutarlı yön, çizim hattının bu bölümünü incelemeyi destekliyor. Toplam fark bütün yerel yansıma yoluna ve onun etkilediği işlere ait. Tek başına bir geçişin maliyeti veya görüntüyü koruyarak ulaşılacak kazanç bilinmiyor. Bu değişiklikle dahi ortalama 16,67 ms’ye inmedi. [H06 kararında](../../roadmap/V2.md#h06--yerel-yansımalar) ilk aday sabit yüzeylerin tekrar çizimi.

## Yöntem ve yeniden üretim

- İlk altı tur Metal, Chrome, Chrome, Metal, Metal, Chrome sırasıyla tek tek çalıştı. Sonra standart ve ayrıntılı GPU profilleri, en son 12 tanı turu geldi. Adaptör bağlıydı. Pil testler boyunca %72’den %67’ye indi. Kontrol anında düşük güç kipi kapalıydı. Güç sınırı, sıcaklık ve arka plan yükü sabitlenmedi. Chrome’un iz toplama, Metal’in zaman bildirimi ve süreç izlemenin ek maliyetini ayrıca ölçmedik.
- [Çam Geçidi](../character/README.md) açık pencerede panel kapalı oynatıldı. Chrome’da görünür 960 × 540 CSS pikseli ve 2× yoğunlukla 1920 × 1080 tuval, Metal’de 1920 × 1080 fiziksel yüzey kullanıldı. [Zamanlanmış WASD ve fare girdisi](../../scripts/live/route.tsv) normal oyun döngüsüne enjekte edildi. İnsan oynanışı, sabit zaman adımı veya birebir aynı kamera matrisleri varsayılmadı. Temas ve basamak adları planlanan zaman pencereleri. 13,2 saniyelik rotada görüntü kopyası, kare başına zorunlu GPU bekleme veya sabit FPS sınırı eklenmedi.
- Isınma Metal’de ilk yüzey alındığında, Chrome’da tam içerikle ilk gönderimden sonra başlar. En az iki saniye sonra rotaya geçilir. FPS için iki ucu da rota içinde olan 2.993 aralık kullanılır. Komut ve GPU verileri için girişin örneklendiği zaman kullanılır. Başta ve sonda kuyrukta kalan kareler nedeniyle sayılar farklı olabilir. `run.json` içindeki ham sunum sayısı Metal’de tüm çalıştırmayı, Chrome’da rota işaretleri arasını kapsar. Çapraz kıyas için [ortak penceredeki sayılar](checks.tsv) kullanılır.
- [Metal sunum zamanı](https://developer.apple.com/documentation/metal/mtldrawable/presentedtime) ile [Chrome PipelineReporter](https://chromium.googlesource.com/chromium/src/+/main/cc/metrics/compositor_frame_reporter.cc) ayrı kaynaklar. Chrome aynı güncellemeyi iki kez bildirebilir. Zaman damgası aynı olanlar birleştirildi. Kısmi sunum, kayıp iz ve eksik Metal bildirimi ana turlarda görülmedi. Chrome zamanı tahmin içerebilir. Fiziksel ekran taraması veya doğrudan giriş gecikmesi ölçülmedi.
- [Mimari ve lisans](../../ARCHITECTURE.md#h01--canlı-oynanışta-sunum-aralığı) ile [ham zamanlar](records.json.gz) depoda. Yeni ölçüm yapmadan `node scripts/live/report.mjs --check` çalıştırılabilir. Arşiv her tur için kimlik, saat, güç, dosya özetleri, CPU kareleri, süreç ağacı RSS örnekleri ve varsa süzülmüş Chrome geri bildirimleri ile GPU zamanlarını saklar.

Yeni ölçüm için macOS, Chrome, proje araçları ve yerel Cargo önbelleği gerekir. Kullanıcı hesabının tarayıcı profiline dokunulmaz. Ölçüm sırasında oyunun önünde başka pencere açmayın, fare ve klavye kullanmayın. Her çalıştırmada yeni bir kayıt dizini seçin. Paket, rota ve uygulama sürümünü turlar arasında değiştirmeyin.

```sh
npm run build
node scripts/live/build-metal.mjs
cargo build --locked --release --target wasm32-unknown-unknown --lib
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
dir=$(mktemp -d .tools/h01/series.XXXXXX)
node scripts/live/run.mjs "$dir"
node scripts/live/run.mjs "$dir" --pairs
node scripts/live/report.mjs "$dir" "$dir/report" --pairs
```

Son iki komutta `--pairs` tanı deneyine özgüdür. Yalnız varsayılan ölçüm için ikinci çalıştırmayı atlayın, rapor komutundan `--pairs` seçeneğini çıkarın. Raporu ölçümü aldığınız Mac’te üretin. Çevrimdışı görselleştirme için [index.html](index.html) ile üretilen data.js dosyasını yan yana tutun. Kapak görseli önceki U04 Metal kaydından gelir.
