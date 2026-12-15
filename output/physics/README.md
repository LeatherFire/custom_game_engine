# R01 · Rapier ve Jolt aynı Mac’te

**15 Aralık 2026** · [Etkileşimli karşılaştırma](index.html) · [Karar kaydı](../../roadmap/PHYSICS.md) · [Deney kodu](../../benchmarks/physics/src/main.rs)

Önerim **Rapier 3D, sert temas ayarı**. 100 km’de 64 kulenin tamamı durdu. Temel ayarda 15,37 mm olan en büyük yükseklik hatası 1,00 mm’ye indi. Tüm kutuların etkin olduğu turda bu iyileştirmenin adım başına farkı yaklaşık 0,002 ms çıktı. Bu kadar küçük bir farkı kesin maliyet kabul etmiyoruz.

Jolt tek kutunun dikey düşüşünde çok daha az yana kaydı. Sekiz kutuluk tek kulede de iyi sonuç verdi. 64 kulede düşük yükseklik hatası ve tam durma için denediğimiz ayarlar arasında en iyi sonucu Jolt’un artırılmış yineleme sayısı verdi. Aşağıdaki seçimler her motorun kendi ayarları arasından yapıldı. Bütün ayarlar ve başarısız deneme raporda açık.

## 100 km’de sonuçlar

| Deney | Rapier · sert temas | Jolt · 1 mm ve çift yineleme |
|---|---:|---:|
| Kutu ve küre, en büyük son yükseklik hatası | 0,0043 mm | 1,0000 mm |
| Kutu ve küre, en büyük son yatay kayma | 4,746 mm | 0,0023 mm |
| Tek kule, en büyük son yükseklik hatası | 1,004 mm | 0,901 mm |
| 64 kule, en büyük son yükseklik hatası | 1,004 mm | 1,119 mm |
| 64 kule, en büyük son yatay kayma | 4,050 mm | 6,256 mm |
| 64 kule, merkezdeki harekete göre en büyük fark | <0,000001 mm | 0,008930 mm |
| 64 kule, 10 saniye sonunda uyuyan kutu | 512/512 | 512/512 |
| 64 kule, uyku açıkken ortalama adım | 0,0423 ms | 0,0423 ms |
| 512 kutu sürekli aktif, ortalama adım | 0,396 ms | 0,6075 ms |
| 512 kutu sürekli aktif, p95 | 0,433 ms | 0,685 ms |
| 512 kutu sürekli aktif, en uzun tek adım | 1,209 ms | 3,797 ms |

**Temel ayarlarda hızlar yakındı.** 512 kutu etkin, Rapier 0,394 ms ve Jolt 0,391 ms. Aynı ayarlarla uyku açıkken son yükseklik hataları 15,37 ve 13,03 mm. İkisinin de yinelemeleri ikiye katlandığında etkin adım süresinde Jolt öne geçti (0,6075 ms ve Rapier 0,6762 ms). Rapier’de fazladan yinelemelerin yükseklik kazancı bu karşılaştırmada 0,004 mm’nin altında kaldı. Sonucu her oyun için bir hız sıralamasına çeviremeyiz.

**Sorunlu deneme** · Jolt’ta 1 mm tolerans ve olağan 10 + 2 yineleme ile 10 saniye sonunda 40 kutu hâlâ aktifti. Son saniyede son konumdan en büyük uzaklık 68,91 mm, merkezdeki deneye göre en büyük konum farkı 17,05 mm oldu. Jolt 20 + 4 ile bu sahnede iki değer sırasıyla 0 ve 0,00893 mm’ye indi. 100 km’nin tek başına hareketi tetiklediğini söyleyemeyiz. Merkezdeki turda da aynı 40 kutu aktifti. Rapier’in artırılmış yineleme ayarında ise tek düşüşte yana kayma 12,35 mm’ye çıktı.

## Deney nasıl çalışıyor?

