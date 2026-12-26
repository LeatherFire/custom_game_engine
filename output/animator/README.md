# İskele · Karakter başına animasyon

26 Aralık 2026 · M3 Pro · Metal ve Chrome WebGPU · 1920 × 1080 Quality · [N03-B ve B1](../../roadmap/ANIMATION.md#n03--animasyon-durum-makinesi) · [TypeScript](../../game/animator.ts) · [Geçit](../../assets/animation/walker.md)

| Metal · 100 km · kare 62 | WebGPU · 100 km · kare 62 |
|---|---|
| [![Soldaki gezgin el sallıyor](metal.png)](metal.png) | [![WebGPU üzerinde aynı çift](web.png)](web.png) |

[İlk geçiş](032.png) · [Yürüyüşe dönüş](124.png) · [Elle oynatma](142.png) · [Son duruş](177.png)

İki gezgin aynı GLB'yi ve aynı kural tanımını alıyor. Yalnız soldakinin girdileri değişiyor. Sağdaki nefes almaya devam ediyor. İlk yürüyüş tamamlanmadan selam başlıyor. İkinci yürüyüş sırasında oyun elle devralıyor. Bu deneyde oyuncu girdileri ve yer değiştirme tekrarlanabilir bir zaman çizelgesinden geliyor. Motorun kararları sahne, model adı ve kare numarasından bağımsız.

## Sıra ve sınırlar

| Kare | Oyun | Motorun hedefi |
|---:|---|---|
| 0 | İki bağımsız tanım | Idle |
| 24 | Hız 1,6 | Walk, 0,35 sn karışım |
| 33 | Etkileşim başlıyor | Wave, yürüyüşe geçiş 0,15 sn’de kesiliyor |
| 42 | Etkileşim bitiyor | Wave devam ediyor |
| 87 | Oyundan klip komutu yok | %90 fazında iki kuraldan yüksek öncelikli Walk kazanıyor |
| 131 | Elle `play` | Wave |
| 142 | Hız 0 | Elle oynatma sürüyor |
| 150 | `resume` | Güncel hızla Idle |

[Komutlar](commands.tsv) iki kez üretilip karşılaştırıldı. İlk karede 36 ile iki tanım, sonrasında dört parametre değişimi, bir elle oynatma ve bir geri dönüş var. Bayt sütunu varsa aynı karedeki dönüşüm komutlarını da içerir. Salt tanım kare başına tekrarlanmaz. [Klip hatası deneyi](diagnostics.txt) sağlam, hatalı tanım, geçersiz elle seçim ve düzeltilmiş sahne sırasını doğrular. İkinci turnanın hatası birinciye yazılmaz.

[CPU deneyinde](cpu.txt) iskeledeki tüm 178 karede elle oynatılan N02 ile N03'ün 17 eklem matrisi birebir eşleşti. Ayrı bir kesinti testinde 30, 60 ve 120 Hz’de ortak anlar eşleşti. [Testler](../../src/skin/machine_tests.rs) duraklama, döngü aşımı, aynı öncelik, bir karede tek geçiş ve ses saatini de kapsıyor.

**Ayak kayması açık.** Sabit 1,60 m/sn yürüyüşte 200 Hz örneklenen destek noktası en çok 0,058 mm kaydı. İskelede karakter aniden harekete başlarken bot, zemine 1 mm’den yakın kaldığı sırada bir karede 35,4 mm kaydı. Topuk veya burun için kesintisiz yakınlık aralığında en büyük yer değiştirme 0–103 arasında 0,639 m. Bu aralığın tümünde aynı ayağın yük taşıdığı varsayılamaz. Poz ve oyun hareketinin eşleştirilmesi iki yöntemde de sınırlı. Genel ayak kilidi, kök hareketi ve üst gövde katmanı yok. [U04](../character/README.md) mesafeye bağlı özel yürüyüşünü koruyor.

## Görüntüler

[Her çift](comparisons.tsv) için 21 kaydedilmiş kare, 0–255 RGB. [Özette](summary.tsv) N03 Metal ve WebGPU arasındaki en büyük ortalama mutlak fark 0,03385, ardışık örneklerin değişim farkı 0,05310 altında. Merkez ve 100 km arasındaki en büyük ortalama fark 0,000093 altında. [N02 sınırları](../transitions/README.md) 0,05 ve 0,1 olarak korundu.

**İlk denemedeki sapma.** Aynı hedefte iki farklı kontrol yoluna ayrıca tek kanal için 3 ton sınırı denedik. [İlk koşuda](first-control.tsv) dört karede 4–9 ton ölçülünce bu denetim başarısız oldu. [Aynı elle oynatma paketinin iki tekrarı](repeat.tsv) arasında bile tepe 7 tondu. Kesin neden ayrıştırılmadı. Bu yüzden tek pikselin tepesine ek olarak değişen alanı ölçüyoruz. Aynı platformdaki kontrol için ortalama ve zamansal sınırlara ek olarak 3 tonu aşan alan en çok %0,01 olabilir. [Son karşılaştırmada](control.tsv) 84 eşleşmede en yüksek kare ortalaması 0,000108 altında. En büyük fark 4 ton, o karede 3 tonu aşan tek piksel var. Tam piksel eşitliği iddiası yok.

[Gölge ve su kontrolünde](response.tsv) model aynı rotada yalnız Idle oynarken alınan ek çekimi kullandık. Başlangıçta üç bölgede de 10 tonu aşan fark yoktu. 62. karede Metal ve WebGPU’da gölge bölgesinde 1.631, yansımada 9.964 ve 9.965 piksel değişti. Bölgeler kesin nesne maskeleri değildir. İki hedefte pozu, gölgeyi ve sudaki hareketi gözle de inceledik. Sürekli oynanış ve canlı ses bu deneyin dışında.

## Maliyet

Panel kapalı, adaptör bağlı, arka plan yükü ve ısıl durum sabitlenmedi. Seri 178 kareden ilk 32’si süre ortalamasının dışında. Her karede GPU kuyruğu beklendi. Farklı koşuların süreleri çok değişti. Canlı FPS veya hız kazanımı çıkarılamaz.

| Merkez · ortalama ms | [fa97f7d · elle](before.tsv) | [Yeni · elle](timings.tsv) | [Yeni · otomatik](timings.tsv) |
|---|---:|---:|---:|
| Metal | 17,51 | 31,86 | 31,64 |
| WebGPU | 25,41 | 15,45 | 15,68 |

Önceki sürümün dağıtım derlemesi de aynı üç klipli GLB ve aynı elle oynatma paketini kullandı. [İlk yeni koşu](first-timings.tsv) ayrıca saklandı. Her iki kontrol yolunda ve platformda [GPU verisi](memory.tsv) aynı kaldı. İki örnek, 34 matris, 411.104 bayt ağırlık, 2.176 bayt palet, 1.336.088 bayt poz tamponu var.

Ayrı profil turunda ilk 32 kareden sonra 146 GPU örneği alındı. İskelet pozu için Metal [elle](manual-metal-gpu.txt) 1,264 ms, [otomatik](machine-metal-gpu.txt) 1,194 ms. WebGPU [elle](manual-web-gpu.txt) 1,191 ms, [otomatik](machine-web-gpu.txt) 1,670 ms. WebGPU turunda toplam GPU süresi de 19,56 → 27,33 ms değişti. Yeni GPU işlemi eklenmedi. Farkın nedenini tek turdan belirleyemiyoruz. Rust'ta yalnız saat, kural ve geçiş için [CPU ortanca ek maliyeti](cpu.txt) model ve kare başına yaklaşık 5–6 ns. JSON çözme, kurulum, eklem matrisi üretimi ve GPU bu mikro ölçümün dışında.

## Tekrarlama

[Ortam ve araçlar](../../GUIDE.tr.md#doğrulama) ile Chrome ve FFmpeg gerekir. Her koşuda yeni dizin seç. Tanı derlemesinden sonra dağıtım WASM’ını yeniden oluştur.

```sh
npm test
node scripts/walker.mjs --check
cargo test --release --locked --lib skin::machine_tests -- --nocapture
cargo test --release --locked --lib n03_cpu -- --ignored --nocapture
cargo test --release --locked --lib shadow_test::animation -- --ignored --test-threads=1
npm run test:diagnostics
node scripts/diagnostics/verify-animator.mjs --built
cargo build --release --locked --example distance_check
cargo build --release --locked --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
npm run test:animator -- .tools/iskele-1
LUMA_SKIN_PROFILE=1 npm run test:animator -- .tools/iskele-profil-1
```

`--analyze` ile var olan görüntü dizinini tekrar ölç. Tarihsel kıyas için fa97f7d sürümünden `distance_check` programını `.tools/distance_before` yoluna kopyala. Aynı eski sürümün WASM ve bağlayıcısını geçici olarak `dist` içine kur. Yeni sürümün modeli ve denetimiyle `npm run test:animator -- .tools/iskele-eski --before` çalıştır. Sonra güncel dağıtımı geri yükle.
