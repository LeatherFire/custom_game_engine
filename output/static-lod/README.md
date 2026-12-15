# B01 · Sabit modellerde otomatik ayrıntı

15 Aralık 2026 · Apple M3 Pro · Quality · 1920 × 1080 · [Karar](../../roadmap/WORLD.md) · [Teknik sınırlar](../../ARCHITECTURE.md#sabit-gltf-modellerinde-ayrıntı-düzeyi)

**Yaklaşınca iki modelde de özgün geometri geri geldi.** Vadide uzak taşlar için ana kameraya gönderilen üçgen sayısı %3,12 azaldı. Çizim çağrıları arttı. Bu turda toplam kare hızında güvenilir bir artış yok.

| Tam ayrıntı · Metal | Otomatik · Metal |
|---|---|
| [![Vadi, tam model](valley-full.png)](valley-full.png) | [![Vadi, otomatik](valley-lod.png)](valley-lod.png) |
| [![Uzak otomobil, tam model](car-full.png)](car-full.png) | [![Uzak otomobil, otomatik](car-lod.png)](car-lod.png) |

Kıyıya yaklaşırken 05. kare ve otomobile dönerken 14. kare. Görüntüye tıklayarak özgün PNG’yi açabilirsiniz. WebGPU’da [kıyı](shore-webgpu.png) ve [yakın otomobil](car-near-webgpu.png). Varsayılan sis uzaktaki otomobili zor seçilir kıldığı için silueti ayrıca arka plansız derinlik üzerinden ölçtük.

## Önce geometri

[İndis üretimi](levels.txt) orijinal köşe tamponunu kullanıyor. Her dosyada bütün parçaların toplamı aşağıda. Birden çok örnek ek indisleri paylaşır. Sayılar görünürlük elemesi öncesindedir.

| Model | Özgün | 1 | 2 | 3 | 4 | Ek indis boyutu |
|---|---:|---:|---:|---:|---:|---:|
| Dört taş | 33.719 | 32.035 | 30.301 | 28.535 | 27.067 | 707.628 bayt |
| Otomobil | 213.347 | 198.465 | 187.329 | 179.821 | 174.559 | 2.592.120 bayt |

- [Geometri testi](../../src/lod/rigid.rs) her özgün indis dizisinin değişmeden kaldığını, açık kenarların ve kilitlenen köşelerin tüm seviyelerde korunduğunu kontrol eder. Seviye 4’te taş kümesi %19,73, otomobilin tamamı %18,18 daha az üçgen içerir. Kamera bu seviyeyi yalnızca yeterince uzakta seçer.
- [Zemin denetimi](contact.tsv) özgün model ve dört seviyede 260 vadi taşı ve 80 sabit nehir taşı için geçti. Dört taşın her birinde 12 taban örneği ve tepe noktası duruyor. Tümü zemine değiyor. Durgun su düzeyinin altında kalan 19 ve 2 taşın kimliği değişmedi. En büyük gömülme farkı vadide 4,10 mm, nehirde 8,16 mm. Hareketli suyun anlık tepeleri bu testin dışında.
- [Metal derinlik ölçümü](edges.tsv) iki açıdan yaklaşma, dört uzaklık ve geri dönüş içerir. Yakın 8 ölçümde derinlik tamponu birebir aynı. Uzak 16 ölçümün 12’sinde siluet değişmedi, 4’ünde birer piksel değişti. İç yüzey derinlikleri farklılaşabilir. `depth_diff` tüm değişen derinlik örneklerini, `silhouette_xor` ise dolu ve boş arasında değişen pikselleri sayar. İzole ölçümde dinamik gökyüzü, prob GI ve yerel yansıma kapalı. Diğer görüntü ve süre testlerinde varsayılan Quality kullanıldı.
- [Dört vadi açısında](depth.txt) üç güneş kademesinin tamamı ve göl yansımasında 4.878.720 derinlik örneği eşleşti. Gölge ve yansıma geçişleri sabit modellerin özgün geometrisini kullanır. Bu denetim nihai renk eşliği iddiası taşımaz.

## Vadideki gerçek maliyet

[Aynı çalıştırıcıyla](bench-build.txt) panel kapalıyken 32 ısınma karesinden sonra tur başına 180 kare. Önce tam, iki otomatik, tekrar tam. Her platform ve mod için 360 örnek, toplam 1.440 kare. Kamera, bitki LOD’u, rüzgâr ve su aynı. Zaman ölçümünde her iki mod da ek indisleri üretiyor. Ayrı GPU profil turları tablo sürelerine katılmadı. Cihaz adaptöre bağlıydı, pil %72 görünüyordu. Adaptör kapasitesi, arka plan yükü ve termal durum kontrol edilmedi.

| Platform | Tam → otomatik kare süresi | p95 | FPS | 16,67 ms içinde |
|---|---:|---:|---:|---:|
| Metal | 22,60 → 22,86 ms | 28,11 → 28,36 ms | 44,25 → 43,75 | 0 → 0 |
| WebGPU | 22,77 → 22,75 ms | 28,60 → 29,10 ms | 43,91 → 43,96 | 10 → 25 |

[A02 çalıştırıcısının](../contact/build.txt) aynı sahnedeki [iki ek turu](previous.txt) 22,92 ve 23,00 ms sürdü. Sürüm farkı ve turdan tura değişim aynı mertebede. [Özet](summary.tsv) · [Kare süreleri](timings.tsv) · [GPU aşamaları](stages.tsv) · [Tarayıcı](web.tsv)

İki platformda da [180 karelik sayaçlar](static.tsv) aynı. Yalnız LOD üretebilen malzeme parçaları sayılıyor. 6.905 kamera örneğinin 3.193’ü sadeleşti. Sabit parçalarda 232.829.695 üçgen yerine 225.553.747 üçgen çizildi. Çizim çağrıları 180’den 1.378’e çıktı. Güneşte 346.496.444 ve aynada 192.714.256 üçgen iki ayarda da aynı. [Arazi](terrain.tsv) ve [bitki](plants.tsv) ayrı. İlk GPU geometri aşaması Metal’de 7,00 → 6,83 ms, WebGPU’da 6,86 → 6,76 ms ölçüldü. Tek profil turuyla genel hız kazancı çıkaramayız.

### İlk açılış

Ek indis üretimi bu kez tam modelde kapalı. Her ortalama iki yeni süreç veya sayfadan gelir. Tarayıcı ve HTML açılışı hariçtir. Kurulumdaki değişkenliğin etkisini görmek için ilk kare ve toplamı ayrı okuyun.

| Platform | İlk kare, tam → otomatik | Kurulum dahil toplam | Tepe RSS |
|---|---:|---:|---:|
| [Metal](load.tsv) | 293,95 → 311,55 ms | 946,64 → 941,31 ms | 363,2 → 367,4 MiB |
| [WebGPU](web-load.tsv) | 543,80 → 564,15 ms | 679,00 → 691,55 ms | Ölçülmedi |

RSS tüm native süreç içindir. Salt GPU belleği veya yalıtılmış model boyutu olarak yorumlanamaz. M1 ya da UE5 sonucu bu deneyde yok.

## Kamera hareketinde fark

İki sahne, 37 kamera konumu, iki platform ve üç çekimle toplam 444 kare. Her platformda tam modeli önce otomatik seçimle, sonra ikinci bir tam model çekimiyle karşılaştırdık. [Oyun ve dosya özetleri](captures-build.txt) kayıt boyunca sabit kaldı. [Vadi rotası](valley-route.tsv) ve [otomobil rotası](car-route.tsv) iki platformda aynı komutlarla oynatıldı.

Ortalama mutlak renk farkı kanal başına 0–255 birimindedir. Hareket sütunu ardışık iki karedeki renk değişimlerinin iki çekim arasındaki ortalama mutlak farkıdır. Son sütun tek bir kanalda, herhangi bir pikselde görülen en büyük farktır. Ekran ortalaması, küçük nesnelerdeki değişimi olduğundan az gösterebilir.

| Sahne ve platform | Tam / otomatik | Tam / tam tekrar | Hareket, tam / otomatik | En büyük fark |
|---|---:|---:|---:|---:|
| Vadi · Metal | [0,004654](valley-metal.tsv) | [0,000541](valley-metal-repeat.tsv) | 0,008927 | 111 |
| Vadi · WebGPU | [0,005154](valley-web.tsv) | [0,001349](valley-web-repeat.tsv) | 0,009885 | 116 |
| Otomobil · Metal | [0,000065](car-metal.tsv) | [0,000008](car-metal-repeat.tsv) | 0,000126 | 41 |
| Otomobil · WebGPU | [0,000070](car-web.tsv) | [0,000006](car-web-repeat.tsv) | 0,000136 | 41 |

Otomobile yakın ilk karede en yüksek kanal farkı Metal’de 6, WebGPU’da 4. Tam modelin kendi tekrarında da sırasıyla 6 ve 4. Yakın renklerde sıfır fark bekleyen ilk deneme bu yüzden başarısız oldu. Renk testinde tam tekrarın ortalamasına 0,002 birim pay ve 32 basamağı aşan en fazla iki ek piksel tanıdık. Yakın derinlik ve geometri denetimlerinde tolerans sıfır. Bu sayılar proje içi regresyon eşikleridir.

Otomobilde 11–14. karelerde LOD uygulanan 13 parça 147.503 yerine 132.621 üçgen kullandı. 15. karede tam ayrıntıya dönüldü. Diğer parçalar sayaca dahil değil. [Otomobil tam](car-full-work.tsv) · [Otomobil otomatik](car-lod-work.tsv) · [Vadi tam](valley-full-work.tsv) · [Vadi otomatik](valley-lod-work.tsv)

Vadi turundaki 76.723.200 piksel örneğinden Metal’de 184, tarayıcıda 190 örnekte 32 basamaktan büyük fark ölçüldü. Aynı tam modeli yeniden çizerken de sırasıyla 15 ve 47 örnekte bu eşiği aştık. Geçişlerin her açı ve her glTF için görünmez olduğunu söyleyemeyiz. [Vadi özeti](valley-summary.tsv) ve [otomobil özeti](car-summary.tsv) iki platformun birbirine göre farkını da içerir. İlk üç satır Metal ile WebGPU’yu aynı ayarda karşılaştırır.

## Tekrarlama

macOS, Node 25, Rust ve deponun WebGPU test ortamını kullanın. Ölçüm sırasında başka ağır iş çalıştırmayın. `check-static` yeni klasör ister. Aşağıdaki örnekte ilk komut her seferinde boş bir klasör oluşturur.

```sh
mkdir -p .tools
dir=$(mktemp -d .tools/static-XXXXXX)
npm run build
cargo build --release --locked --bin luma-engine
LUMA_STONE_STREAMS="$dir/stone.bin" cargo test --release --locked --lib rigid_models_preserve_boundaries -- --nocapture
node scripts/check-static-contact.mjs "$dir/stone.bin"
cargo test --release --locked --lib static_lod_ -- --ignored --test-threads=1 --nocapture
node scripts/check-static.mjs "$dir/frames"
node scripts/valley-bench.mjs "$dir/bench" --static-lod
```

## Kaynaklar

[Doğa varlıkları](../../assets/nature/LICENSE.md) arasında Kless Gyzen’in Rock Moss Set 02 taşları bulunuyor. [Car Concept](../../assets/car/LICENSE.md) modeli ve dokuları Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/legalcode). Luma, [kaynak modelin](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) kırmızı boyasını seçti, malzeme ve UV’leri uyarladı, dokuları paketledi ve logoları kaldırdı. Otomatik çekimlerde uygun parçalar için geçici sadeleştirilmiş indisler üretildi. Yeni bağımlılık eklenmedi.
