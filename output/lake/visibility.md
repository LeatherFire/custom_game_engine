# Orman Gölü · Yansıma kamerası · W07

14 Aralık 2026 · Apple M3 Pro · 1920 × 1080 · Quality

**Metal’de tam kamera turu ortalama 40,1 FPS’ten 42,1 FPS’e çıktı.** Kare başına 1,14 ms kazandık. 60 FPS için 16,67 ms gerekiyor. Bu turda hâlâ 7,11 ms eksik var. Tek bir M3 Pro ölçümü M1 veya UE5 doğrulaması sağlamıyor.

## Aynı kamera ve aynı rüzgâr

[Metal kayıtları](visibility/metal.txt) iki ayrı A–B–B–A dizisini içeriyor. A önceki yansıma yolunu, B yeni elemeyi kullanıyor. İkisinde de su, rüzgâr, gölgeler, DDGI, SSGI, dinamik gökyüzü ve TAA açık. Panel ve GPU profili kapalı. [Ölçüm aracı](../../examples/lake_culling.rs) her blokta sahneyi aynı komutla başlatıyor, 32 kare ısıtıyor ve her karede GPU’nun bitmesini bekliyor. Zamanlanan bölümde görüntü okuması yok. Süreler tüm sahneyi kapsıyor. FPS, eşit uzunluktaki blokların ortalama kare süresinden hesaplandı.

| Metal | Her sürüm için kare | Önce | Sonra | Kazanç |
| --- | ---: | ---: | ---: | ---: |
| Açılış kamerası | 4 × 48 | 28,85 ms · 34,7 FPS | 26,42 ms · 37,8 FPS | %8,4 |
| Tam kamera turu | 4 × 180 | 24,91 ms · 40,1 FPS | 23,78 ms · 42,1 FPS | %4,6 |

Turda p95 kare süresi iki dizide sırasıyla 29,12 → 26,88 ms ve 29,22 → 27,01 ms oldu. Derlenmiş önceki oyuncu paketiyle (`8b73202`) yeni paket arasındaki ayrı 180 karelik karşılaştırmada 24,98 → 24,10 ms ve 40,0 → 41,5 FPS ölçüldü. Bilgisayar prizdeydi. Adaptör kapasitesi, sıcaklık ve arka plan yükü sabitlenmedi. Bu ölçümler editörün anlık FPS göstergesinden bağımsız.

## Yansıma için yapılan iş

| Kare başına ortalama | Açılışta önce → sonra | Turda önce → sonra |
| --- | ---: | ---: |
| Aydınlatılan piksel | 2.073.600 → 1.445.880 | 2.073.600 → 1.397.792 |
| Gönderilen üçgen | 5.179.391 → 4.939.814 | 2.552.376 → 2.409.330 |
| Ağaçların ilk malzeme parçası | 367 → 356 | 153,3 → 150,5 |
| Tüm bitki üçgenleri | 3.534.966 → 3.478.753 | 1.559.512 → 1.545.970 |
| İndeksli çizim çağrısı | 39,3 → 47,9 | 35,0 → 42,9 |

En büyük düşüş turda **%32,6 daha az aydınlatılan piksel** oldu. Gönderilen üçgenler %5,6 azaldı. İlk malzeme sayacı çamlarda gövdeyi sayıyor. Bir gövde elense bile kadraja giren dallar korunuyor. Kıyı yakın planının son karesinde gövde sayısı 97’den 88’e indi. Yalnızca kuru kıyıyı gören kenar testinde 60 gövde ve toplam 815.318 üçgenin tamamı elendi.

