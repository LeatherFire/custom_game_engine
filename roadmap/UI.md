# Luma arayüzleri

[UI16 · Bağlantılı şablonlar](#ui16--bağlantılı-nesne-şablonları) · [UI15 · Kurala göre seçim](#ui15--kurala-göre-seçim) · [UI14 · Kayıtlı seçimler](#ui14--kayıtlı-seçimler) · [UI13 · Görünürlük ve kilitler](#ui13--görünürlük-ve-seçim-kilitleri) · [UI12 · Çerçeve ve yalıtma](#ui12--çerçeveyle-seçim-ve-geçici-yalıtma) · [UI11 · Çoklu seçim](#ui11--çoklu-seçim) · [UI10 · Sahne kurma](#ui10--sahne-kurma-ve-çarpışma) · [UI08 · Kod](#ui08--native-kod-paneli) · [UI09 · Proje ve sahne](#ui09--proje-ve-sahne-işlemleri) · [A03 · Dağıtım](#a03--sahnede-kuralla-dağıtım) · [K06 · Görsel stil](#k06--kamerada-görsel-stil) · [K06 · Görsel stil](../output/styles/README.md) · [U06 · Girdiler](PARITY.md#u06--adlandırılmış-eylemler)

## UI16 · Bağlantılı nesne şablonları

Kullanıcı iki A seçeneğini onayladı. **İçerik → Şablonlar → + Seçimden** aynı projedeki sahnelerin paylaşabileceği `prefabs/<anahtar>.luma.prefab.json` kaynağını oluşturur. Sahne kendi nesnelerini ve son uygulanan sürümü tutar. Yerleştirme, tekil ve toplu güncelleme ile bağı koparma sahne geçmişine girer. Ana dosyayı değiştirmek için ayrıca **Kaynağa aktar → Kaynağı kaydet** gerekir.

**Değişiklikleri gör** yerel değişiklikleri, gelen alanları ve çakışmaları gösterir. Yerleşim ve çakışan yerel değer kalır. Kaynağı bulamayan sahne kayıtlı nesnelerle açılır. Kurallı dağıtım ve iç içe şablonlar, kamera, güneş ve kapalı sahnelere yazma kapsam dışındadır.

[Regent LX ve Sahne Atölyesi](../output/prefabs/README.md) · [Kullanım](../GUIDE.tr.md#bağlantılı-nesne-şablonları) · [Tasarım](../ARCHITECTURE.md#ui16--bağlantılı-nesne-şablonları) · [Kaynak incelemesi](TECH-WATCH.md#ui16--bağlantılı-nesne-şablonları)

### UI17 · Öneri · Proje genelinde şablon güncellemeleri

Şablonun hangi sahnelerde kullanıldığını, güncel olmayan örnekleri ve çakışmaları bir arada göster. Çok sahneli projelerde aynı incelemeyi elle tekrarlama yükünü azalt. Önce yalnızca raporlama veya seçilen belgelere toplu uygulama kapsamını kullanıcıyla belirle. Kapalı dosyalara yazma, kısmi başarısızlıkta kurtarma ve proje düzeyinde geri almayı ayrıca kararlaştır. UI16’nın açık belgeyi koruyan önizlemesi ve eksik kaynakta oyun davranışı devam etsin.

## UI15 · Kurala göre seçim

Kullanıcı iki A seçeneğini onayladı. **Yer imi → Kurallar** bölümünde tür, ad veya kimlik içinde geçen metin, üst nesne ve çarpışma durumu birlikte uygulanır. Önizleme sonuçları, seçilebilen sayıyı ve engelleri gösterir. **Seç** ve **Seçime ekle** açık belgeyi baştan değerlendirir. UI14 listeleri ve UI13 tercihleri korunur. Kayıtlar bu Mac’te proje ve sahneye özeldir.

[Regent LX ve Sahne Atölyesi deneyi](../output/rules/README.md) ile çoğaltma, geri alma, üst nesneye göre seçim, gizleme, kilit, kural düzenleme, yeniden açma ve silme sınandı. [Kullanım](../GUIDE.tr.md#kurala-göre-seçim) ve [teknik inceleme](TECH-WATCH.md#ui15--kurala-göre-seçim). Herhangi bir koşulu kabul etme, koşulu tersine çevirme ve ağaç üzerinde geçici vurgu bu sürümün dışında kaldı.

## UI14 · Kayıtlı seçimler

Kullanıcı bu Mac’te her proje ve sahne için ayrı saklamayı ve tam liste yönetimini seçti. **Sahne ağacı** aramasının yanındaki yer iminden seçime ad ver. Liste adına tıklamak seçimi geri çağırır. **+** ile mevcut seçime ekle. **…** ile adı ve üyeleri değiştir veya listeyi sil. Altı listeden itibaren adla arama açılır.

Farklı dallardaki nesneler üstlerini ve konumlarını korur. Gizli, kilitli, yalıtım dışında ve silinmiş üyeler ayrı görünür. Listeyi çağırmak bu engelleri kaldırmaz. Görünüm ayarlarını sıfırlamak listeleri korur. [Kullanım](../GUIDE.tr.md#kayıtlı-seçimler) ve [Metal deneyi](../output/sets/README.md).

## UI13 · Görünürlük ve seçim kilitleri

Kullanıcı bu Mac’te her proje ve sahne için ayrı hatırlamayı ve tek tıkla sıfırlamayı seçti. Sahne ağacındaki **göz** nesneyi ve alt dalı gizler. **Kilit** görünümü korur ve nesnenin seçilmesini engeller. Gizli bir nesnenin arkasına tıklanabilir. Kilitli bir yüzey arkadakini örtmeye ve yerleştirme hedefi olmaya devam eder. Üst nesneyi yeniden gösterince çocuğun kendi kilidi veya gizleme tercihi korunur.

**Görünüm** sütununun başındaki oklu sayaç iki ayarı birden temizler. Yalıtım sırasında yapılan değişiklikler geçicidir. Kişisel ayarlar oyun dosyalarına, geri alma geçmişine ve oyuncuya girmez. [Kullanım](../GUIDE.tr.md#görünürlük-ve-seçim-kilitleri) ve [Metal deneyi](../output/visibility/README.md).

## UI12 · Çerçeveyle seçim ve geçici yalıtma

UI11’in ardından kullanıcı alan seçimini ve yalıtmayı onayladı. [Regent LX ve Sahne Atölyesi](../output/area/README.md) aynı araçları kullanır. **B** ile çerçeve aracını açıp fareyle alanı belirle. Tamamı içinde kalan ve en az bir pikseli görünen nesneler seçilir. **Arkadakiler dahil** örtme koşulunu kaldırır. İki modda da sınırdan taşan araç, duvar veya zemin seçilmez. Görünen ışık simgesinin merkezi yeterlidir.

**I** seçilenleri ve çocuklarını geçici olarak yalıtır. Bu sırada başka bir nesne seçmek yalıtılan grubu değiştirmez. **Yalıtmayı bitir** önceki görünümü geri getirir. D1 dosyasına bir görünürlük alanı eklenmedi. [Kullanım](../GUIDE.tr.md#çerçeveyle-seçim-ve-yalıtma) ve [sınırlar](../output/area/README.md#sınırlar).

## UI11 · Çoklu seçim

UI10’dan gelen öneri onaylandı. [Sahne Atölyesi ve Regent LX](../output/selection/README.md) aynı D1 araçlarını kullanır. ⌘ ile tek tek ekle veya çıkar. Shift ile ağaçta görünen aralığı seç. Ağaçtaki seçim menüsü filtrelenmiş nesnelerin tamamını seçebilir. Üst ve alt nesneleri birlikte seçtiğinde yalnızca en üstteki seçili dallar ortak merkez etrafında dönüşür. Tek sürükleme tek geçmiş kaydıdır.

**Ayrıntılar** farklı değerleri çizgiyle, etkilenen nesne sayısını bölüm başlığında gösterir. Sayı girmek yerel bir alanı eşitler. Görünümde tutamacı çekmek ortak merkez üzerinden işler. Sağ tıkla gruplama, çoğaltma ve üst değiştirme sahneye yazılır. Oynatma ve stüdyo çıkışında seçim ve kaydedilmemiş belge geri gelir. [Kullanım](../GUIDE.tr.md#birden-çok-nesneyi-düzenleme).

## UI10 · Sahne kurma ve çarpışma

UI09’un devamında öncelik proje sahnesini düzenlemek. [Deneyde](../output/assembly/README.md) yeni bir küp yerleştirdik, kaydedip yeniden açtık ve Regent’i aynı küpe sürdük. Eski sahnelerde `body` verilmemiş görsel nesneler kendiliğinden birer engele dönüşmez. Yeni bir şeklin çarpışması yerleştirme sırasında belirlenir. Proje dışındaki motor örneklerinin kendi düzenleme kayıtları korunur.

- **İçerik** dosyaları klasör, arama, küçük resim, liste ve sahnede kullanım sayısıyla gösterir. Sürükleyerek yerleştir veya tıklayarak görüntünün ortasına ekle.
- **Sahne ağacı** Türkçe ve İngilizce ad, bileşen, dosya yolu ve çarpışma durumuna göre süzülür. Seçilen nesnenin **Ayrıntılar** sekmesi açılır. Sağ tık menüsü seçim, odak, yeniden adlandırma, kalıcı kimliği kopyalama ve nesne işlemlerini bir araya getirir.
- **Ayrıntılar** içindeki **Kapalı**, **Sabit** ve **Dinamik** seçimleri belgeyi değiştirir. 3B görünümdeki **Çarpışma** düğmesi yalnızca sınırların çizimini açar. Oynatma öncesindeki seçim ve düzenleme kamerası geri gelir.

## UI08 · Native kod paneli

B ve yerel dil hizmeti A onaylandı. **Kod**, proje kaynaklarını ve salt okunur motor örneklerini native pencerede açar. Kullanıcı dosyası açmak derleme başlatmaz. TS için projenin kaydedilmemiş tamponları yerel Node sürecinde TypeScript dil servisine, Rust için resmî rust-analyzer sürecine stdio ile verilir. [Kod yazma ve kısayollar](../output/workbench/README.md#kod-yazma) ile [hizmet denetimleri](../scripts/projects/language.test.mjs) iki dilde tamamlama ve tanıma gitmeyi gösterir. Kurulu dil servisi yoksa kaynak kodu yine düzenlenebilir. Bir web editörü, genel eklenti hostu veya yeni oyun bağımlılığı eklenmedi.

## UI09 · Proje ve sahne işlemleri

A seçildi. [Hazır sahneler](../output/workbench/scenes-1280.png) bağımsız projelerle yerleşik örnekleri ayırır. **Kod** ve **Girdiler** geçişleri belge ve oyun kimliğini birlikte korur. Sahne seçimi harf ve rakamlardan kaldırıldı. Açık projede [sahne seçici](../src/editor/panel/scenes.rs) başlıktan veya ⌘O ile açılır. `Game.json` listesini her açılışta yeniden okur. Sözcükle süzme, oklarla seçim ve Enter ile açma aynı geçiş denetimini kullanır. Açık sahneyi tekrar seçmek kaydedilmemiş değişiklikleri korur. Q W E R ile araç seçilir, F seçime odaklanır, ⌘F aramayı açar. Editörde görüntü seçenekleri menüde ve ayarlardadır. Kısayollar yazı alanlarını ve oynatılan sahneyi korur. D1 ağacı görünen satırları çizer. Modelin yüzeye bırakılması, seçilmesi ve geri alınması tek işlemdir. Kamera, içerik veya sahne değişiminde [bekleme](../src/editor/standby.rs) sonlanır. **Ayarlar → Kalite → Sürekli çizim** açıkken, oynatırken, stüdyoda, etkin ölçümde veya MCP paylaşımında bekleme yoktur.

## A03 · Sahnede kuralla dağıtım

Onaylanan A, editörde yeni bir D1 grubu hazırlar. [Dağıtım kılavuzunda](../output/workbench/README.md#kuraldan-harita-nesneleri-üretme) alan, çizgi, ağırlıklı modeller, engeller ve tohum anlatılır. Çalışma zamanında dağıtım grafiği çalıştırmak yerine önceden oluşturulan normal düğümlerin ortak model yüklemesini kullanır. Üst düğümde isteğe bağlı sürümlü kural, aday sırası, kalıcı kimlikler ve son çocuk sürümü vardır. Kural çocukları değiştirmeden kaldırılabilir. **Uygula** tek geri alma adımıdır. [Örnekleme](../src/editor/level/scatter/points.rs) ile [yüzey taraması](../src/editor_scatter.rs) editörde kalır.

## K06 · Kamerada görsel stil

A seçildi. D1 kamerasının **Ayrıntılar → Görsel stil** bölümünde standart, çizgi veya baskı görünümü seçilir. Kontur şiddeti, ton sayısı ve özel renk dizisi aynı belgeye kaydedilir. TS için `scene.camera({style: {preset:'line', contour:93, tones:7}})` alanlarını [konum ve hedefle birlikte](../output/styles/README.md#kendi-oyununa-ekle) kullan. Rust için [kamera ayarlarına](../scripts/pier/game.rs) karşılık gelir. Belge alanı yoksa standart görünüm korunur. Oyun arayüzü ayrı çizilir.

[Hazır sahneler → Rıhtım 07](../output/styles/README.md) aynı sokakta üç görünümü karşılaştırır. Bu seçenekler var olan son görüntü geçişinde çalışır. Kullanıcı tanımlı çizim kodu J02’de ayrıca değerlendirilir.

[UI06 · Kamera, araçlar ve düzenler](#ui06--gelişmiş-native-çalışma-alanı) · [UI05 · Nesne ve ışık](#ui05--nesne-ve-ışık-yerleştirme) · [UI04 · Çalışma alanı](#ui04--native-editör-çalışma-alanı) · [UI03 · Sahne düzenleme](#ui03--native-sahne-editörü)

[UI02 · Oyuncu arayüzü](#ui02--oyun-içi-menü-ve-göstergeler) · [UI01 · Native masaüstü editörü](#ui01--native-masaüstü-editörü) · [UI07 · Bağımsız proje sahneleri](#ui07--bağımsız-oyunun-sahnesini-düzenleme)

## UI04 · Native editör çalışma alanı

20 Aralık 2026 · [Çalışma alanı ve deneyler](../output/workspace/README.md) · [Teknoloji ve lisanslar](TECH-WATCH.md#ui04--native-editör-çalışma-alanı) · [İş ağacı](index.html#UI04)

`npm run editor` ile geliştirme sürümünü aç. `npm run editor:app` ayrı macOS uygulamasını hazırlar. Üst şeritteki **TR** ve **EN** seçenekleri [arayüz dilini](../src/editor/theme.rs) değiştirir. [macOS menü çubuğu](../src/editor/mac_menu.rs) **Sahne / Scene**, **Düzen / Edit**, **Görünüm / View**, **Pencere / Window** ve **Yardım / Help** komutlarını içerir. Kamera başlangıcına dönmek için **K**, yalnız 3B görünüme geçip geri dönmek için **U** kullan.

| Sekme | Kullanım |
|---|---|
| Sahne ağacı / Outliner | [Canlı sahnede](../src/editor_scene.rs) kamerayı, güneşi, nesneleri ve sesleri ara. Bir satırı seç. |
| Ayrıntılar / Details | [Seçilen nesnenin](../src/editor/inspect.rs) konumunu, dönüşünü ve ölçeğini düzenle. Kilitli öğeleri ve malzemeyi incele. |
| Dünya / World | Rüzgâr, sis, gökyüzü, yansıma ve diğer görüntü seçeneklerini değiştir. |
| İçerik / Content | [Sahneler / Scenes](../src/editor/content.rs) bölümündeki bir önizlemeyi tıklayarak sahneyi aç. **Modeller / Models** ve **Sesler / Audio** bölümlerinde GLB ve WAV dosyalarını ara. Izgara ve liste arasında geçiş yap. Dosya seçimi yol ve boyut bilgisini gösterir. |
| Çıktı günlüğü / Output log | Sahne geçişlerini, ayar değişikliklerini ve hataları izle. |
| Performans / Performance | Canlı önizlemenin kare hızını ve sahne bilgilerini incele. |

**İçerikte ara.** **⌘F** içerik tarayıcısının arama alanını odaklar. Sahne ararken Türkçe veya İngilizce ad kullanabilirsin. Örneğin `cam gecidi` ve `Pine Pass` aynı sahneyi bulur.

**Düzeni değiştir.** Sekme başlığını 3B alanın sol, sağ veya alt kenarına ya da mevcut bir sekme grubuna sürükle. Mavi alan bırakma hedefini gösterir. Sağ taraf iki gruba bölünebilir. Ayırıcıyı sürükleyip bırakarak boyutu değiştir. Kapattığın sekmeyi **Pencere / Window** menüsünden geri aç.

**Düzeni sakla.** [Yerleşim kaydı](../src/editor/dock.rs) dili, sekme gruplarını, etkin sekmeleri ve ayırıcı konumlarını `~/Library/Application Support/Luma/Editor/layout-v1.json` içinde tutar. Kayıt eksik veya geçersizse editör varsayılan düzenle açılır. **Pencere → Düzeni sıfırla / Window → Reset layout** dil tercihini korur.

**Kapsam.** UI04, UI01’in egui tabanlı native panelini genişletir. [UI02](#ui02--oyun-içi-menü-ve-göstergeler) oyunların kendi arayüzüdür. Nesne dönüşümlerini düzenleme, geri alma ve sahneyi kalıcı kimliklerle kaydetme [UI03](index.html#UI03) kapsamındadır. [J06](PROJECTS.md#j06--c-seçeneği-native-proje-yöneticisi) bağımsız projeleri oluşturup açan native proje yöneticisidir. Bu iki karar ayrı tutulur.

## UI03 · Native sahne editörü

**20 Aralık 2026 · Kullanıcı B’yi seçti.** [Metal deneyleri ve görüntüler](../output/editing/README.md) · [Teknoloji ve lisanslar](TECH-WATCH.md#ui03--native-sahne-editörü) · [Kayıt örneği](../output/editing/twins.json)

| Seçenek | İş akışı | Sınır |
|---|---|---|
| A · Oturum içinde düzenleme | Nesneyi görünümde seç, tutamaçla veya sayı girerek değiştir, geri al ve yinele. | Kapatınca düzenlemeler kaybolur. UI03’ün kalıcı kayıt hedefi açık kalır. |
| **B · Ayrı değişiklik dosyası** | A’ya kalıcı nesne kimliği ve projede ayrı kayıt ekle. TS veya Rust kaynaklarını değiştirmeden aynı düzeni yükle. Ajan ve editör ileride aynı değişiklikleri okuyabilir. | Oyun kodu değişirse kimliği ve kaynak sürümünü yeniden doğrula. Çelişkiyi kullanıcıya göster. Dinamik nesnelerin hangi anda düzenlenebileceğini belirle. |
| C · Tam sahne belgesi | Nesneler, bileşenler ve bağlantılar için ortak belgeyi ana kaynak yap. Oyun kodu bu belgeyi yüklesin. | Mevcut kodla oluşturulan sahnelerin geçişi, sürümleme ve iki dilin API tasarımı daha geniş bir karar gerektirir. |

### Sahneyi düzenle

1. **⌘O** ile hazır sahneleri aç. Düzenleme modunda oyun saati başlangıçta bekler. Kamera için görünümde boş bir yerden sürükle, tekerlekle yaklaş. Nesneyi doğrudan 3B görünümde veya ağaçta seç. Ayrıntılar bölümündeki numara aynı ada sahip nesneleri ayırır.
2. **Taşı**, **Döndür** veya **Ölçek** seç. Eksenleri veya dönüş halkalarını sürükle. Taşıma ve döndürme için **Dünya / Yerel** arasında geçiş yap. Ölçek nesnenin kendi eksenlerini kullanır. Ortadaki kare üç ekseni birlikte değiştirir. Sayı alanına tıkla veya değeri sürükle. Dönüşler derece cinsindendir.
3. **Düzen → Zemine Oturt** merkez altındaki ilk uygun yüzeye göre yüksekliği ayarlar. Eğimde tek nokta örneklenir. **Nesneyi Sıfırla** kaynak dönüşümüne döner. **Esc** süren sürüklemeyi iptal eder. **⌘Z** ve **⇧⌘Z** tamamlanan işlemi geri alır ve yineler. Metin düzenlerken bu kısayollar metne aittir.
4. **⌘S** ile kaydet. **⌘↩** ile oynat veya durdur. Durdurma kaydedilmiş başlangıç düzenini yeniden yükler. Oyunun sonraki güncellemeleri kendi nesnelerini hareket ettirebilir. Düzenleme geçmişi o oturuma aittir. Sahne değiştirme, yeniden başlatma, oynatma ve kapatma sırasında bekleyen değişiklik için kaydetme, vazgeçme ve iptal seçenekleri çıkar.

### Kaynak ve kayıt

Geliştirmede `.luma/edits/<sahne>.json`, paketli örneklerde `~/Library/Application Support/Luma/Editor/Samples/<sahne>.json` kullanılır. `LUMA_EDITOR_EDITS` ile dizin seçilebilir. Panel yerleşimi ayrı kalır. [Sürüm 1](../src/editor/edit.rs) yalnız değişen nesneleri saklar. Bir numara yalnız aynı sahne, aynı derlenmiş oyun ve eşleşen başlangıç özellikleri içinde geçerlidir. Her açılışta bütün kayıt doğrulanır. Geçersiz veya çakışan dosyayı editörün üzerine yazmasına izin verilmez. Çıktı günlüğündeki dosyayı yedekle ve kaynak sürümünü kontrol et. Başka bir örneği değiştirmek bile ortak `dist/game.js` özetini değiştirebilir. Otomatik taşıma yoktur.

Kutu, küre ve desteklenen statik modeller düzenlenir. Sabit fizik küresi her yönde aynı ölçekte kalır. Hareketli fizik gövdeleri, karakter, iskeletli animasyon, zemin, arazi ve su kilitlidir. Seçim özgün üçgenleri kullanır. Alfa kesimi, bitkide rüzgâr ve animasyonun son pozuyla bire bir isabet garantisi yoktur.

Bu sürüm editördeki hazır sahneleri ve önizlemeyi kapsar. Oyun kodunu veya dağıtılan oyuncuyu değiştirmez. Bağımsız projeleri [J06](PROJECTS.md#j06--c-seçeneği-native-proje-yöneticisi) açar. Ajanla yazma [AI04](index.html#AI04) için ayrı karar gerekir.

## UI07 · Bağımsız oyunun sahnesini düzenleme

**C, D1 ve P1 onaylandı, 28 Aralık 2026.** Kullanıcı [I02](INTERIORS.md) odasını şimdilik mevcut haliyle bıraktı. [UI03-B](#ui03--native-sahne-editörü) hazır sahnede yapılan değişiklikleri saklıyor. [İki Oda](../output/preview-3/rooms/README.md) kullanıcının kendi oyununa dönüştürebileceği bağımsız bir kopya. Örneğin editörde Bahçe Salonu’ndaki koltuğu taşırsan bu değişiklik İki Oda oyununa geçmiyor. UI07 ile gelen **Sahne Atölyesi** bu ilişkiyi bağımsız projede kurar. **Sahneyi düzenle / main** ile koltuğu taşı ve kaydet. Oyun açılırken kendi yerleşimini okur.

| Seçenek | Geliştiricinin yapacağı iş | Sınır |
|---|---|---|
| A · Tek yönlü dışa aktarım | Editörde seçtiği nesneler ve ışıklar için yeni bir TS veya Rust dosyası üretir. Çağrıyı kendi oyununa ekler. | Mevcut çağrılar yeterli. Üretilen kodda sonradan yapılan değişiklikler editöre dönmez. |
| B · Projeye ait isteğe bağlı sahne dosyası | Aynı yerleşimi editörde açar, değişiklikleri görür, kaydeder ve iki dilde aynı veriden yükler. Oyun kaynak dosyalarını kendisi yönetir. | Okuma sözleşmesi, varlık kimliği, geçerli sürüm ve oyun kodundaki çağrı ayrıca onay ister. İlk denemede sabit nesne, kamera, malzeme ve ışıkla sınırlı tutulabilir. |
| **C · Tam sahne belgesi** | UI03’te konuşulan tam belgeyle nesneler, üst-alt ilişkileri ve bileşenleri tek yerden yönetir. | Koddan yaratılan nesnelerin ömrü, davranışların bağlanması ve eski projelerin geçişi birlikte tasarlanır. |

**D1 ve P1.** Sürümlü `scenes/main.luma.scene.json` içinde kalıcı kimlikler, yerel dönüşümler ve bileşenler birlikte saklanır. TS `scene.load('main')`, Rust `Commands::load` kurulumda bağlar. Belgeyi kaldırmak o belgenin nesnelerini serbest bırakır. Kodla eklenenler kendi ömrünü sürdürür. Hareketleri ve oyun kurallarını TS veya Rust kodu yönetir. Eski oyunlara otomatik çağrı eklenmez. [Dosya, API ve kullanım](../scripts/scenes/README.md) · [İki dil, iki hedef ve üç satırlık değişiklik](../output/scenes/README.md) · [Dış mekân deneyi](VEHICLES.md) [Teknik inceleme](TECH-WATCH.md#ui07--düzenleme-ve-oyun-verisi)

### Kabul deneyi

1. Aynı koltuğu iki kez yerleştir, yalnız birini taşı. İki nesne aynı modeli kullanırken kendi kimliğini korusun. Bir nokta ve bir spot ışığında gölgeyi değiştir. Tek adımda geri al. Kaydet, kapat ve yeniden aç.
2. Kaydetmeden önce değişecek kayıtları göster. Başka bir program aynı dosyayı değiştirirse üzerine yazma. Adı değişen model, eksik harita, uyumsuz sürüm ve kimlik çakışması anlaşılır bir hata versin. Önceki geçerli dosya kalsın.
3. Oyunu her iki dilde paketle. Dört pakette dönüşümleri, kamera yönünü, gölgeleri, gerekli haritaları ve lisansları karşılaştır. TS ve Rust kaynaklarının özetleri değişmesin. İkinci deneyi iç mekân dışında yap.
4. AI02 ile yüklenen kaydı tanımla. Salt okunur AI03 sınırını koru. Ajanın yazması [AI04](index.html#AI04) için ayrı bir karardır.

**Sonuç.** [Sahne Atölyesi](../output/scenes/README.md) ve [Sürüş Pisti](../output/vehicles/README.md) aynı belgeyi iki dilde ve iki hedefte kullandı. İlk örnekte düzenleme üç satırda kaldı. İkincisinde teker bağlantısı değişikliği tek satırdı. [Kullanım](../scripts/scenes/README.md) ve [araç bileşeni](../scripts/vehicles/README.md) yeni şablonlara dahildir. UI03'ün önceki yan kayıtları ve kodla oluşturulan nesneler kendiliğinden proje belgesine dönüşmez.

**Araç bileşenleri.** [Regent LX](../scripts/vehicles/sedan/README.md) ile gövde panellerini, menteşe eksenlerini, üst modelleri ve göstergeleri aynı belge içinde düzenle. Projektör ve kamera ayarları yalnız stüdyoya aittir. Kesit ve çıplak şasi modları kurulumun geçici kopyasına uygulanır. Tam gövdede fren ve geri vites lambalarını ayrı dene. Durdurulduğunda seçili araç ve kaydedilmemiş ayarlar korunur.

## UI06 · Gelişmiş native çalışma alanı

27 Aralık 2026 · B onaylandı. Genişletme hazır sahneler ve editör ayarları için. Harici proje kodu ve oyuncu paketi aynı kalır. Bağımsız proje belgesinin düzenlenmesi UI07 kapsamındadır.

### Tasarım ve kullanım

Üçüncü bir yatay araç sırası küçük ekranda sahneyi daraltıyor. Sık kullanılan bakış ve hizalama araçları görünümün içinde yer alıyor. Düzenler, klavye kısayolları ve ayrıntılı tercihler macOS menüsünden ve araç çubuğundan açılan tek pencerede aranıyor. Yalnızca sayısal alanlarda eksene göre aynı hizada değerler kullan. Başlıklar, adlar, açıklamalar ve arama sola yaslanır.

```text
macOS     Proje    Düzen    Sahne    Görünüm    Pencere
Luma      Seçim ve dönüşüm     Geri al     Kaydet     Ayarlar
Sahne     Bakış               Oynat                   Paneller
┌────────────────────────────────────────────┬──────────────┐
│ Kamera ve hizalama                Eksenler │ Sahne ağacı  │
│                                            │ Arama, tür   │
│              Canlı Metal sahnesi           ├──────────────┤
│                                            │ Ayrıntılar   │
├────────────────────────────────────────────┤ Dönüşüm      │
│ İçerik      Çıktı günlüğü      Performans  │ Özellikler   │
└────────────────────────────────────────────┴──────────────┘
Çalışma modu       MCP paylaşım durumu         Ölçü ve süre
```

Grafit zemin `#16181C`, panel `#22252B`, alan `#191C21`, metin `#E9ECF2`, etkin araç `#6BB1FF`, uyarı `#FBBF6D`. Helvetica Neue ve kalın yüzü sistemde varsa kullanılır. Başlıklar 15–18 punto, araçlar ve etiketler 12–13 punto, ölçüler için sabit genişlikli rakamlar. Uygulama simgesinin mavi ve kehribar renkleri etkileşim ve değişiklik durumuna ayrılır. X, Y, Z renkleri sahne, tutamaç ve sayısal alanlarda tutarlı kalır.

Kabulde iki dilde dar ve geniş görünüm, klavye odağı, kayıt ve tekrar açma, tek hareketle geri alma, yanlış kimliği reddetme ve gerçek Metal görüntüsü kontrol edilir. Kamera kaydı, görünüm kılavuzu ve hassasiyet kişisel çalışma alanına aittir. Düzenleme kaydını veya `Game.json` dosyasını değiştirmezler.

### Kullanım ve sınırlar

- **⌘,** veya **Pencere → Editör Ayarları** altı sayfayı açar. **⌘K** bütün sayfalarda arar. `ışık`, `isik`, `light` ve `kamera konumu` ile dene. Bir sayı alanı veya arama kutusu odaktayken sahne kısayolları bekler. macOS menülerinin kendi tuşları korunur.
- **Bakış** · Sağ tuşla kaydır, sol sürüklemeyle dön, tekerlekle yaklaş. Eksen ucuna tıklamak o yönden bakar. Shift tersini seçer. **⇧F** ve ağaçta çift tıklama seçimi kadraja alır. Kameranın dünya konumu, hedefi, dikey görüş açısı, uzaklığı ve giriş duyarlılıkları sayısal ayarlanır. **⇧⌘1…4** bu sahne için bir bakış saklar. **⌘1…4** geri çağırır. **K** kaynak kameraya döner. Bakışlar kişiseldir.
- **Hizalama** · **⇧1…4** seçme, taşıma, döndürme ve ölçek araçlarını seçer. **⇧X** taşıma ve dönüşte dünya ile yerel eksenleri değiştirir. Üç adımı ayrı aç. Tutamaç ilk değerden itibaren adımlar. Sayı alanına tam değer girebilirsin. **⇧G** konumu dünya eksenlerinde taşıma adımına yuvarlar. **Option + yön tuşları** X ve Z, **Option + Page Up / Down** Y boyunca bir adım taşır. **Shift ile ikinci nesneye tıkla** ya da Hizalama sayfasında **Hedef seç** kullan. En yakın iki yönlendirilmiş sınır kutusu köşesi birleşir. Dönüş ve ölçek değişmez. Pahlı kutu, küre ve eğri yüzeyde gerçek üçgenler hâlâ ayrı olabilir. Modelin istediğin tekil köşesini seçme ve çakışmayı çözme yok.
- **Görünüm** · Izgaranın yüksekliği ve aralığı bağımsızdır. Kadraj oranı, üçler çizgisi, güvenli alan, merkez işareti, eksenler, ışık işareti, menzil ve seçim sınırları 3B görünüm üzerine çizilir. Derinlik sınamasına girmez. Oyuna ve AI03 görüntüsüne katılmaz. Spot çizgileri dış yarı açıyı ve yumuşak kenarı gösterir. Bir ışığın yüzeye ulaştığını veya gölge ürettiğini kanıtlamaz.
- **Adlandırma** · Düzenlenebilir seçime **F2** ile veya Ayrıntılar başlığındaki kaleme tıklayarak en fazla 64 karakterlik bir ad ver. **Enter** veya onay işareti uygular. **Esc** vazgeçer. Boş ad özgün etikete döner. **⌘S** ile birlikte kaydedilir. Özgün ad ve kimlik aranabilir kalır.
- **Işık** · [Sahne ağacındaki filtre](../output/studio/outliner/README.md) gölge alan, yer bekleyen, gölgesi kapatılmış ve etkin olmayan ışıkları ayrı gösterir. **6** nokta, **1** spot yüzü sayısıdır. Yeşil, yüzlerin bu karede korunduğunu, mavi, en az birinin yenilendiğini gösterir. **!** için atlas doludur veya kalan alan yetersizdir. **–** o karede aydınlatmaya katılmayan ışığı gösterir.
- **Nesne** · Sahne ağacında türe ve düzenlenebilirliğe göre süz, ada göre sırala. İki dil, dosya yolu ve kimlik birlikte aranır. Ayrıntılarda renk kutusuna tıkla veya sRGB kanallarını düzenle. Metalik ve pürüzlülük 0–1 arasındadır. Katı glTF’de bunlar özgün malzeme ile çarpılır. Bütün örnekleri etkileyen varlık değişikliği yapılmaz. Malzemeyi sıfırlama ile dönüşüm sıfırlama ayrıdır.
- **Kayıt** · Üç hazır panel düzenini değiştirip üç kişisel yuvaya kaydedebilirsin. Dil, en son yerleşim ve kişisel tercihler `~/Library/Application Support/Luma/Editor` altındadır. Çizim anahtarları oturumluk kalır. Kişisel dosyada geçersiz veya bilinmeyen veri olursa `preferences-v1.json` korunur. Bozuk dosyayı yedekledikten sonra ayrı bir klasörde dene. Kaynak sürümü değişmiş düzenlemeleri incelemeden başka sahneye taşıma.

[Metal doğrulaması](../output/studio/README.md) · [Deney betiği](../scripts/studio.mjs)

## UI05 · Nesne ve ışık yerleştirme

27 Aralık 2026 · B1 · [Yerleştirme ve kayıt deneyi](../output/placement/README.md)

**İçerik → Modeller** altında küp, küre, nokta ışığı ve spot ışığı kartları var. Birini ya da desteklenen bir GLB’yi sürükleyip 3B görünümde bırak. Geniş pencerede araç çubuğundan da ekleyebilirsin. Sahne ağacından ışığı seç, konumunu veya spotun yönünü değiştir. **Ayrıntılar** panelinde renk, şiddet, menzil, açı ve kenar yumuşaklığı düzenlenir. Ekranda ayrı ışık kimlikleri kullanılır.

**⌘D** seçimi çoğaltır. **⌘⌫** siler. **⌘Z** ve **⇧⌘Z** ekleme, silme, ışık ve dönüşüm işlemlerini birlikte izler. **⌘S** UI03 kaydını günceller. Eski sürüm 1 kayıtlarında yeni listelerin bulunmaması normaldir. Sabit içerikte bir varlık eksikse editör önce bunu bildirir. Diğer değişiklikler kısmen uygulanmaz.

**Sınırlar.** Bu araç hazır sahne düzenlemeleri içindir. Dışarıdan dosya bırakmak proje merkezinde oyun klasörü açar. Sahneye sürükleme içerik panelinden yapılır. İskeletli model, arazi ve su yüzeyi bu yolla çoğaltılmaz. [L09](INTERIORS.md) ile ayrıntılar panelinde **Gölge üret** sunulur. Seçilen ışığın etkinliği, saklanan veya yenilenen yüz sayısı ve 16 yüzün toplam kullanımı son çizimden okunur. Spot yönü seçildiğinde veya imleç işaretine geldiğinde gösterilir. [İki dilde kayıt](../output/local-shadows/README.md) yerleşimi gösterir.

### J06 · İki Oda şablonu

Proje merkezindeki dört şablondan [İki Oda](PROJECTS.md#j06--c-seçeneği-native-proje-yöneticisi) ile TypeScript veya Rust oyunu başlat. 640 mantıksal piksel genişliğinde bile dört kart tek sıraya sığar. Dar alanda kartın açıklaması üzerine gelince görünür. [Küçük pencerede](../output/preview-3/rooms/README.md) oyun adını ve klasörü aynı formda kaydırmadan değiştirebilirsin. **Hazır sahneler** içinden açılan odalar editörün kendi düzenleme kayıtlarını kullanmaya devam eder. Bağımsız projede hangi dosyaları değiştireceğini oyun klasöründeki iki dilli kılavuz gösterir.

### I01 · Nesneden dosyaya

**⌘B** veya **Ayrıntılar → İçerikte bul** aynı dosyanın doğru kartına gider. [İç mekânlar](../output/interiors/README.md) 27 parçayı ve iki boş odayı içerik paneline ekler. Odaların kartları içeriden çekilir. 11 eski örnekle toplam 40 modelin Metal önizlemesi, metre cinsinden boyutu ve üçgen sayısı var. Bu adım dosyayı gösterir. Düzenlemeler seçili örnekle sınırlı kalır. Yeni sahne kaydetme ve kullanıcı varlıklarını içe aktarma ayrı işlerdir.

## UI01 · Native masaüstü editörü

**14 Aralık 2026 · UI01 · egui onaylandı ve ilk Mac paneli teslim edildi**

[Çalışan panel ve ölçümler](../output/editor.md) · [İş ağacı](index.html#UI01) · [Kabul ölçütleri](../ROADMAP.md) · [Bağımlılık sonuçları](ui-native.tsv)

Editör yalnızca masaüstünde çalışacak. İlk hedef macOS ve Metal. WebGPU ve WASM ile aynı TypeScript oyununu tarayıcıda çalıştırma hedefi sürüyor. Web sürümüne veya oyuncuya dağıtılan Mac oyununa editör araçları eklenmeyecek. Oyun içi menüler ve göstergeler ayrı bir tasarım kararı.

**Karar A, egui.** Kamera, rüzgâr, sis, bulutlar ve FPS denetimleri Luma’nın mevcut Metal penceresine Rust ile çiziliyor. WebView gerekmiyor. Düğmeleri egui çizer. Apple’ın standart denetimlerini kullanmak istersek B daha uygun.

## Üç seçenek

| Seçenek | İlk panelde kazancımız | Tam editörde dikkat edeceğimiz konu |
|---|---|---|
| **A · Rust ve [egui](https://docs.rs/egui/0.32.3/egui/)** | Mevcut pencere, olay döngüsü ve GPU aygıtı korunur. Renkleri, yazı düzenini ve kontrolleri Luma’ya göre tasarlayabiliriz. | Sürüklenebilir sekmeler için [egui_dock](https://docs.rs/egui_dock/0.17.0/egui_dock/) gibi bir çözüm ayrıca değerlendirilebilir. Birden çok gerçek işletim sistemi penceresi, metin girişi ve erişilebilirlik ayrı testler ister. |
| **B · Apple [AppKit](https://developer.apple.com/documentation/appkit/nspanel)** | Mac’in kendi kontrollerini [objc2](https://docs.rs/objc2-app-kit/latest/objc2_app_kit/) ile Rust’tan çağırabiliriz. İlk panel için ayrı bir araç penceresi mümkün. | Ana iş parçacığı, pencere ömrü ve olay iletimi bize ait. [SwiftUI](https://developer.apple.com/documentation/swiftui/appkit-integration) eklenirse Rust ile Swift arasında bir bağlantı gerekir. Başka bir masaüstü sistemine geçişte arayüz ayrıca ele alınır. |
| **C · [Qt Widgets](https://doc.qt.io/qt-6/qdockwidget.html)** | Panelleri kenara sabitleme, ayırma ve taşıma hazır. | Tam editörün ilk aşamadan çok sayıda ayrılabilir pencereye ihtiyacı olursa güçlü aday. Qt ve Rust bağlantısı, Metal görünümünün pencereye yerleştirilmesi, paketleme ve [modül lisansları](https://doc.qt.io/qt-6/licensing.html) için ek çalışma gerekir. |

[GPUI](https://www.gpui.rs/) kendi pencere ve GPU çizim sistemini sunuyor. Luma’nın mevcut 3B görünümünü ona bağlamak için ek bir entegrasyon denemesi gerekir. [Iced 0.14’ün wgpu çizicisi](https://docs.rs/crate/iced_wgpu/0.14.0) wgpu 27 istiyor. Sıfırdan arayüz sistemi yazmak metin yerleşimi, odak, klavye, ölçekleme ve erişilebilirlik işlerini de üstlenmek anlamına gelir. İlk panel için bunları önermiyorum.

## Neden bu egui sürümü?

[egui 0.32.3](https://docs.rs/egui/0.32.3/egui/) ve [egui-winit 0.32.3](https://docs.rs/crate/egui-winit/0.32.3/source/Cargo.toml) ile [egui_wgpu_backend 0.35.0](https://docs.rs/crate/egui_wgpu_backend/0.35.0) mevcut winit 0.30.13 ve wgpu 26.0.1 ile eşleşiyor. Resmî [egui-wgpu 0.32.3](https://raw.githubusercontent.com/emilk/egui/0.32.3/Cargo.toml) wgpu 25, [0.33.3](https://docs.rs/crate/egui-wgpu/0.33.3) wgpu 27 istiyor. Farklı sürümlerin GPU aygıtı ve doku türleri doğrudan paylaşılamıyor.

Seçimin en önemli riski, eski bir egui sürümüne ve [topluluk çizicisine](https://github.com/hasenbanck/egui_wgpu_backend) bağımlılık. Çiziciye özgü kodu küçük bir modülde tutalım. Çekirdeğin wgpu sürümü ileride değişirse resmî bağlantıyı tekrar değerlendirelim. Bu karar yeni bir wgpu sürümüne geçişi kapsamıyor.

## Onay öncesindeki uyumluluk deneyi

Rust 1.93.1 ile Apple Silicon’da `32093af` kaynaklarını ayrı klasörlere kopyaladım. Her adayın bağımlılıklarını yalnızca macOS hedefinde, varsayılan olarak kapalı bir `editor` özelliğine bağladım. [Sonuç dosyası](ui-native.tsv) her hedefte eklenen paket ve sürümleri, özelliği değişen paketleri ve wgpu sürümlerini gösteriyor.

| Deneme | Mac editörü | Mac oyunu | WASM oyunu | Mac editöründe wgpu |
|---|---:|---:|---:|---|
| Mevcut proje | — | 113 | 84 | — |
| A · egui ve topluluk çizicisi | 127 | 113 | 84 | 26.0.1 |
| B · AppKit bağları | 113 | 113 | 84 | 26.0.1 |
| Resmî egui-wgpu 0.33.3 | 137 | 113 | 84 | 26.0.1 ve 27.0.1 |

Her sütunda Luma hariç benzersiz paket ve sürüm çiftleri sayıldı. `cargo tree --offline --edges normal,build --prefix none --format '{p}|{f}'` her iki hedefte normal ve `--features editor` seçeneğiyle çalıştırıldı. Mac oyununda ve web’de mevcut bağımlılıklar ile etkin özellikler aynı kaldı. Web’de özellik yanlışlıkla açılsa bile hiçbir editör paketi görünmedi. Bu sayılar FPS veya uygulama boyutunu ölçmez.

- A ve resmî çizici denemelerinde egui-winit varsayılan özellikleri kapalıydı. Gerçek sistem panosu ve VoiceOver desteği ayrıca sınanmalı. [AccessKit](https://docs.rs/egui/0.32.3/egui/#feature-flags) için entegrasyon gerekiyor. Editör paketinde [egui ve yazı tipi lisanslarını](https://github.com/emilk/egui/blob/0.32.3/crates/epaint_default_fonts/Cargo.toml) ve çizicinin lisans bildirimlerini [birlikte taşıyoruz](../scripts/mac/Editor-Licenses.txt).
- B denemesinde winit üzerinden zaten gelen objc2 0.5.3, objc2-app-kit ve objc2-foundation 0.2.2 kullanıldı. Panel, düğme, kaydırıcı, menü, metin alanı ve yerleşim özellikleri açıldı. İki paketin etkin özellikleri değişti. SwiftUI denenmedi.
- A ve B için `cargo check --locked --offline --release --bin luma-engine --features editor` geçti. Var olan motor ve aday bağımlılıklar kontrol edildi. Bu ön deneme yalnızca bağımlılık uyumunu kapsıyordu. Qt için belge incelemesi yapıldı.

[Önceki ortak UI deneyi](ui-dependencies.tsv) geçmiş karşılaştırma verisidir. Oradaki web paket sayıları eski varsayıma aittir.

## UI01 sırasındaki plan · 14 Aralık 2026

1. **UI01** · [Sahne paneli](../src/editor/panel.rs) ve [ölçümleri](../output/editor.md) hazır. `npm run editor:app` komutu masaüstü paketini oluşturur.
2. **W01 → W02** · Göl ve kıyı için yansıma, kırılma, sığlık ve dalga seçeneklerini birlikte seç. Ardından nehir, deniz ve okyanus aşamaları var.
3. **UI02 ve UI03** · Oyun içi menüler ilk oynanabilir örnekten önce ele alınacak. Native editörde nesne seçme, taşıma, geri alma ve kaydetme arazi aşamasında planlanacak.

## UI02 · Oyun içi menü ve göstergeler

20 Aralık 2026 · **C kapsamı, T1 ve P1 onaylandı.** [Deney sonuçları ve sınırlamalar](../output/ui/README.md) · [J01-B](PROJECTS.md) · [Plan](../ROADMAP.md)

U05 gezintisinde oyuncunun oyuna başlaması, duraklatması ve etkileşim ipucunu okuyabilmesi gerekecek. UI01 editör arayüzü masaüstünde kalır. Bu karar yalnız oyuncunun gördüğü arayüzle ilgilidir.

| Seçim | İlk kapsam | Bedeli |
|---|---|---|
| A · Sabit göstergeler | Başlık, sayı, kısa görev metni ve nişangâh | Menü, klavye odağı ve düğmeler ayrıca gerekir. |
| B · Küçük ortak oyun arayüzü | Aynı sahnede başlat, duraklat, devam et düğmeleri ile metin ve sayaç. TS ve Rust oyunları Metal ve WebGPU’da aynı davranışı alır. | Metin yerleşimi, giriş odağı ve oyun koduyla bağlantı çözülmeli. |
| **C · Genel arayüz sistemi** | Esnek yerleşim, tema, liste, denetim takımı, genişletilebilir bileşenler | İlk gezinti öncesi kapsam ve doğrulama maliyeti büyür. |

**Kullanıcı C’yi seçti.** Fener Rotası oyununda aynı `button` işlevi ana menüde, kaydırılabilir rota listesinde ve oyun sırasında düğme oluşturur. Her örneğin ayrı kimliği vardır. Tema bütün ekranlara uygulanır. Bileşenleri [TypeScript](../scripts/ui/demo.ts) veya [Rust](../scripts/ui/demo.rs) oyun kodunda birleştirebilirsin. [J06](PROJECTS.md) masaüstü proje yöneticisi olarak ayrı kalıyor.

### Yerleşim ve çizim kararı

| Seçim | Nasıl çalışır? | Bedeli |
|---|---|---|
| **T1 · Taffy ve egui** | Taffy 0.12.2 satır, sütun, sarma ve ızgaranın sınırlarını hesaplar. egui 0.32.3 ölçülen alanda metin ve denetimleri hazırlar. Mevcut egui_wgpu_backend 0.35.0 çizer. | Yeni bir yerleşim bağımlılığı gelir. Metnin ölçümü, satır kırılması ve kırpma iki aşamada uyuşmalı. |
| T2 · Yalnız egui ve mevcut çizicisi | egui yerleşimini, ızgarasını ve kaydırma alanlarını kullan. Karmaşık düzen kurallarını Luma’da tamamla. | Daha az bağımlılık. İç içe göreli boyutlar, sarma ve farklı enlerde hizalama için daha çok özel kod. |

**T1 seçildi.** [Yerleşim](../src/ui/paint/layout.rs) ve [çizim](../src/ui/paint.rs) Metal ve WebGPU’da aynı Rust kodunu kullanır. Oyuncu, arayüzü pozlama ve zamansal işlemlerden sonra tam çözünürlükteki 3B görüntünün üzerine çizer. wgpu 26 korunur. UI01 paneli ve önizlemeleri native editörde kalır. [Sürüm, lisans ve başlangıç ölçümleri](TECH-WATCH.md#ui02--oyuncu-arayüzü).

### Oyun API’si kararı

| Seçim | Oyun kodu | Bedeli |
|---|---|---|
| **P1 · Kalıcı bileşenler** | TS için `scene.ui`, Rust için `Commands::ui` ile sabit kimlikli bir ekran tanımla. Sayaç değişince yalnız değerini ilet. Düğme ve seçim eylemlerini kimlikleriyle topluca al. | Kimlik çakışması, silme, sıralama ve sıcak yenilemede odak kurallarını açıkça tanımlamak gerekir. |
| P2 · Her karede tanımlama | O an görülen menüyü oyun işlevi her karede tekrar tarif eder. | Küçük ekranlar kısa yazılır. Büyük listelerde tekrar hazırlanan veri ve dil geçişi maliyeti ölçülmeli. |

**P1 seçildi.** Kurulumda `mount` ile ekranı bir kez ekle. Sonraki karelerde yalnız değişen alanları gönder. [TypeScript](../ts/engine.ts) değişmeyen değerleri eler ve işlemleri diğer sahne komutlarıyla [tek pakette](../src/game/wire.rs) iletir. [Rust](../src/ui.rs) oyununda aynı işlemleri `Commands::ui()` üzerinden doğrudan çağır. İki dilde de oyun kodu egui veya Taffy türlerine ihtiyaç duymaz.

### Kendi oyununa başlangıç menüsü ekle

TypeScript projesinde `src/main.ts` içindeki `start(scene)` işlevine ekle.

```ts
const ui = scene.ui
ui.mount({ id: 'menu', kind: 'panel', modal: true, width: 320, children: [
  { id: 'play', kind: 'button', text: 'Başla' },
] })
ui.pause(true)
ui.onAction(({ id }) => {
  if (id === 'play') {
    ui.set('menu', { hidden: true })
    ui.pause(false)
  }
})
```

Rust projesinde `src/lib.rs` başına `use luma_engine::ui::{Action, Kind, Node};` ekle. Mevcut `impl Game for Island` içinde sahne kurulumunu ve `update` yöntemini koru.

```rust
fn start(&mut self, scene: &mut Commands) -> Result<(), String> {
    // Mevcut sahneyi burada kur.
    let mut ui = scene.ui();
    ui.mount(Node::new("menu", Kind::Panel).modal(true).width(320.).children([
        Node::new("play", Kind::Button).text("Başla"),
    ]));
    ui.pause(true);
    Ok(())
}

fn ui_action(&mut self, action: &Action, scene: &mut Commands) -> Result<(), String> {
    if action.id == "play" {
        let mut ui = scene.ui();
        ui.hidden("menu", true);
        ui.pause(false);
    }
    Ok(())
}
```

### Eylem, odak ve duraklatma

- [Giriş sistemi](../src/ui/input.rs) eylemleri oyun güncellemesinden önce `{id, value}` olarak iletir. Düğme 1, seçim kutusu 0 veya 1, kaydırıcı 0 ile 1 arasında bir değer gönderir. Yeni değeri oyun kabul ederse TS’de `ui.set(id, { value })`, Rust’ta `ui.value(&action.id, action.value)` çağır. Açık tema için `ui.theme('light')` veya `ui.theme(luma_engine::ui::Theme::Light)` kullan. Varsayılan tema koyudur.
- `modal: true` yalnız kök öğede kullanılabilir. En üstteki görünür pencere odağı tutar ve alttaki girişleri engeller. Kapanınca önceki geçerli odağa dönülür. Tab ve Shift+Tab ile gezin, Enter veya Boşluk ile seç. Kaydırıcıda sol ve sağ oklar değeri değiştirir.
- Oyunu durdurmak için ayrıca `pause(true)` çağır. Kurulumda çağırırsan ilk güncelleme de bekler. Oyun saati, `scene.onUpdate` ve `Game::update` dururken menü eylemleri çalışır. `pause(false)` oyunu sürdürür. TS’de `ui.paused` ile durumu okuyabilirsin.
- Görünür bir arayüz varken veya oyun duraklatıldığında Escape, `$escape` eylemi üretir. Hangi pencerenin kapanacağına oyun karar verir. Fener Rotası’nda önce Ayarlar kapanır. Oyun sırasında Escape veya **Duraklat** mola menüsünü açar. **Devam et** ya da Escape oyuna döndürür.

### Bileşenler ve sınırlar

- `panel`, `row`, `column`, `grid` ve `list` alt öğe alır. `heading`, `text`, `button`, `checkbox`, `slider` ve `progress` tekil öğelerdir. Kaydırılacak listeye `height` ver. Izgarada `columns` 1–32 arasında bir üst sınırdır. Dar alanda sütun sayısı azalır. Boyutlar mantıksal pikseldir.
- `set` yalnız `text`, `value`, `hidden` ve `disabled` alanlarını değiştirir. `remove(id)` öğeyi alt öğeleriyle kaldırır. Yapıyı değiştirmek için ilgili kökü kaldırıp yeniden ekle. TS sıcak yenilemesinde kalıcı oyun verisini `scene.state` içine yaz ve ekranı kurulumda bu veriden oluştur. Rust değişiklikleri yeniden derlenir.
- Kimlikler sahne boyunca benzersiz olmalı. Boş kimlik, başta veya sonda boşluk, denetim karakteri ve `$` öneki kabul edilmez. UTF-8 ile kimlik en çok 128, metin 8192 bayttır. Bir sahnede en çok 4096 öğe ve 32 katman, tek TS arayüz komutunda en çok 1 MiB JSON kullanılabilir.

### Fener Rotası’nı motor dışında çalıştır

Motor dizininde istediğin dilin komutunu çalıştır. [Kurucu](../scripts/ui/create.mjs) yeni veya boş bir dizine bağımsız J01 projesini ve fener modelini yerleştirir.

```sh
npm run ui:demo -- "../Fener TS" --lang ts
npm run ui:demo -- "../Fener Rust" --lang rust
```

Oluşan oyun dizinine geç. İlk komut Metal oyuncusunu, ikincisi WebGPU sürümünü açar. Her birini kapattıktan sonra sıradaki komutu çalıştır.

```sh
node luma.mjs run
node luma.mjs run --platform web
node luma.mjs diagnose --platform both
node luma.mjs package
```

**Ayarlar** içinde temayı, hızı ve sekiz rotadan birini seç. **Kapat** ve **Başla** ile oyuna geç. WASD ile bakır küreyi sürüp üç altın küpü topla. Sayaç ve ilerleme çubuğu her küpte güncellenir. Üçüncü küpte **Tekrar oyna** açılır.

[AI02](DIAGNOSTICS.md) TypeScript tanısında arayüz etkinken `displayed.inventory.ui` altında görünür öğelerin kimliğini, rolünü, kırpılmış sınırlarını ve odağı incele. `stale: true` ise ekrandaki kare önceki denemeden kalmıştır. Rust tanısı derleme ile sınırlıdır. Çalışan oyunun arayüzü için [iki hedefteki deney sonuçlarına](../output/ui/README.md) bak.

### Kabul deneyi

1. [J01](../output/projects/README.md) ile motor dışında TS ve Rust oyunları oluştur. Aynı oyun bileşenini iki ekranda kullan. Tema, kaydırılabilir liste, düğme, seçim kutusu ve kaydırıcıyı değiştir. Başlık, sayaç ve durum çubuğunu oyun verisine bağla. Motorun örnek listesine dokunma.
2. Metal ve WebGPU’da dar, geniş ve yeniden boyutlandırılan pencereleri, 1×, 1,5× ve 2× ölçeği karşılaştır. Türkçe metin, saydam kenarlar, kırpma ve tıklama alanlarını gerçek yüzeyde incele. Klavye ile gezinme ve görünür odak sınansın. Ekran okuyucu desteği ancak ayrıca doğrulanırsa raporlansın.
3. Menü tıklamasının [nesne seçimine](../output/picking/README.md) gitmediğini göster. Açılır pencerede odağı içeride tut, kapanınca önceki öğeye döndür. Escape, sürükleme, tekerlek, basılı WASD ve pencere odağı kaybını [eski giriş deneyleriyle](../output/input/README.md) birlikte sına.
4. Duraklatmada oyun güncellemesi, saat, fizik, animasyon ve kamera ilerlemesin. Sesin duraklatma ve sekme görünürlüğü kurallarını birlikte dene. Devam ederken basılı tuş veya birikmiş zaman sıçraması olmasın.
5. [AI02](DIAGNOSTICS.md) TS tanısında görünür öğe kimliğini, rolünü, sınırlarını ve odağı doğru kareye bağla. Hatalı sıcak yenilemede son sağlam arayüz korunsun. Rust tanısının mevcut derleme sınırını ayrıca belirt.
6. Aynı kamera ve kalitede arayüzsüz sürümü, gizli, sabit ve değişen ekranları karşılaştır. Görüntü, CPU/GPU süresi, kare başına iletilen baytlar ve dağıtım boyutunu hedef başına kaydet. [Paketleyicide](../scripts/projects/build.mjs) sadece onaylanan oyuncu bağımlılıklarını ve [lisanslarını](../scripts/projects/notices.mjs) taşı. Editör ve tanı özelliklerini dağıtımdan ayrı tut.
