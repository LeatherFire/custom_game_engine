# U03 · Tek bir otomobil parçasını seçmek ve boyamak

15 Aralık 2026 · Apple M3 Pro · Metal ve Chrome WebGPU · 1920 × 1080

**2** ile otomobili açın. Bir parçayı boyamak için üzerine tıklayın. Aynı parçaya tekrar tıklayarak ilk rengini geri getirin. Fareyle sürüklemek kamerayı döndürür. Boşlukta seçim oluşmaz.

[İki araç önce](pair-before.png) · [Tek araç önce](original.png) · [Metal](metal.png) · [Canlı Chrome](web.png) · [Native panel](editor.png) · [TypeScript örneği](../../game/car.ts)

![Sol araçta yalnızca kaput düğümü mavi. Kapı ve ikinci araç kırmızı kaldı.](pair.png)

## Seçim nasıl doğrulandı?

1. [Mac deneyi](../../examples/picking_check.rs) gerçek JavaScriptCore oyununu açtı. [Three.js deneyindeki](../capabilities/product.json) pikseli aynı kamerada kullandı. (543, 709) kaputu, (790, 492) ön camı, (1209, 642) sol kapıyı verdi. Boşlukta isabet olmadı. [Kimlikler ve CPU süreleri](clicks.tsv).
2. [Chrome deneyi](../../scripts/check-picking.mjs) fiziksel ekran koordinatlarına karşılık gelen fare olaylarını Playwright ile gönderdi. [Oyun çağrısında](browser.json) kaput 44, cam 1 ve kapı 65 olarak okundu. Aynı parçaya tekrar tıklamak sıfırlama komutunu gönderdi. Boşluk ve 12 piksel sürükleme komut üretmedi. Native editörde panel açık ve oyun alanı 1920 × 1160 iken kamerayı K ile sıfırlayıp kaputa tıkladık. Kaput mavi, kapı kırmızı göründü. [Panel görüntüsü](editor.png) başlangıç görünümünün ayrıca alınmış sabit kaydıdır.
3. İki otomobil testi, aynı GLB’yi yükleyen komutu kopyalayıp yeni örneğe 5000 kimliğini verdi. İlk otomobil 2 kimliğini korudu. Kamerayı geri alıp iki otomobili ayırdık. İki kaputun düğüm numarası da 44. Soldaki kaputa yapılan tıklama yalnız o örneği değiştirdi. Bu düzen bağımsız test sahnesidir. **2** ile açılan oyun tek otomobil gösterir.
4. [Tekrar oynatma](../../scripts/replay-picking.mjs) Metal’in 192 karelik komut akışını WebGPU’da çalıştırdı. Her 32 karede bir alınan [altı görüntü çiftinde](parity.tsv) ortalama mutlak RGB farkı 0,0242–0,0378 / 255, en yüksek kanal farkı 14 / 255. Bu ölçüm, ayrı yapılan canlı tarayıcı tıklama deneyini tamamlar.

## Boya doğru yerde kaldı mı?

[İki platformda](colors.tsv) aynı noktanın çevresindeki 11 × 11 piksellik alanların ortalama RGB değerlerini ölçtük. Aşağıda iki araçlı Metal deneyi var. Yansımalar, pozlama ve zamansal örnekleme yakındaki renklerde küçük farklılıklar oluşturabilir.

| Parça | İlk renk | Sol kaput boyanınca | Boya kaldırılınca |
|---|---|---|---|
| Sol kaput | 186, 94, 108 | **85, 159, 238** | 187, 96, 109 |
| Sol kapı | 84, 20, 29 | 85, 20, 30 | 86, 21, 30 |
| Sağ kaput | 203, 90, 108 | 204, 90, 108 | 206, 91, 109 |

[Çizim ve bellek](stats.tsv) değerleri, ana kamera için birleştirilen model gruplarını gösterir. Zemin, duvarlar, ek geçişler ve ekran efektleri sayının dışındadır. Tek otomobilde **23 → 25 → 23**, iki otomobilde **23 → 26 → 23** grup oluştu. İki araçta üçgen sayısı 426.694 olarak kaldı. Örneğin konumuna göre ayrı seçim geometrisi yüklenmedi.

## Maliyet

