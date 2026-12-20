# H12-B · Zemin yansımasında katkısı sıfır olan işlemler

20 Aralık 2026 · Apple M3 Pro · Metal ve Chrome 159 WebGPU · 1920 × 1080 Quality · [Önceki deney](../reflection-coverage/README.md)

**macOS’ta H12-B kabul edildi.** Çam Geçidi’nde Metal iki eşleşmede de hızlandı. Birleşik ortalama 51,01 → 52,52 FPS. Kare başına 0,56 ms kazandık. 60 FPS için gereken 16,67 ms’ye ortalamada hâlâ 2,37 ms var. p95 yaklaşık 25 ms’de kaldı.

**WebGPU’da H11’in örnekleme davranışı korundu.** Deneyde yürüyüş ortalaması 51,86 → 51,24 FPS oldu. İki eşleşme farklı yönlerde sonuç verdi. Aşağıdaki `new` ölçümleri, H12-B’nin her iki platformda da etkin olduğu deney sürümüne ait. Dağıtımda [derleme hedefi](../../src/pipeline.rs) yalnız macOS için yeni yolu açıyor. Tüm hız ölçümleri J05’ten önce alındı.

## Hangi işlem atlanıyor?

[Ortak aydınlatma kodu](../../src/shaders/lighting.wgsl) parlak bir yüzeyin yansımasında gökyüzü ile zemini karıştırır. Zemin katkısı mesafe, pürüzlülük ve bakış açısıyla değişir. H12-B mevcut ağırlıkları hesap sırasının başına taşır.

- `zero` · Zemin ağırlığı tam sıfırsa zemin ışığı, bulut ve 16 gölge örneği atlanır. Örneğin ışının zemine kadar aldığı yol 15 metreye ulaştığında mesafe ağırlığı sıfıra iner.
- `edge` · Zemin hâlâ katkı veriyor ancak yakın gölge haritasının kenarındaki karışım gölgeyi tamamen dışlıyorsa yalnız 16 gölge örneği atlanır. Bu pikseller `zero` sayısına girmez.
- Pozitif gölge katkısında aynı 16 örnek alınır. WebGPU zemin hesabına girince her iki ağırlıktan bağımsız olarak bu 16 örneği almayı sürdürüyor. Çözünürlük, karışım eğrileri, gölge kademeleri ve [yansıma düzlemi için gereken türevler](../../src/shaders/reflection_capture.wgsl) korunuyor. Karar sahne adına veya rotaya bağlı değil.

## İlk karede ne kadar iş atlanabilir?

[Ham sayaçlar](count.txt) · [Piksel sayıları ve süreler](counts.tsv) · [Sayaç yaması](count.patch)

Beş sahnenin yalnız ilk adımını Metal’de aldık. Ana görüntü 1920 × 1080, yerel yansıma küpü yüz başına 512 × 512. Tablo ana görüntü ve o adımda işlenen küp yüzleri için `(zero + edge) × 16` ile hesaplanan potansiyel gölge örneklerini gösteriyor.

| Sahne | Ana görüntü | Yerel küp | Toplam |
|---|---:|---:|---:|
| Çam Geçidi | 485.616 | 529.072 | 1.014.688 |
| Otomobil | 3.270.272 | 847.344 | 4.117.616 |
| Küp ve küre | 2.265.456 | 150.384 | 2.415.840 |
| Orman Gölü | 0 | 0 | 0 |
| Işık galerisi | 2.739.520 | 1.762.496 | 4.502.016 |

`solid` derinliği dolu pikselleri, `floor` bunların içinden zemin yansıması hesabına girenleri sayar. Örneğin Çam Geçidi’nde ana görüntüdeki 2.066.220 dolu pikselin 40.406’sı bu hesaba girdi. 18.759’unda zemin katkısı, 11.592’sinde yalnız gölge etkisi sıfırdı. Göldeki iki geçişte de bu hesaba giren piksel yoktu. Suyun ayrı yansıma kamerası sayaç kapsamında değil.

