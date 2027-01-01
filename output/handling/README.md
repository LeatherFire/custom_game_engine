# Regent LX · Kare süreleri, gölge ve direksiyon

[Editörü açma](../workbench/README.md) · [Araç galerisi](../vehicles/index.html#regent) · [Ölçümler](results.json) · [Denetim](../../scripts/vehicles/handling.mjs)

[H16 · Hareket ve gerçek Metal sunumu](h16/README.md) yeni ölçümleri, kalite denetimini ve açık kalan uzun beklemeleri içerir.

## Editör durduğunda

Düzenleme sırasında sahne, kamera, çözünürlük ve görüntü ayarları sabit kalınca editör aydınlatma, gökyüzü ve zamansal örnekleri tamamlar. Ardışık 64 karenin ardından son görüntüyü korur. Sayaç **Beklemede** yazar. Menünün, imlecin veya seçimin yenilenmesi tek başına 3B dünyayı yeniden çizmez. Kamera, sahne, ışık, ayar, pencere boyutu, yüklenen varlık veya sıcak yenileme görüntüyü değiştirirse çizim yeniden başlar.

**Ayarlar → Kalite → Sürekli çizim** ile beklemeyi kapatabilirsin. Oynat, hareketli stüdyo, açık MCP paylaşımı ve GPU ölçümü canlı kalır. Beklemede geçen süre hız ortalamasına girmez.

[Gerçek pencere kaydı](standby.json) ilk 65 çizimden sonra 2,256 saniye boyunca sıfır yeni 3B kare gösteriyor. Panel değişiminde hâlâ 65 kare vardı. Işık değiştiğinde ilk çizim 66, yeniden bekleme 130 oldu. Yerleştirme, kamerayı seçime taşıma, geri alma, sürekli çizime geçip dönme, oynatma ve durdurma da aynı deneye dahil. [Kod](../../src/editor/standby.rs) · [Senaryo](../../scripts/vehicles/editor-standby.mjs)

## Sürekli çizim açıkken

29 Aralık 2026, Apple M3 Pro, Metal, prizde, ölçüm sırasında pil yaklaşık %80. Sistem yükü yalıtılmadı. [Önce](before.json) 48ffb29 ve [sonra](after.json) aynı Regent LX projesini, damalı alanı, kamerayı ve **1920 × 972** görünümü kullandı. Quality, aynı çözünürlük, MetalFX kare üretimi ve ölçüm paneli kapalı. Bu tablodaki süre, uygulamanın iki sunum isteği arasında geçen süredir. Metal’in ekrana sunduğu kareler ayrıca ölçüldü. Kayıt sırası yeni sürüm, ardından eski sürüm. Her evrenin ilk 750 ms’si dışarıda. Odak kaybedilen turlar tabloya girmedi.

| Evre | FPS önce → sonra | p95 ms önce → sonra | En yavaş 32 karenin FPS’si¹ | 33,33 ms üzeri kare |
|---|---:|---:|---:|---:|
| Düzenleme | 90,91 → 119,69 | 17,62 → 9,40 | 79,70 → 112,22 | 2 → 0 |
| Stüdyo | 28,57 → 69,31 | 42,29 → 17,93 | 27,68 → 63,88 | 114 → 1 |
| Oynat, park | 63,84 → 109,52 | 23,05 → 16,68 | 60,93 → 74,16 | 0 → 0 |
| Gaz | 61,29 → 78,37 | 23,69 → 17,87 | 54,81 → 73,63 | 1 → 0 |
| Fren | 63,86 → 68,82 | 22,25 → 17,47 | 60,93 → 66,25 | 0 → 0 |
| Duruş | 64,50 → 112,80 | 23,04 → 16,34 | 55,50 → 85,60 | 1 → 0 |

¹ Birbirini izleyen 32 karelik en yavaş aralık. p95, karelerin %95’inin tamamlandığı süre. Tek bir eşlenmiş tur uzun süreli kararlılığı kanıtlamaz. Stüdyoda kalan en uzun kare **46,34 ms** sürdü. Sabit 120 FPS, M1 veya UE5 yakınlığı çıkarılamaz. [Bağımsız oyuncunun süreleri](../vehicles/regent/README.md) ayrı bir deney.

Duran şasinin çok küçük süspansiyon hareketleri görünür pozu sürekli değiştiriyordu. Stüdyoda GI veya yerel yansıma yenilemesi olan karelerin sayısı 179/179’dan 12/433’e indi. Stüdyo kendi geçici aracını önce dengeler. Fizik 120 Hz çalışır. Görsel karşılaştırma son çizilen pozu kullanır, küçük hareketler birikir. Araca bağlı kamera, aracın içinden alınan yerel çevre yansımasına aynı aracı yeniden çizmez. Ana görünüm, gölgeler, ekran uzayı yansıması ve çevre nesneleri korunur. Bu ölçüm birden çok düzeltmenin toplamıdır.

### Uzun hareketsiz çekim

[Sürekli çizimin açık olduğu 75 saniyelik kayıt](idle75.gz) ve [hesaplanan sonuç](results.json) uzun süreli düşüşün neden kısa testte görülmeyebileceğini gösteriyor. Isınma sonrasında 8.217 kare, 110,62 FPS, p95 14,58 ms. 32 kare 33,33 ms’yi aştı. Son iki saniyede biriken gecikmelerle en yavaş 32 karelik aralık 16,13 FPS oldu. En uzun 285,11 ms’nin yaklaşık 276 ms’si yüzeyi almadan önceki pencere işlemleri ve çizim yüzeyini bekleme toplamıydı. Pencere odaktaydı. Bu ilk kayıt ikisini ayıramaz. Başka bir uygulamayı neden olarak göstermez.

İkinci [105 saniyelik kayıtta](idle105.gz) yüzey beklemesini ayrı ölçtük. Isınmadan sonra 8.866 karede ortalama 85,31 FPS ve p95 20,80 ms. En yavaş 32 karede 10,27 FPS gördük. 33,33 ms’yi aşan 301 karenin 274’ünde yüzey beklemesi tek başına eşiği geçti. En uzun kare 239,45 ms, bunun 234,52 ms’si `get_current_texture`. Bu, GPU’nun önceki işlerini ve ekran sunumunu bekleyebilen bir çağrı.

| Kesit | Çizilen kare | Yüzey bekleme | Editör GPU sayacı | Diğer GPU sayaçları |
|---|---:|---:|---:|---:|
| 30–35 s | 600 | 3.945 ms | 3.973 ms | 1.040 ms |
| 40–45 s | 78 | 4.862 ms | 1.778 ms | 3.267 ms |
| 80–85 s | 579 | 3.680 ms | 3.989 ms | 920 ms |

[İsteğe bağlı sayaç örnekleri](idle105-activity.json) yaklaşık 200 ms aralıkla alındı. İşler çakışabilir. Süreleri birbirine eklemiyoruz. Örneklemenin kendisi de ek iş. Hangi uygulamanın sorumlu olduğunu veya yalnız dış yükün etkisini kanıtlamıyor. Başka işlem adı veya kimliği kaydedilmedi.

Ayrı [altı aşamalı çalıştırmada](profile.gz) [Metal zaman damgaları](passes.tsv.gz) ve [sayaçlar](profile-activity.json) birlikte açık. Isınma sonrası sürüşte 73,39 FPS, ortanca GPU zaman aralığı 13,40 ms. Son duruşta 12,92 FPS ve 50,17 ms. 2.890 karede 7 zaman damgası örneği eksik. Bu aralık, GPU’daki ilk ve son damga arasındaki süreyi gösterir. Başka GPU işi araya girebilir. Profillemenin kapalı olduğu ana karşılaştırmaya katmadık. **Beklemede** seçimi hareketsiz düzenlemede gereksiz çizimi kaldırır. Oynat veya sürekli çizimde uzun takılmalar hâlâ mümkün.

### Aynı testi ek ölçüm kapalıyken tekrarlama

[Güncel sürümde](repeat.gz) zaman damgası sorguları, ek GPU sayacı ve performans paneli kapalıydı. Pencere odaktaydı. Tabloda son sütun, yalnız yüzeyi beklerken 33,33 ms’yi aşan kare sayısını toplam geciken kare sayısına oranlıyor.

| Evre | Kare | FPS | p95 ms | En yavaş 32 karede FPS | Yüzey / geciken |
|---|---:|---:|---:|---:|---:|
| Düzenleme | 984 | 119,43 | 9,30 | 109,51 | 0 / 0 |
| Stüdyo | 292 | 46,48 | 42,50 | 14,14 | 17 / 17 |
| Oynat, park | 101 | 16,25 | 169,27 | 9,75 | 51 / 55 |
| Gaz | 49 | 9,28 | 239,93 | 7,64 | 43 / 45 |
| Fren | 28 | 8,50 | 272,23 | — | 27 / 27 |
| Duruş | 444 | 86,27 | 17,86 | 22,34 | 14 / 15 |

Fren evresi dört saniyeyi tamamladı. 33 karenin 28’i ısınma sonrasında kaldı. İlk değerlendirme her evre için 32 kare istediğinden kaydı reddetti. Aynı ham kaydı evrenin bitiş zamanını denetleyerek tekrar okuduk. Yetersiz örnekte 32 karelik değer boş kalır. [Ayrı 105 saniyelik düzenlemede](repeat-idle.gz) 9.257 karede 88,85 FPS, p95 17,52 ms, en yavaş 32 karede 11,93 FPS ve 273 / 314 yüzey beklemesi görüldü.

Bu ikinci tur, ilk kısa ölçümdeki hızların korunmadığını gösteriyor. Yüzey beklerken geçirilen süreyi azaltmadan yalnız işlemci tarafındaki hazırlığı hızlandırmak bu düşüşleri gidermez. Aynı sınırın bağımsız oyuncuda da görülebildiğini [damalı alandaki dört koşuda](../vehicles/regent/README.md#canlı-ölçüm) izleyebilirsin. Orada yalnız güncelleme aralıkları ölçüldü.

### Editörde tek bir kareyi inceleme

Alttaki **Performans** sekmesinden **Grafiği tut** düğmesini seç. Çizim ve güncel sayaç sürer. Üzerinde gezdiğin sütun bir karenin yüzey bekleme süresini, hazırlık ve sunumunu, diğer pencere işlerini ayrı gösterir. İşaretçi grafik dışındayken en uzun sütun seçilir. **Canlıya dön** grafiği tekrar akıtır. [Türkçe](timing-tr.png) · [English](timing-en.png)

Bu görüntülerdeki sabit grafik, [tekrarın](repeat-idle.gz) 1.582–1.821 numaralı karelerini içeriyor. Çekim sırasındaki boşta bekleme işlemi değerlere katılmadı. 240 karenin 88’i 33,33 ms’yi aştı. p95 135,99 ms. 221,24 ms süren en uzun karenin 212,38 ms’si yüzey bekleme, 8,75 ms’si hazırlık ve sunum, 0,11 ms’si diğer işlemlerdi. GPU görevleri bu sürelerle örtüşebilir. [Denetim](../../scripts/vehicles/handling.mjs) grafiğin sayısal değerlerini aynı ham karelerden tekrar hesaplar.

### Metal’in bildirdiği sunum zamanları

[Altı aşama](display.gz) ve [105 saniye sürekli çizim](display-idle.gz) için aynı pencere boyutunda ayrı bir Metal ikilisi çalıştı. [Ölçüm kodu](../../scripts/live/build-metal.mjs) seçili çizim yüzeyinin sunum zamanını geri çağrıyla okur. Eksik kayıt yok. Sıfır zamanlı yüzeyler gösterilmiş sayılmaz. Hız, ilk ve son geçerli sunum arasındaki aralık sayısından hesaplanır. Bir önceki bölümdeki editör sayacı uygulamanın hızını gösterir. Burada ekranın yenilenmesini beklerken biriken gecikme de görünür.

| Evre | Gösterilen | Sunulmadan bırakılan | FPS | En yavaş 32 aralıkta FPS | En uzun aralık | 50 ms üzeri |
|---|---:|---:|---:|---:|---:|---:|
| Düzenleme | 880 | 0 | 114,53 | 98,46 | 25,00 ms | 0 |
| Stüdyo | 398 | 0 | 63,78 | 58,18 | 33,33 ms | 0 |
| Oynat, park | 672 | 0 | 107,79 | 73,85 | 25,00 ms | 0 |
| Gaz | 374 | 2 | 71,10 | 57,31 | 41,67 ms | 0 |
| Fren | 236 | 0 | 72,68 | 60,00 | 125,00 ms | 1 |
| Duruş | 610 | 0 | 116,37 | 91,43 | 25,00 ms | 0 |
| Uzun düzenleme | 9.062 | 7 | 87,48 | 10,61 | 233,33 ms | 211 |

Uzun koşuda ortanca aralık 8,33 ms olmasına rağmen ilk 40 saniye boyunca tekrarlanan boşluklar var. 15–20 saniye arasında 62 görüntü, 40–45 saniye arasında 581 görüntü sunuldu. Kamera hiç hareket etmedi. Bir aygıtta tek deneme, kalıcı performans veya belirli bir arka plan uygulaması hakkında sonuca varmak için yeterli değil. [Hesaplama](../../scripts/vehicles/editor-live.mjs) 30 Hz eşiğinde bir mikrosaniyelik yuvarlamayı gözetir. Ölçüm ikilisi oyuncuya veya editör paketine girmez.

### İki veya üç Metal yüzeyi

[Ham kayıtlar](drawables.gz) aynı M3 Pro, 1920 × 972 görünüm, aynı Metal ikilisi ve tam kalite ayarlarıyla sekiz çalıştırma içeriyor. [Deney](../../scripts/vehicles/drawables.mjs) her çiftte sırayı tersine çevirdi. Üretim ayarı üç yüzey. Regent LX için altı evre arasından gaz verilen bölümü, Sürüş Pisti için düzenlemede sürekli çizimi gösteriyoruz. **Gönderimden ekrana** sütunu, uygulama kareyi teslim ettikten sonra Metal’in bildirdiği görüntüleme anına kadar geçen sürenin ortancasıdır. Farenin toplam gecikmesini ölçmez.

| Sıra | Sahne | Yüzey | Sunulan FPS | En yavaş 32 | En uzun boşluk | 50 ms üstü | Gönderimden ekrana |
|---|---|---:|---:|---:|---:|---:|---:|
| 1 | Regent · Gaz | 3 | 71,47 | 62,95 | 41,67 ms | 0 | 34,89 ms |
| 2 | Regent · Gaz | 2 | 44,88 | 40,42 | 33,33 ms | 0 | 35,48 ms |
| 3 | Pist · Düzenleme | 2 | 40,08 | 8,32 | 537,50 ms | 110 | 29,78 ms |
| 4 | Pist · Düzenleme | 3 | 88,91 | 11,07 | 325,00 ms | 36 | 30,02 ms |
| 5 | Regent · Gaz | 2 | 27,72 | 15,27 | 516,67 ms | 16 | 34,48 ms |
| 6 | Regent · Gaz | 3 | 72,31 | 60,95 | 25,00 ms | 0 | 35,35 ms |
| 7 | Pist · Düzenleme | 3 | 38,52 | 7,29 | 833,33 ms | 182 | 37,03 ms |
| 8 | Pist · Düzenleme | 2 | 59,04 | 38,59 | 208,33 ms | 3 | 29,70 ms |

İlk çiftte Regent’in gaz evresinde üç yüzeyle fark 26,59 FPS, ikinci çiftte 44,59 FPS oldu. Pistte iki yüzey de üç yüzey de zaman zaman takıldı. Tek bir ayarın iki projedeki uzun boşlukları giderdiğine dair kanıt yok. Üç yüzeyi koruduk. Güç kaynağı bağlıydı. Diğer işlem yükü ve ısıl durum eşitlenmedi. H16 açık.

Her pist turu en az 47 saniye sürdü. İlk tam kare bazen 750 ms ısınma eşiğini geçti. İlk denetim, ısınma sonrası en az 46 saniye istediği için iki kaydı reddetti. Şimdi toplam süre ve bütün kare aralıklarının eksiksizliği denetleniyor. Aynı ham kayıtlarda ısınmadan sonra 45,89–46,18 saniye kaldı. Yedinci koşuda iki yüzeye aynı sunum zamanı geldi. Bu an yalnız bir kez sayıldı. Bütün süreler ve gösterilmeyen kareler [sonuç dosyasında](results.json) `pools` altında.

## Fareyle bakış

[Dokuz saniyelik Metal kaydı](drag/orbit.mp4) takip, sürücü ve stüdyo açılarını üçer saniye gösterir. Her bölümde 90 ardışık editör karesi var. Karşılaştırma için 30 FPS hızında kodlandı. Canlı ölçümler yukarıdaki tablolarda. `npm run vehicle:look -- REGENT_PROJESİ YENİ_DİZİN` yeni bir kayıt alır. `npm run vehicle:look -- --check` kayıtlı filmin biçimini ve dokuz karesini PNG’lerle karşılaştırır.

| Kamera | Başlangıç | 240 piksel sağa | Başka noktadan geri sürükle | Yönü, eğimi ve yakınlığı sıfırla |
|---|---|---|---|---|
| Takip | [Düz](drag/chase-start.png) | [Yan](drag/chase-look.png) | [Dönüş](drag/chase-return.png) | [Ortala](drag/chase-reset.png) |
| Kabin | [Düz](drag/seat-start.png) | [Yolcu tarafı](drag/seat-look.png) | [Dönüş](drag/seat-return.png) | [Ortala](drag/seat-reset.png) |
| Stüdyo | [Ön çapraz](drag/studio-start.png) | [Ön](drag/studio-look.png) | [Dönüş](drag/studio-return.png) | [Ortala](drag/studio-reset.png) |

Fare hareketi fiziksel piksellerle birikir. Eski kamera bu değeri doğrudan radyan kabul ediyordu. Artık [araç denetleyicisi](../../src/editor/level/vehicle/look.rs) varsayılan hassasiyette 320 pikseli bir radyan olarak uygular. 10 piksel yaklaşık 1,79°, 240 piksel yaklaşık 42,97° yapar. Sürükleme süresi veya o sırada üretilen kare sayısı bu açıyı belirlemez. **Ayrıntılar → Ortala** bakışı, yüksekliği ve yakınlığı sıfırlar. Seçilen kamera, aracın hızı ve basılı gaz korunur. **Aracı sıfırla** aracın konumunu da değiştirir.

[Metal deneyi](../../src/editor/level/tests/panels.rs) her görünümde 128 kare çizdi. Son bölümde 80 piksel yatay, 40 piksel dikey hareket ve yakınlaştırma verildi. Görüşü ortaladıktan sonra iki sürüşte de araç 7,62 m/s hıza ulaştı. 120, 30, 47 ve 60 Hz aralıkları dönüşümlü verildi. Sürüşlerde gaz basılı kaldı. Programlı işaretçi olayları görüntü alanının sağ sınırını aşar. Tuşu bırakınca imleç başka bir noktaya taşınır ve hareket tersine çevrilir. Kamera yönü her karede beklenen yatay açıyla karşılaştırıldı. [En büyük sapma](drag/drag.json) takip ve stüdyoda 0,001° altında, kabinde 0,056° altında. Kayıt fiziksel fareyle yapılmadı. [Paketlenmiş web oyunları](../workbench/README.md#tuşları-ve-kumandayı-değiştirme) ayrıca sınanır.

[İkinci denemede](standby.json) `W` basılıyken imleci sağ panele kadar götürdük. Fareyi bırakıp başka yerden yeniden tutmak açıyı değiştirmedi. Üst çubuktaki kamera simgesine (**Kamerayı sıfırla**) tıklayınca araç ilerlerken bakış düzeldi. Aynı işlem **Ayrıntılar** içindeki kamera listesinin yanındaki **Ortala** düğmesiyle de yapılabilir. Bu adımlarda hız 0,92 m/s'den 1,74 m/s'ye yükseldi.

### Tam dönüşte uzun kareler

[Metal kaydının](repeat.gz) gaz ve fren bölümünden yüzey alma anları arasındaki [128 aralığı](drag/intervals.json) çıkardık. [Editör deneyi](../../src/editor/level/tests/turning.rs) aynı sürelerde W+A veya W+D basılıyken fareyi 240 piksel sürükler, bırakır, başka noktadan tutar ve ters yönde sürükler. Ölçümler her karede çizilen şasiye göredir. Bu defa yönü sürekli değişen otomobil neredeyse tam tur attı.

| Kamera | W+A | W+D | En büyük yatay açı hatası | En büyük göz konumu hatası |
|---|---|---|---:|---:|
| Takip | [Sola](drag/turn-chase-left.png) | [Sağa](drag/turn-chase-right.png) | 0,000017° | 0,0022 mm |
| Sürücü | [Sola](drag/turn-seat-left.png) | [Sağa](drag/turn-seat-right.png) | 0,000053° | 0,0006 mm |

[Dört tekrarda](drag/turning.json) araç yaklaşık 353° döndü. Son hız 25,22 km/sa. Önceki karedeki ileri yönde ölçülen gerileme 0 metre, en uzun ilerleme 70,01 cm oldu. Açı ve konum sütunları ölçülen en büyük sapmanın yukarı yuvarlanmış sınırlarıdır.

Aralıklar 7,958–271,038 ms arasında. 38 tanesi 100 ms’yi aştı. [Ana döngü](../../src/main.rs) kare başına en fazla 100 ms ilerlettiği için 10,145 saniyelik kayıtta simülasyona 7,053 saniye verildi. Kamera ve aracın birbirine göre tutarlı kalması, ekrana seyrek gelen karelerdeki atlamayı gidermez. Bu tekrar fiziksel fare veya yeni bir canlı FPS ölçümü içermiyor.

## Hareket ve fren

[![Sabit açıklık ve düz zeminde hareket](f183.png)](f183.png)

| Fren basılı, araç durmuş | Fren bırakılmış |
|---|---|
| [![Fren açık](f297.png)](f297.png) | [![Fren kapalı](f350.png)](f350.png) |

Değişken kare süreli [çevrimdışı deney](../../examples/drive_quality.rs) yakınlaştırma ve damalı zeminin etkisini ayırmak için 1280 × 720, 44° ve düz gri yüzey kullanır. [Filtre öncesi](floor0.gz) ve [sonrası](floor3.gz) aynı altı bölgenin 146 karedeki 8 bit yeşil kanalıdır. Bunlar üstteki canlı FPS deneyiyle farklı karşılaştırmalardır. [Bölge ve zaman sınırları](../../scripts/vehicles/shadow-motion.mjs) sabittir.

- Hareket sırasında ardışık piksellerin ortalama mutlak farkı lastik temasında 3,485 → 2,008, kuyruk gölgesinde 5,954 → 3,945 ve yan kenarda 2,173 → 0,955 oldu. Var olan PCSS örneklerinin konumu ve yakın güneş katmanının kamera bağlantısı dengelendi. Hareketle gelen gerçek piksel değişimi de bu ölçüme girer. Tüm gölge titreşimi bitmiş sayılmaz.
- Yeni sürümde durmuş aracın arka boya ortalaması fren basılıyken 93,832, bırakınca 93,945. Lamba 69,979 → 25,022. Fren lambası değişirken bu bölgede gözle görülür bir boya açılması ölçülmedi. Kamera ve pozlama değişirse malzemenin yansıması değişebilir.
- Araca bağlı dış kamera `horizon: true` ile çizilen gövdenin konumunu ve yatay yönünü kullanır. Yalpa ve öne eğilme kabin ve tekerlek çekimlerinde korunur. Oyun bir önceki hızdan konum tahmini yapmaz.

## Gaz ve yönü birlikte tutma

[18 koşul](turns.json) · [Koşucu](../../scripts/vehicles/turns.mjs) · [Lastik kuvveti](../../src/physics/vehicle/tire.rs)

Üç araç × sağ ve sol tam direksiyon × 0, 5, 10 saniyelik düz hızlanma. Her seferinde gaz ve yön 30 saniye boyunca birlikte tutuldu. Düz alanda eski ayarların aynısı kullanıldı, çarpışma hasarı kapalıydı. İlk 5 saniyeden sonra 30 Hz örneklerde ölçülen en düşük ileri hızlar aşağıda. Aynı komutlar 30, 60 ve 120 Hz sunum aralıklarıyla işlendi. Yerel ve WASM çalıştırmalarında her hedef kendi üç hızında da aynı hareket kaydını verdi.

| Araç | Önce km/sa | Sonra km/sa |
|---|---:|---:|
| Regent LX | 8,17 | 25,22 |
| Vela GT | 4,22 | 24,74 |
| Kora 4×4 | 39,97 | 24,34 |

Kora eskiden yüksek hızla virajın dışına taşıyordu. Düşen hızla birlikte daha dar dönebildi. Çekiş denetimi, gaz verirken yön değiştirmek için gereken yanal tutuşu ayırır. Direksiyon komutunu kesmez. Yeni 18 koşulda ölçülen geriye doğru en büyük adım milimetre hassasiyetinde sıfırdı. Bozuk zemin, farklı lastikler ve kapalı çekiş denetimi için ayrı deneme gerekir.

## Tekrarlama

Önce `npm run sedan:demo -- .tools/regent-deney` ile yeni bir proje oluştur. Çıktı klasörlerini boş bırak ve çalışırken editör odağını koru. Aşağıdaki işlemleri sırayla çalıştır.

```sh
npm run vehicle:editor-live -- .tools/regent-deney .tools/kareler
npm run vehicle:standby -- .tools/regent-deney .tools/bekleme
npm run vehicle:editor-live -- .tools/regent-deney .tools/uzun --idle 75
npm run vehicle:editor-live -- .tools/regent-deney .tools/yuzey --idle 105 --activity
npm run vehicle:editor-live -- .tools/regent-deney .tools/damgalar --profile --activity
npm run vehicle:display-build
npm run vehicle:demo -- .tools/pist-deney
node scripts/vehicles/drawables.mjs .tools/regent-deney .tools/pist-deney .tools/kuyruk
npm run vehicle:editor-live -- .tools/regent-deney .tools/sunum --binary .tools/h01/luma-drive
npm run vehicle:editor-live -- .tools/regent-deney .tools/sunum-uzun --binary .tools/h01/luma-drive --idle 105
npm run vehicle:look -- .tools/regent-deney .tools/bakis
npm run vehicle:look -- --check
gzip -dc output/handling/repeat-idle.gz > .tools/kare-kaydi.json
LUMA_VEHICLE_TIMING="$PWD/.tools/kare-kaydi.json" LUMA_VEHICLE_TEST_PROJECT="$PWD/.tools/regent-deney" LUMA_VEHICLE_CAPTURE="$PWD/.tools/grafik" cargo test --locked --release --features editor,diagnostics,audio-check --bin luma-engine timing_history_with_metal -- --ignored --nocapture --test-threads=1
node scripts/vehicles/turns.mjs .tools/donus
cargo build --release --locked --features editor,diagnostics,audio-check --example drive_quality
(cd .tools/regent-deney && ../../target/release/examples/drive_quality ../golge --plain)
node scripts/vehicles/shadow-motion.mjs .tools/golge
node scripts/vehicles/handling.mjs
```

Eski ikiliyle eşlemek için `turns.mjs` sonuna eski `physics_steps` yolunu ekle. Canlı karşılaştırmada `--binary` ile yalnız ölçüm kodu eklenmiş önceki editörü kullan. Ham kareleri sakla ve değerlendirmeden önce iki sürümün belge, ayar ve görünüm boyutunu değişmeden koruduğunu denetle. Son komut depodaki anlık kayıtları tekrar değerlendirir.