- Bir otomobilli sahnede kaput için ortanca CPU süresi **0,134 ms**, cam için **0,170 ms**, kapı için **0,246 ms**. Her nokta 101 kez sorgulandı. Bu süreler Rust seçim çağrısını ve sonuç metnini kapsar. Tıklamadan görüntünün ekrana çıkmasına kadar geçen süreyi ölçmez.
- Bu sahnede seçim verisi toplam **3.266.674 bayt** (3,12 MiB). Araç, zemin ve kutuların pozisyonları, indeksleri, parça sınırları ve adları dahil. İkinci otomobil eklendiğinde aynı kaldı. Tahsisçi, JS nesneleri ve GPU belleği bu sayıya dahil değil. Statik varlıklarda bu maliyet ilk tıklama öncesinde de var.
- [Yükleme ve kamera turu](bench.tsv) için `c0c2e01` ve U03 sürümleri her biri kendi oyun paketiyle dönüşümlü sırada beşer kez çalıştırıldı. Çözünürlük 1080p, kalite varsayılan, editör ve ölçüm paneli kapalı. Her turda 180 kare, toplam [1.800 kare](timings-ns.tsv). Tablo beş ölçümün ortancasını gösterir. Tıklamasız tek otomobil sahnesini ölçtük.

| Metal ölçümü | U03 öncesi | U03 sonrası |
|---|---:|---:|
| İlk kare sonuna kadar toplam | 320,80 ms | 323,27 ms |
| Yükleme sırasında en yüksek süreç belleği | 196,66 MiB | 197,44 MiB |
| Turda ortalama kare süresi | 11,24 ms | 11,31 ms |
| Turda p95 kare süresi | 14,97 ms | 15,46 ms |
| Turda ortalama FPS | 89,0 | 88,4 |
| LOD sayacındaki ana kamera çizimleri / 180 kare | 2.340 | 2.340 |

Eski sürümün ilk açılışı 5,43 saniye sürdü. Bu sıra dışı ölçümü kayıtta tuttuk. Cihaz adaptöre bağlıydı. Isı, önbellek ve diğer uygulamaların yükü sabitlenmedi. Sonuçlar küçük bir süre artışı gösteriyor. Nedeni bu deneyle kesinleştirilemez. [Önce ve sonra Metal karelerinde](before-after.tsv) otomobilde ortalama fark 0,00043 / 255, en yüksek fark 8 / 255 oldu. Fener bütünüyle eşleşti. UE5 ve M1 karşılaştırmaları açık.

## Uygulama sınırı

[CPU ışın testi](../../src/picking.rs) statik glTF düğümlerinin özgün üçgenlerini seçer. Camın ilk yüzeyi seçilebilir. Alfa dokusundaki delikleri, iskelet hareketini, özel araziyi, suyu ve rüzgârla bükülen bitkileri değerlendirmez. Görünen uzak LOD silueti ile özgün üçgenler ayrışabilir. Boyanan malzeme grubu tam ayrıntıya döner. Renk glTF taban çarpanını değiştirir. Dokular, köşe renkleri ve optik etkiler sonuçta görünür. Sahne yeniden kurulunca boya sıfırlanır. [GPU ile seçim U07](../../roadmap/PARITY.md) ileride değerlendirilecek.

## Tekrarlama

[Derleme araçlarını](../../GUIDE.tr.md#doğrulama) hazırlayın. Renk testi FFmpeg kullanır. İlk komutla benzersiz bir deneme klasörü oluşturun.

```sh
work=$(mktemp -d)
npm test
cargo test --release --locked --lib --bin luma-engine
cargo test --release --locked --lib script:: -- --ignored
cargo test --release --locked --bin luma-engine --features editor
cargo build --locked --release --bin luma-engine --example picking_check --example distance_check
cargo build --locked --release --target wasm32-unknown-unknown --lib
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
target/release/examples/picking_check "$work/replay"
node scripts/check-picking.mjs "$work/report"
node scripts/replay-picking.mjs "$work/replay" "$work/report"
/usr/bin/time -l target/release/luma-engine --scene car --bench-load
target/release/luma-engine --scene car --bench-frames
```

[Car Concept](../../assets/car/LICENSE.md) · Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma boya, malzeme ve UV’leri uyarladı, dokuları yeniden paketledi ve logoları kaldırdı. Bu deneyde kaputun renk çarpanı çalışma sırasında değişti.