Bu değerler shader kodundaki örnek çağrılarından türetiliyor. Gerçek bellek erişimi ve süre, komşu piksellerin aynı dalı izleyip izlemediğine, önbelleğe ve sürücünün derlemesine bağlı. Küp de her karede aynı sıklıkta yenilenmiyor. Otomobilde yüksek ilk kare sayısına rağmen canlı fark küçük kaldı.

**Sabit yüzey süreleri.** İlk karenin yüzey tamponlarıyla önce maske okunur. Ardından sayaç kapalıyken başlangıç sürümünün aydınlatması iki kez ısıtılır. Beş gönderimin her birinde aynı iş üç kez tekrarlanır. Tablodaki `encode_ms` komut kaydını, `submit_wait_ms` gönderimden tamamlanmaya kadar geçen süreyi tekrar başına medyan olarak verir. Bekleme dahil bu süreler tek başına GPU kazancı göstermez. Hız kararını canlı sunumdan verdik.

## Canlı sunum

[Birleşik sonuçlar](summary.tsv) · [Ayrı turlar](timings.tsv) · [Ham kayıtlar](records.json.gz) · [Rota](../../scripts/live/route.tsv)

Solda H11 (`base`), sağda H12-B deneyi (`new`). Zamanlar ms cinsinden. Her sahnede ve platformda iki çift çalıştırıldı. İkinci çiftte sürüm sırası ters çevrildi. Her turda iki saniye ısınmanın ardından 13,2 saniyelik rota oynatıldı. FPS, iki tur içindeki tam sunum aralıklarının birleşik ortalamasından hesaplandı. Panel ve GPU zaman sorguları kapalıydı.

| Sahne ve platform | FPS | Ortalama | p95 | p99 | En uzun | 30 ms üzeri |
|---|---:|---:|---:|---:|---:|---:|
| Çam Geçidi · Metal | 51,01 → 52,52 | 19,60 → 19,04 | 25,00 → 25,00 | 25,00 → 25,00 | 33,33 → 33,33 | 3 → 1 |
| Çam Geçidi · Chrome | 51,86 → 51,24 | 19,28 → 19,52 | 25,00 → 25,00 | 26,34 → 26,78 | 33,33 → 33,41 | 7 → 7 |
| Otomobil · Metal | 92,56 → 92,94 | 10,80 → 10,76 | 16,67 → 16,67 | 16,67 → 16,67 | 16,67 → 25,00 | 0 → 0 |
| Otomobil · Chrome | 92,32 → 92,52 | 10,83 → 10,81 | 16,67 → 16,67 | 16,67 → 16,67 | 25,00 → 33,33 | 0 → 1 |

