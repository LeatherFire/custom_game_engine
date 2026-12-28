# AI02 · Hata hangi sürüme ait?

26 Aralık 2026 · B onaylandı ve uygulandı · [Deney](../output/diagnostics/index.html) · [Komutlar ve ölçümler](../output/diagnostics/README.md) · [Yol haritası](../ROADMAP.md)

Bir doku eksikken oyun kalan nesneleri çizebilir. Hatalı bir güncellemeden sonra ekrandaki görüntü daha önceki bir denemeden gelebilir. İnsan ve ajan hangi dosya ile hangi görüntünün birbirine ait olduğunu anlayabilmeli.

| Seçim | Kazanım | Sınır |
|---|---|---|
| A · Günlük | Dosya, satır ve hata kodları terminalden izlenir. | Ekrandaki sürüm belirsiz kalabilir. |
| **B · Yerel durum raporu** | Son deneme, görüntü, son eksiksiz kare, canlı nesneler ve model raporu birlikte okunur. | Ayrı geliştirme oturumu. Oyuncunun o anki penceresine bağlanmaz. |
| C · Canlı sorgu | Ajan bir araçla ihtiyacı olan veriyi isteyebilir. | AI03 için erişim sınırları, mimari ve kütüphane kararı gerekir. |

## Proje belgeleri ve sürüş

28 Aralık 2026 · [UI07](../output/scenes/README.md) ile deneme özeti sahne dosyalarının yollarını ve içerik özetlerini de içerir. Ekrandaki kare için `displayed.inventory.documents` altında her belge örneği, kalıcı düğüm kimliği, üst kimlik ve çalışma zamanı nesne, ışık ve araç bağları yer alır. Kalıcı kimliği sakla. Aynı belge birden fazla yüklenirse `instance` ile ayır. Eski sürümlerde bu alanlar olmayabilir.