- Apple M3 Pro, macOS arm64, yerel Release derlemesi. Tek işlemde tek iş parçacığı, iki motor ayrı dünyalarda sırayla çalıştı. Harici güç bağlıydı. Adaptör gücü, sıcaklık ve arka plan yükü sabitlenmedi. Jolt’un etkin 512 kutuluk artırılmış turunda beşinci tekrar belirgin yavaşladı. Bu tur tüm hesaplarda kaldı.
- Ortak [Rust sürücüsü](../../benchmarks/physics/src/main.rs) iki motora aynı sırayla aynı gövdeleri verdi. [Rapier 0.36.1](https://github.com/dimforge/rapier/releases/tag/v0.36.1) için f64 ve enhanced-determinism açık. [Jolt 5.7.0](https://github.com/jrouwe/JoltPhysics/releases/tag/v5.7.0) için DOUBLE_PRECISION ve CROSS_PLATFORM_DETERMINISTIC açık. [Jolt köprüsü](../../benchmarks/physics/jolt.cpp) dünya konumlarını 64 bit tutuyor. Jolt zaman adımı, hız ve dönüşlerinde 32 bit kullanıyor. [İki bağlantı](../../benchmarks/physics/src/backends.rs) aynı adım ve okuma sınırlarını kullanıyor.
- 64 × 64 m sabit taban, 9,81 m/s² yerçekimi, 0,6 sürtünme, 1 kg/m³ yoğunluk, sıfır sekme ve sıfır sönüm. Her iki tarafta sürekli çarpışma denetimi kapalı. Kenarlar keskin, bütün başlangıç hızları sıfır. İlk deneyde 1 m kenarlı kutu ve 1 m çaplı küre 4 m serbest düşüyor. İkincide sekiz kutunun en alttaki tabanı yerden 25 cm yukarıda, aralarında 1/64 m boşluk var. Üçüncüde üçer metre aralıklı 8 × 8 aynı kule var.
- Dünya merkezi ve 100 km (X +60 km, Z −80 km) tüm deneylerde sınandı. Düşüş ve tek kulede 1 ve 10 km de sınandı. Konumları karşılaştırırken her adımda her gövdenin dünya ötelemesini geri aldık. Yükseklik ve yatay kayma sütunları onuncu saniyedeki nesne merkezlerini ölçüyor. Temas yüzeyindeki yerel batma veya piksel titreşimi doğrudan ölçülmedi.
- Fizik 120 Hz. 30, 60 ve 120 Hz kare sürelerini biriktirip aynı sabit adımları attık. Aynı motor, ayar ve mesafede her 1.200 adımın konumu, dönüşü, hızları ve uyku durumu üç döngüde eşleşti. Bu, sentetik bir zamanlama sınaması. Çizici, hareketli kamera referansı, TS köprüsü ve WASM çalıştırılmadı.
- Bir ısınma turu ve sırası dönüşümlü altı tekrar. Uyku açık tur 10, zorunlu etkin tur 4 benzetim saniyesi. Kronometre yalnız fizik adımını kapsıyor. Kurulum, okuma ve silme dışarıda. Süreler her turdaki ortalama veya p95 değerlerinin ortancası. En uzun adım tüm tekrarların en büyüğü. 293.760 zamanlanmış adımda 8,33 ms sınırı aşılmadı. Sonuç oyun FPS’sini, çok iş parçacıklı performansı veya M1 hedefini doğrulamıyor.

## Neleri değiştirdik?

| Kayıt | Rapier temas frekansları ve yineleme | Jolt toleransı ve hız + konum yinelemesi |
|---|---|---|
| base | 30 / 60 Hz, 4 | 20 mm, 10 + 2 |
| tight | 120 / 240 Hz, 4 | 1 mm, 10 + 2 |
| extra | 120 / 240 Hz, 8 | 1 mm, 20 + 4 |

[Rapier temas ayarlarında](https://github.com/dimforge/rapier/blob/v0.36.1/src/dynamics/integration_parameters.rs) iki frekans sırasıyla hareketli cisimler arasındaki ve sabit yüzeye karşı temas sertliğini belirliyor. İlk denemede kullandığımız `normalized_allowed_linear_error` ayrık temas düzeltmesine aynı şekilde uygulanmıyor. Son tabloda bunun yerine temas frekanslarını kullandık. [Jolt’ta](https://github.com/jrouwe/JoltPhysics/blob/v5.7.0/Jolt/Physics/PhysicsSettings.h) `mPenetrationSlop` temas toleransını ayarlıyor. Bunlar farklı çözücülerin farklı parametreleri. Yineleme başına iş miktarlarını eşit varsaymadık.

## Kayıtlar ve tekrarlama

[Kalite](quality.tsv) · [Örneklenmiş hareket](motion.tsv) · [288 süre ölçümü](timing.tsv) · [Derleme kimlikleri](build.txt) · [Rapor denetimi](../../benchmarks/physics/report.mjs)

`motion.tsv` 100 km’de ilk iki deneyden seçilmiş adımlar ve bütün büyük alanın bitiş konumlarını içerir. İlk 1 cm yaklaşma eşiği de kaydedilir. `sleep_tick` son etkin adımdan sonra bütün gövdelerin uyuduğu ilk adımdır. Sıfır, bu süre içinde birlikte uyumadıklarını gösterir. Süre dosyasındaki `ns` nanosaniye, konum dosyalarındaki `mm` milimetredir.

Mac’te Rust, Apple Clang, Node, CMake 3.20+ ve Ninja ile depo kökünden çalıştır. CMake ve Ninja sistemde yoksa aşağıdaki ilk iki komut proje içinde yerel bir ortam kurar. C++ kaynak arşivi sürüme ve SHA-256 değerine sabit, Rust sürümleri ayrı bir Cargo.lock içinde. Deney paketleri uygulamanın Cargo.toml dosyasına eklenmez.

```sh
uv venv .tools/r01/build-tools
uv pip install --python .tools/r01/build-tools/bin/python cmake==3.31.6 ninja==1.11.1.4
sh benchmarks/physics/build.sh
dir=".tools/r01/run-$(date +%s)"
.tools/r01/target/release/luma-physics-trial "$dir"
node benchmarks/physics/report.mjs "$dir"
cp output/physics/index.html output/physics/README.md "$dir/"
open "$dir/index.html"
```

Kayıtlı sonuçları okurken tekrar ölçüm gerekmez. `node benchmarks/physics/report.mjs output/physics --check` verileri ve çevrimdışı raporu birlikte doğrular.