[Uygulama](../../ARCHITECTURE.md#yansımanın-görünür-alanı) dalga hareketi için pay bırakarak aynanın işlenen alanını sınırlıyor. Piksel yoğunluğu, rüzgâr, yaprakların çift tarafı, LOD seviyeleri ve ana kamera korunuyor. Karşılığı bazı nesnelerin farklı üçgen aralıklarına ayrılması ve ek çizim çağrıları. Ara denemede kaya başına iki aralık açılışta ortalama 104 çağrıya çıktı ve bir turda kare süresini %1,25 uzattı. Son sürüm her parçada tek aralık tutuyor. İki uçtan görünmeyen kısımları atıyor, ortadaki boşlukları koruyor.

## Görüntü kontrolü

- [Metal tampon testi](../../src/renderer/shadow_test.rs) aynı cihazda 16 farklı kamera ve TAA örneğini aynı rüzgâr anında iki kez çizdi. İşlenen dikdörtgenin içindeki **22.306.560 RGBA16F pikselde sıfır fark** bulundu. Renk ve doğrusal derinlik karşılaştırıldı. Bu yalıtılmış testte dinamik gökyüzü, DDGI ve yerel çevre yakalama kapalı. Test, dikdörtgenin dışındaki örnekleri veya son görüntünün tamamını doğrulamıyor.
- [Sınır testleri](../../src/renderer/lake_view.rs) dalga katsayılarını, kırpılmış görüş alanını, farklı en boy oranlarını ve güvenli olmadığı zaman tam su düzlemine dönüşü denetliyor. [Arazi](../../src/renderer/terrain.rs) ve [üçgen grubu](../../src/renderer/lake_ranges.rs) testleri delikleri, ters yüzleri, suya değen üçgenleri ve kısmi son grubu kapsıyor.
- Varsayılan görüntü ayarlarında 68 eşlenmiş karede iki bağımsız referans ile bir yeni görüntü alındı. Sabit poz, suya yaklaşma, geri dönüş, kıyı, yüksek kamera, kenar, gölün arkada kalması ve rüzgârı durdurma sınandı. Ana kamera ve gölge bitki üçgenleri aynı kaldı. Referansların kendi aralarında ortalama mutlak RGB farkı 0,0005213/255, yeni görüntünün iki referansla ortalama farkı 0,0002923/255 oldu. İki grupta da en büyük tek kanal farkı 64/255, en yüksek 8 × 8 blok ortalaması 2,04/255 çıktı. Bağımsız çalıştırmalarda son görüntüler birebir aynı değil.
- W02 ve W07’de aynı rotanın 37 karesi eşleştirildi. Sürümler arası ortalama mutlak kanal farkı [Metal’de](visibility/metal-diff.tsv) 0,000502/255 ve [WebGPU’da](visibility/web-diff.tsv) 0,000268/255. 32 birimden fazla fark görülen piksel sayısı sırasıyla 1 ve 15. WebGPU’da en yüksek tek kanal farkı 111/255 ile ikinci hareket karesinde görüldü. [Yeni Metal ve WebGPU görüntüleri arasındaki](visibility/parity.tsv) ortalama fark 0,031382/255, ardışık karelerin değişim farkı 0,058768/255. Bunlar platform ve zaman kararlılığı ölçümleri.

## 60 FPS’e kalan iş

Ayrı Metal kontrolünde sabit kamera su kapalıyken 22,90 ms, açıkken 26,75 ms sürdü. Kadrajın tamamen dışındaki gölün üç geçişi de çalışmadı. [Canlı WebGPU](visibility/webgpu.txt) sabit kamerada su açıkken 41,4, kapalıyken 55,0 FPS verdi. Tarayıcı zamanlaması ve ekran yenilemesi bu sayılara dahil. Bu testin karşılaştırması su açık ve kapalı durumları arasında.

Sonraki performans çalışmasında ana görünümde ve güneş haritalarında bitki çizimini ayrı ayrı ölçmek gerekiyor. Yansıma geçişlerinin GPU süreleri örtüşebiliyor. Bunları toplamak veya tüm gölü kaldırmanın 60 FPS sağlayacağını varsaymak yanıltıcı olur.

## Yeniden çalıştırma

```sh
npm run build
cargo run --locked --release --example lake_culling
cargo run --locked --release --example lake_culling -- --bench
cargo run --locked --release --example lake_culling -- --bench
cargo test --locked --release --lib lake_preserves_mirror_texels -- --ignored --nocapture
cargo run --locked --release --example lake_check
npm run test:platform -- --scene lake
node scripts/check-lake-web.mjs
```

Önceki ve yeni sürümün görüntülerini karşılaştırmak için her iki kaydın `route.tsv` dosyalarının eşitliğini kontrol edin. Aynı platformun eski PNG klasörünü boş bir dizinde `metal`, yenisini `web` adıyla bağlayın. `target/release/examples/platform_check --compare DİZİN --lake` aynı fark ölçümünü iki kayıt arasında uygular.