[R03](../output/vehicles/README.md) için `displayed.inventory.vehicles` son fizik adımındaki durumu taşır. Her tekerde temas, yük, yay hareketi, kayma, tork ve sürüş yardımcılarını oku. [AI03](../scripts/mcp/README.md#find-a-wheel-by-its-scene-id) aynı karedeki `nodes` ve `vehicles` gruplarına yalnız okuma erişimi sağlar. Oyun kodunu çalıştırmaz, direksiyon girdisi vermez ve sahneyi kaydetmez. Yeni bir belge veya araç stüdyosuna geçince canlı paylaşım kapanır.

[Regent LX](../scripts/vehicles/sedan/README.md) için `nodes` içinde `regent` satırını bul. Aynı karedeki sayısal araç kimliğini kullan. `vehicles` içindeki boyuna hız ve vites son fizik adımındandır. Kadran hızın mutlak değerini gösterir, görüntü iki fizik adımı arasında kalabilir. `panel` ve `instruments` tanımları oyun API'sindedir. MCP okuması herhangi bir parçayı açamaz.

## B ile neyi doğruladık?

- [Tip kataloğu](../output/diagnostics/capabilities.json) doğrudan oyun arayüzünden çıkar. [Derleme](../scripts/diagnostics/compile.mjs) kullanılan TS kaynaklarını bellekte tutar. Hata satırı adayın kendi kaynak haritasından gelir. JavaScriptCore ve Chrome aynı senaryoda TypeScript hatasını 9. satıra, çalışan betiğin hatasını 5. satıra bağladı.
- [Beş deneme](../output/diagnostics/README.md) iki hedefte de aynı sırayı izledi. İki fenerin tek dokusu silinince sahne kısmen çizildi. Sonraki hatalar yeni görüntü üretemedi. Son geçerli görüntü ve son eksiksiz görüntü ayrı kaldı. Düzeltmeyle önceki hatalar etkin tanılardan çıktı.
- [Q03-B](MODEL-CHECK.md) tanıları korunuyor. Sahnenin nesne kimlikleri model ve yan dosya özetleriyle ilişkilendiriliyor. Envanter sahneye ait nesneleri gösterir. Bir nesnenin ekranda kaç piksel kapladığını ölçmez.
- [Cargo denetimi](../scripts/diagnostics/cargo.mjs) ayrı bir derleme raporu verir. Denetlenen Rust kodu için görüntü üretmez. [J01-B](../output/projects/README.md) ile Gümüş Ada’da aynı Rust hatası iki hedefte aynı satır ve sütuna bağlandı. TS için Işık İskelesi’nde eksik doku hem kısmi görüntüde hem paketleme denetiminde bulundu. [Komut ve JSON alanları](PROJECTS.md#tanıyı-oku).

## J06 · Proje merkezinden tanı

[Proje merkezi](../output/project-center/README.md) güvenilen oyunun kimliğini, hedefini ve `.luma/diagnostics` altındaki son raporu birlikte kontrol eder. TypeScript’te `stale` yanlış, deneme ve gösterilen kare kimlikleri aynı, PNG özeti geçerliyse görüntü eklenir. Hata veya iptal eski bir başarıyı yeni deneme olarak göstermez. Rust için Cargo denetimi ve rapor yolu sunulur. Üretim paketindeki oyuncu bu tanı hizmetlerini taşımaz.

## L08 · Işık seçimi

[İki hedefteki deney](../output/lights/README.md) için sahne envanterinde `lights` ve `lightLimit` alanlarını incele. Işık yokken bu iki alan atlanır. Her kaynak kimliğini, dünya konumunu, doğrusal rengini, şiddetini, menzilini ve `active` bilgisini verir. Spot için yön, dış yarı açı (derece) ve kenar oranı da vardır. `LOCAL_LIGHT_LIMIT` uyarısının `lightIds` listesi yalnız seçilen 64 kaynağın dışında kalmış pozitif şiddetli ışıkları içerir. Sıfır şiddet bilinçli olarak kapatılmıştır.

## L09 · Gölge kapasitesi

Işık içeren envanterde `shadowFaceLimit` ortak atlasın 16 yüzünü bildirir. Her lambada `shadow` oyun veya editördeki tercihtir. `shadowFaces` fiilen ayrılan yüz sayısıdır. Kapalı veya yer ayrılmayan ışık 0, spot 1, nokta 6 yüz kullanır. `shadowFacesUpdated` yalnızca bu çizimde güncellenen yüzleri sayar. Bir yüz boşaldığında eski derinliği temizlemek de güncellemedir. Aynı değerler MCP’nin `luma_snapshot` ve `luma_items` araçlarında okunur. Eski raporlarda alan bulunmayabilir.

`LOCAL_SHADOW_LIMIT` yalnızca seçilmiş ve gölge isteyen fakat atlas kapasitesini aşan ışıkları döndürür. Bunların doğrudan ışığı sürer. `LOCAL_LIGHT_LIMIT` ile kimlikler kesişmez. [İki hedefte deneme](../output/local-shadows/README.md) aynı kare için iki raporu ve SDK istemcisini karşılaştırır.

## AI03 · C seçeneği ve yerel paylaşım

Kullanıcı A ve S1’i seçti. AI03 önceki kalıcı kimliğini ve AI02 ile P02 bağımlılıklarını koruyor. Resmî TypeScript SDK’sı yerel stdio üzerinden tek bir kaynağı okur. Açıkça paylaşılan editör oturumu canlı, komut satırından seçilen bağımsız projenin AI02 kaydı çevrimdışıdır. Yalnız rapor okuyan B ve özel protokol uygulayan S2 seçilmedi.

1. [Kaynak olarak sunulabilecek](https://modelcontextprotocol.io/specification/latest/server/resources) kayıtlar için şema sürümünü, oturumu, platformu, deneme numarasını ve kare kimliğini birlikte kullan. Kimlikler farklıysa envanter ve görüntüyü birleştirme. `revision` içerik anahtarıdır. Hareketli veya farklı durumdaki kareleri ayırmak için `id` gerekir.
2. Önce salt okunur durum, tip ve görüntü erişimini düşün. Bir istekte seçilen kareyi sonraki sorgularda sabitle. Eski ve bulunamayan kareyi açıkça işaretle. Ajanın bildirdiği rastgele bir dosya yolunu okuma. Proje kapsamını ve çıktı sınırlarını doğrula.
3. Canlı oyuncunun sunum aralığını istek süresinden ayır. Yalnız talep edilen görüntü için GPU okuması yap. Geliştirme bileşenlerini dağıtım dışında tut. Hatalı yeniden yükleme, iki oturumun eşzamanlı değişmesi ve eski kareyle yanıt verme denemelerini kapsa.
4. MCP istemcisi bir komut, klasör, betik, ağ adresi veya düzenleme gönderemez. Geri alınabilen düzenleme AI04’te kalır.

[AI03 deneyi](../output/mcp/README.md) canlı editörü ve iki bağımsız projeyi kapsar. [Kurulum ve sorgular](../scripts/mcp/README.md) içinde izin, veri sınırı ve eksik kare davranışı anlatılıyor.

## N03 · Eksik klip

`ANIMATION_CLIP` ile glTF dosyası yüklenmiş olsa bile klip hatası ilgili nesneye bağlanır. Tanı çıktısında `displayed.inventory.objects[].animationError` alanına ve `attempt.issues[].objectIds` listesine bak. Kare kısmi olduğunda `lastGood` korunur. [İki turna deneyi](../scripts/diagnostics/verify-animator.mjs) · [Sonuç](../output/animator/diagnostics.txt)