- **Yürüyüş.** Metal’de çiftler 52,41 → 54,39 ve 49,61 → 50,66 FPS. Chrome’da 51,73 → 51,94 ve 52,00 → 50,53 FPS. İlk Chrome denemesinde hazır kareye ait sunum geri bildirimi eksikti. [Pencere kontrolü](../../scripts/live/window.mjs) bu denemeyi reddetti. Yeniden alınan tam çift arşive girdi.
- **Otomobil.** [Önceki deneyde](../reflection-coverage/README.md#otomobil-ve-avlu-duvarı) görüldüğü gibi son bölümde avlu duvarı görüşü kapatabiliyor. Dönüşün ortasına kadarki ilk 10,8 saniyede Metal 86,73 → 87,14, Chrome 86,47 → 87,18 FPS. Metal tam turda iki kez küçük artış gösterse de en uzun aralık 25 ms’ye yükseldi. Hız artışı her aralığın kısaldığı anlamına gelmiyor.
- **Sınırlar.** Adaptör bağlıyken pil %69’dan %66’ya indi. Güç, sıcaklık ve arka plan yükü sabitlenemedi. Chrome birleştiricisinin geri bildirimi ekranda fiziksel gösterimi doğrulamıyor. İki çift üzerinden farklı aygıtlara, M1’e veya başka oyunlara hız garantisi verilemez.

## Görüntü, hareket ve geometri

[H11 orman](quality/h11.png) · [H12-B orman](quality/h12b.png) · [H11 otomobil](quality/car-h11.png) · [H12-B otomobil](quality/car-h12b.png)

Her hedefte 913 yürüyüş ve 265 otomobil adımında [çizim maskeleri ve üçgen sayıları](quality/triangles.tsv) karşılaştırıldı. Değişiklik yok. 34 yürüyüş ve 13 otomobil görüntüsüyle iki hedefte toplam 94 çift incelendi. Otomobilin beş görünür karesi ve duvarın kapattığı sekiz kare [ayrıca raporlandı](quality/car.tsv). Bunlar aday deneyi için alınan sabit zamanlı görüntülerdir.

| H11 → B | RGB ortalama mutlak farkı, 0–255 | En büyük kanal farkı | 10’u geçen piksel sayısı | Ardışık kare farkındaki ortalama değişim |
|---|---:|---:|---:|---:|
| Metal, 47 çift | 0,000288 | 12 | 4 | 0,000012 |
| Chrome, 47 çift | 0,000191 | 20 | 6 | 0,000130 |

[Özet](quality/summary.tsv) · [Kare başına konumlar, renkler ve özetler](quality/images.tsv) · [Sabit adımlar](quality/steps.tsv). Küçük sayısal farklar var. Bu turda aynı sürümün tekrarındaki değişkenlik ölçülmedi. Bit düzeyinde eşitlik ve bütün modellerde görünmezlik çıkarılamaz. [Sınır testi](../../src/pipeline.rs) 15 metre ve 0,99 gölge sınırının iki yanını ve 0–16 isabeti sayısal olarak kontrol eder. İki WGSL varyantı da derleyici denetiminden geçer.

Son dağıtım yolları ve J05 ile Metal–WebGPU arasında 37’şer 1080p kare daha karşılaştırıldı. [Islak kıyı](quality/lake-platform.tsv) için ortalama RGB farkı 0,029560, [otomobil](quality/car-platform.tsv) için 0,019784. Bunlar farklı platformları karşılaştırır. İlk göl sayımında katkısız zemin örneği yoktu. Orada hız kazancı beklemiyoruz.

## Tekrarlama

Sayaç için `2b41da8` sürümünün ayrı bir çalışma kopyasında oyun paketini oluştur. [Yamayı](count.patch) `git apply` ile bu kopyaya uygula. `cargo test --release --locked --lib renderer::shadow_test::h12b -- --ignored --test-threads=1 --nocapture` çıktısını `DIR/count.log` olarak sakla. Sayaç yamasını canlı ölçüm oyuncularına ekleme.

Canlı turları [ölçüm aracıyla](../../scripts/live/run.mjs) her iki sahnede ayrı kaydet. Dizin düzeni `DIR/{walk,car}/{base,new}/{metal,web}-{1,2}`. Metal ilk çiftte başlangıç sürümüyle, Chrome deneyle başlar. İkinci çiftin sırası tersidir. Filtrelenmiş sayaç kayıtları ile 16 turun süreleri, bellek örnekleri ve Chrome izleri [raporlayıcıda](../../scripts/live/contribution.mjs) birlikte doğrulanır.

```sh
node scripts/live/contribution.mjs DIR OUTPUT
node scripts/live/contribution.mjs --check output/reflection-contribution
node scripts/live/crossings.mjs --contribution --check
npm run test:platform -- --scene lake
npm run test:platform -- --scene car --no-build
```

Adayı tekrar ölçerken her iki hedefte de erken atlamayı etkinleştir. H11 tabanıyla yalnız aydınlatma farkını karşılaştırmak için J05 öncesi aynı çekirdeği kullan. [Sabit adım aracı](../../scripts/live/crossings.mjs) ile iki yapıyı ayrı ayrı `--contribution --capture YAPI KÖK/base` ve `--contribution --capture YAPI KÖK/new` olarak kaydet. `--contribution --report KÖK` görüntü raporunu üretir. Dağıtımda Chrome için erken atlama kapalı kalır.
