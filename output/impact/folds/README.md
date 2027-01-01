# R13 · Çoklu darbe

**Regent LX, Vela GT ve Kora 4×4 aynı şaside sekiz ayrı göçüğü korudu.** Sol ve sağdan gelen dört yükün her biri farklı bir bölgeye vuruyor. Önceki iki iz sınırı parça başına 12’ye çıktı. Koyu astar, metal ve kıvrım çizgileri parçaya bağlı kalıyor.

![Regent LX, sol kapılardaki kıvrımlar](multi-left.png)

## Editörde dene

1. **Yeni proje → Hasar Alanı** ile güncel bir kopya oluştur. Eski projelerde yeni deney belgeleri bulunmaz.
2. **Sahneyi düzenle** içinde ⌘O ile `multi`, `vela-multi` veya `kora-multi` aç. **Oynat** düğmesine basıp yaklaşık üç saniye gaz vermeden bekle. [Yükler hareket ederken](multi-live.png).
3. **Gövde izleri** listesinden birini seç. Sürükleyerek etrafına bak. Tekerlekle yaklaş. **Hareketli yükleri gizle** seçeneği yalnızca inceleme görüntüsünde yükleri saklar. [Türkçe](multi-panel-tr.png) · [English](multi-panel-en.png).
4. **Aracı sıfırla** ile göçükleri temizle. Yükleri tekrar tepeden bırakmak için **Durdur → Oynat** kullan. Yeni bir darbe için kürelerden birinin başlangıç konumunu veya rampanın açısını değiştir.

## Metal sonuçları

Apple M3 Pro, 1280 × 720. Aynı sahne ve kamera, 15 Hz kayıt sırasında 120 Hz fizik. Ekrana sunum hızı bu deneyle ölçülmez. [Temaslar](metal.json) şasinin merkezine göre metredir. Önden arkaya dört hedefin Z konumu −1,68, −0,56, 0,56 ve 1,68 m. Her tarafta dört ayrı hedef aranır. Sıfırlama ile izlerin temizlenmesi ve sahne dosyasının değişmemesi de denetlenir.

| Araç | Sol / sağ | Görsel şiddet | Görüntüler |
| --- | --- | --- | --- |
| Regent LX | 4 / 4 | %33–79 | [Önce](multi-before.png) · [Sol](multi-left.png) · [Sağ](multi-right.png) · [Sıfırla](multi-reset.png) |
| Vela GT | 4 / 4 | %37–86 | [Sol](vela-multi-left.png) · [Sağ](vela-multi-right.png) |
| Kora 4×4 | 4 / 4 | %30–72 | [Sol](kora-multi-left.png) · [Sağ](kora-multi-right.png) |

Mekanik kayıp her üç araçta da sıfır. Bu deney hafif yüklerin sac ve cam üstündeki izlerini biriktirir. Ağır kaza, kopma ve arızalar [R08–R11](../../../roadmap/VEHICLES.md) kapsamındadır. Kora’nın açık tekerlerini aşmak için rampanın çıkışı yükseltilmiştir. Yakın planlarda sekiz yük gizlenir. Gövdeye hiçbir hasar elle yazılmaz.

Ayrı fizik testi karşılıklı altı çift küre ile 12 yuvayı doldurur. [GPU testi](metal-gpu.txt) hesap ve gölge konumlarını 12 izde karşılaştırır. 32 × 32 yüzey örneklemesi astar ve metal için ayrı kanalları, son kaydın aşınmaya katkısını, camı, lambayı ve alt tamponu denetler. Bunlar gerçek araçtaki piksel yüzdeleri değildir.

## WebGPU

Regent LX’in paketlenmiş TypeScript ve Rust oyunlarında aynı saatle boş alan ve sekiz yüklü deney yürütülür. İlk 96 adımda kontrol aracının yatay hızını çıkarıp kalan hızdaki ani değişimleri sayıyoruz. [TypeScript](ts-multi.json) ve [Rust](rust-multi.json) 30 Hz deney saatinde 58, 60, 66, 69, 74, 76, 81 ve 83. adımlarda dönüşümlü yönlerde sekiz ayrı tepki verdi. Bu, web oyuncusundan doğrudan iz sayısını okuyan bir API değildir. Yan bakışta yüzey, cam ve sıfırlama ayrıca incelenir.

| Dil | Boş alan | Darbe sonrası | Sıfırlama |
| --- | --- | --- | --- |
| TypeScript | [Kontrol](ts-control.json) | [Sol](ts-detail.png) | [Onarım](ts-reset.png) |
| Rust | [Kontrol](rust-control.json) | [Sol](rust-detail.png) | [Onarım](rust-reset.png) |

## Sınırlar ve maliyet

Yalnız hasarlı parçalarda iz geçmişi tutulur. Üçüncü izden itibaren aynı GPU tamponunda parça başına 192 baytlık ek bir satır kullanılır. En yakın izin içinde tekrar eden temaslar birleşebilir. Dolu dizide kısa çizik ve hafif ezikler daha güçlü izlere yer açar. Cam ve far hasarını kendiliğinden geri almamak için ağır izler korunur. Tüm yuvalar korumalıysa yeni bir bölge eklenmez. Çarpışma şekli değişmez. Kıvrımın silueti modelin tepe sıklığına bağlıdır. [Teknik ayrıntılar](../../../ARCHITECTURE.md#r13--sac-kıvrımları-ve-boya-aşınması).

[Sabit kamera deneyi](cost.json) Regent’in aynı yüzünü önce sağlam, sonra sekiz izle çizdi. 16 ısınma karesi sonrasında 100 çizimin başında ve sonunda GPU kuyruğu boşaltıldı. Metal’de çizim başına 5,87 ve 6,92 ms ölçüldü. Aracın konumu 0,047 mm, yönü yaklaşık 0,00028° değişti. Hareketli yükler gizli, simülasyon saati sabit. 1,05 ms fark bu tek çekimin sonucudur. Panel, sunum ve canlı FPS bu deneye dahil değildir. [Canlı sürüş](../../handling/h16/continuous/README.md) ayrı ölçülür.

## Tekrarlama

```sh
work="$(mktemp -d)"
npm run test:playground
npm run test:templates -- "$work/templates"
npm run vehicle:playground -- "$work/ts" --lang ts
npm run vehicle:playground -- "$work/rust" --lang rust
for job in playground_multi playground_draw_cost playground_with_metal
do
  LUMA_VEHICLE_TEST_PROJECT="$work/ts" LUMA_VEHICLE_CAPTURE="$work/$job" \
    cargo test --locked --release --features editor,diagnostics,audio-check \
    --bin luma-engine "$job" -- --ignored --nocapture --test-threads=1
done
cargo test --locked --release --lib fracture_gpu -- --ignored --nocapture --test-threads=1
for lang in ts rust
do
  (cd "$work/$lang" && node luma.mjs package --platform web)
  node scripts/vehicles/playground-web.mjs "$work/$lang" "$work/web-$lang" --folds
done
node scripts/vehicles/fold-report.mjs --check
```

`--multi` ile [R12](../playground/README.md) deneylerini de koşabilirsin. Çekimleri inceledikten sonra yeni kanıtı yerleştirmek için son komuttaki `--check` yerine sırayla Metal çoklu darbe, çizim maliyeti, TS web, Rust web ve şablon denetimi dizinlerini ver. [17 proje doğrulaması](templates.json) Hasar Alanı’nı iki dilde içerir.

Vela GT, Eric Chadwick’in *Car Concept* modelinden uyarlanmıştır. © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Kaynak, uyarlamalar ve diğer lisanslar](../../../assets/vehicles/LICENSE.md).
