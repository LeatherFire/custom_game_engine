# B03 · 100 km ötede kamera hareketi

**15 Aralık 2026** · [Görüntüleri sürükleyerek karşılaştır](index.html) · [Karar](../../roadmap/WORLD.md) · [Uygulama](../../ARCHITECTURE.md#b03--kameraya-yakın-koordinatlar)

Kamera dört metre ötedeki bir noktaya bakarken her adımda 0,5 mm yana kaydı. Önceki sürüm, 100 km’de 200 adımın 187’sini aynı ekran konumuna yuvarlıyordu. Yeni yöntem 200 adımın tamamını korudu. Bunu kalite ayarlarına ve çizim çözünürlüğüne dokunmadan yaptık.

![100 km’de Dağ Vadisi, ileri geçişin ilk karesi](valley.png)

## Kamera ölçümü

[İlk TypeScript ölçümü](initial.tsv) ile [Rust izdüşüm testi](checks.txt) birbirini tamamlıyor. İlki koordinatın oyun paketinde nasıl yuvarlandığını gösteriyor. İkincisi aynı noktanın ekran konumunu gerçek kamera matrisiyle hesaplıyor. Dikey görüş açısı 52°, 1920 × 1080. TAA örneği karşılaştırma boyunca sabit. En büyük sapma, merkeze göre yatay piksel farkıdır.

| Başlangıç uzaklığı | Önce kaybolan adım | Sonra | Önce en büyük sapma | Sonra |
|---|---:|---:|---:|---:|
| Merkez | 0 | 0 | 0 px | <0,001 px |
| 1 km | 0 | 0 | 0,0274 px | <0,001 px |
| 10 km | 98 | 0 | 0,2437 px | <0,001 px |
| 100 km | 187 | 0 | 2,3886 px | <0,001 px |

[Ayrı konum testinde](../../src/scene.rs) uzaktaki nesne yola çıkmadan önce oluşturuldu. Kamera sıfırdan başlayıp 1.000 adımda yaklaşık 100 km ilerledi ve döndü. Bu hareket dört kez tekrarlandı. Kamera yerel olarak her eksende 32 m içinde kaldı. Dönüşler nesnenin konumunu bozmadı. Varıştaki 0,5 mm nesne hareketi de korundu. Bu bir CPU testi. Bütün yolun görüntüsü çizilmedi.

## Metal ve WebGPU görüntüleri

[Dağ Vadisi rotası](route.tsv) ve [okyanus rotası](ocean-route.tsv) ayrı ayrı 105 kare içeriyor. Her iki platformda aynı TS sahnesini kullanarak dünya noktalarını paketleme öncesinde X yönünde uzaklığın %60’ı, Z yönünde eksi %80’i kadar taşıdık. Örneğin 60 km ve −80 km birlikte 100 km eder. Güneş yönü, boyutlar ve zaman sabit tutuldu. Grafik deneyinde kamera ve sahne birlikte taşındı. 100 km öteden bir taşı yakınlaştırmadık. Kameranın görüş mesafesi değişmedi.

İlk 32 kare ısınma, ardından yavaş hareket, ileri sınır geçişi (49 → 50), geri dönüş (90 → 91) ve başlangıca yaklaşma var. Her koşulda aynı 15 kare kaydedildi. 50. karenin özgün görüntüleri [önceki sürüm](before.png), [yeni merkez](center.png), [Metal 100 km](valley.png), [WebGPU 100 km](valley-web.png) ve [WebGPU okyanus](ocean-web.png).

| Dağ Vadisi | Metal önce | Metal sonra | WebGPU önce | WebGPU sonra |
|---|---:|---:|---:|---:|
| 1 km | 10,0110 | 0,0041 | 10,0118 | 0,0012 |
| 10 km | 16,2956 | 0,0041 | 16,2966 | 0,0012 |
| 100 km | 11,1804 | 0,0041 | 11,1782 | 0,0013 |

Değerler her sürümün kendi merkez görüntüsüyle karşılaştırılan ortalama mutlak RGB farkı, 0–255 ölçeğinde. Bu fark rüzgâr, ışık ve su desenlerinin farklılaşmasını da içerir. Tek başına titreşim ölçüsü değildir. İlk denemede merkeze göre farklı konumlarda bu etkilerin fazı da değişiyordu. Sonuçlar mesafeyle tek yönde artmıyor.

- Hareket için iki ardışık **kayıtlı** kare arasındaki işaretli renk değişimlerini karşılaştırdık. 100 km’de ortalama fark Metal’de 6,1598 → 0,0079, WebGPU’da 6,1644 → 0,0025 oldu. Bütün ara karelerin eşit olduğu sonucu çıkarılamaz.
- Okyanusta merkez ve 100 km arasında en yüksek kare ortalaması Metal’de 0,00296 ve WebGPU’da 0,00299. Vadi ve okyanusta tek kanalın en büyük yerel farkı sırasıyla 118 ve 48. Küçük parlak noktalar ve kenarlarda farklar sürüyor.
- Her iki sahnede de referans değiştiği için ayrıca eski ve yeni sürümün merkezdeki çıktısını eşledik. [Vadi Metal](final-reference-metal.tsv), [vadi WebGPU](final-reference-web.tsv) ve [okyanus Metal](ocean-reference-metal.tsv). Okyanusta ilk ileri geçişte fark 0,00353, ilk geri geçişte 0,01413 oldu.
- [Bağımsız Metal testinde](../../src/renderer/shadow_test.rs) aynı kaynak köşeleri iki dünyaya taşıdık. Bu test 1/2048 m adım kullanıyor. 9 karede 18.662.400 kamera, 113.246.208 güneş ve 10.062.741 yansıma derinlik örneği birebir eşleşti. İki referans değişiminde kare geçmişi devam etti.

[Önceki sürüm](before.tsv) · [Önceki kare farkları](before-frames.tsv) · [Vadi](valley.tsv) · [Vadi kare farkları](valley-frames.tsv) · [Okyanus](ocean.tsv) · [Okyanus kare farkları](ocean-frames.tsv). `peak` tek kanaldaki en büyük hata, `gt3`, `gt10` ve `gt32` ilgili eşiği aşan piksel sayılarıdır. `metal-web` satırları aynı konumdaki platform farklarını gösterir.

## Performans ve dağıtım

M3 Pro, Metal, Quality, 1920 × 1080, ölçüm paneli kapalı. Her satır aynı standart vadi kamerasıyla iki adet 180 karelik tur. CPU ve GPU sırayla beklendi. Görüntü kaydı ayrı yapıldı. Mac harici güce bağlıydı. Adaptör gücü ve arka plan yükü sabitlenmedi.

| Oyuncu ve oyun paketi | Ortalama ms | p95 ms | FPS |
|---|---:|---:|---:|
| [B02](orbit1.txt) · [B02](orbit6.txt) | 21,43 / 21,44 | 26,06 / 26,37 | 46,7 / 46,6 |
| [B03](orbit2.txt) · [eski paket](orbit5.txt) | 21,55 / 21,24 | 26,22 / 26,23 | 46,4 / 47,1 |
| [B03](orbit3.txt) · [yeni paket](orbit4.txt) | 21,23 / 21,35 | 26,05 / 26,30 | 47,1 / 46,8 |

Farklar küçük. Belirgin bir hız kazancı gösterilmedi. 60 FPS açık. M1 ve UE5 bu deneyin dışında. [Oyuncu ve paket kimlikleri](players.txt) · [eski çizici](before-build.txt) · [yeni vadi](valley-build.txt) · [okyanus](ocean-build.txt).

Kamuya açık TS çağrıları aynı kaldı. Uzak konum ekleri oyun paketini büyütebilir. Vadi deneyinin 105 kaydı, dosya başlıklarıyla birlikte merkezde 141.764, 100 km’de 154.580 bayt tuttu. B03 eski paketleri okur. B02 oyuncusu yeni uzak model kaydını okurken `Unknown TS opcode 21` verdi. Bu yüzden iki eski sürüm ölçümünde kendi paketi kullanıldı. Oyuncu, WASM ve oyun paketini birlikte güncelleyin.

## Tekrarlama

[Ölçüm betiği](../../scripts/check-distance.mjs) gerçek TS sahnesini çalıştırıp bir kere paketler. [Metal](../../examples/distance_check.rs) ile [Chrome WebGPU](../../scripts/distance-web.mjs) bu kayıtları oynatır. Ortak model verileri tarayıcıya ilk çizimden önce verilir. Böylece gizli bir ısınma karesi eklenmez. Bu bir ağ hızı testi değildir. Önceki çiziciye aynı kayıt aracı ve ön yükleme desteği eklenerek B03 değişiklikleri öncesinde ölçüm yapıldı. Güncel komutlar yeni sürüm içindir.

```sh
npm test
npm run check
cargo test --locked --release --lib --example distance_check
cargo test --locked --release --lib submillimeter_tracking -- --nocapture
cargo test --locked --release --lib -- --ignored --nocapture --test-threads=1
cargo build --release --locked --example distance_check --bin luma-engine
cargo build --release --locked --lib --target wasm32-unknown-unknown
.tools/wasm-bindgen --target web --out-dir dist --out-name luma target/wasm32-unknown-unknown/release/luma_engine.wasm
mkdir -p .tools/b03
node scripts/check-distance.mjs .tools/b03/valley-$(date +%s)
node scripts/check-distance.mjs .tools/b03/ocean-$(date +%s) ocean
target/release/luma-engine --scene valley --bench-frames
```

[Doğrulama özeti](checks.txt). Otomatik görüntü denetimi aynı platformda her kare için ortalama 0,05 ve hareket için 0,1 sınırlarını kullanır. Piksel izdüşümü ve derinlik denetimleri ayrıca çalışır.
