// Karşılaştırma birimi oyun geliştiricisinin elde ettiği sonuçtur.
// Kaynak adresleri Epic belgelerine, kanıt yolları Luma sürümüne aittir.
const api = 'ts/engine.ts'
const tests = 'ts/engine.test.mjs'
const physics = 'output/physics/workshop/README.md'
const walker = 'output/character/README.md'
const input = 'output/input/README.md'
const animation = 'output/animation/README.md'
const audio = 'output/sound/README.md'
const editor = 'roadmap/UI.md'
const menu = 'output/ui/README.md'
const deps = 'Cargo.toml'

export default [
  {
    id: 'ACT', title: 'Nesneler ve bileşenler · Actor',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/actors-in-unreal-engine',
    lesson: 'Unreal dönüşümü kök bileşende tutar. Luma proje belgesinde üst nesneyi değiştirirken dünya dönüşümünü korur. Silme ve çoğaltma alt dalı birlikte etkiler.',
    rows: [
      ['01','Çalışan oyunda nesne oluşturup silmek','var','Modeli sildikten sonra eski kimlikle oynatma kabul edilmiyor.',tests],
      ['02','Aynı modelin iki örneğini bağımsız taşımak','var','İki turna tek GLB kaynağını paylaşır ve ayrı yollar izler.','game/flight.ts'],
      ['03','Nesneyi üç eksende serbestçe döndürmek','kismi','D1 içinde TS ve Rust üç eksende yerel dönüş uygular. Doğrudan oluşturulan şekillerde yaw sınırı sürüyor.','scripts/scenes/README.md'],
      ['04','Hareketli bir platforma yerel dönüşümle nesne bağlamak','kismi','D1 grubunun hareketini alt nesne izler. Üst nesne editörde değişir. Oyun çalışırken yeni üst atama ve hareketli fizik gövdesine bağlama açık.','src/scene/documents/tests.rs'],
      ['05','Aynı oyun davranışını farklı nesnelere bileşen olarak takmak','kismi','Rust oyunu kendi durumunu Game içinde tutup nesneleri kimlikle izleyebilir. Motorun hecs dünyasına özel bileşen türü kaydetme yolu yok.','games/amber/src/lib.rs'],
      ['06','Her karede geçen süreye göre oyun durumunu güncellemek','var','TS güncellemesi ve Rust Game::update süreyi alır. Rust, son tamamlanan kareyi World ile okur ve değişiklikleri Commands ile toplu iletir.','src/play.rs'],
      ['07','Nesneleri farklı güncelleme aralıklarında çalıştırmak','kismi','Sahne zamanını oyun kodu bölebilir. Nesne başına zamanlayıcı yok.',api],
    ],
  },
  {
    id: 'RULE', title: 'Oyuncu, oturum ve kayıt · Gameplay Framework',
    source: 'https://dev.epicgames.com/documentation/unreal-engine/gameplay-framework-quick-reference-in-unreal-engine',
    lesson: 'Unreal, oyunun kurallarıyla oyuncuların gördüğü durumu ayırır. Luma’da ilk sınav, oyuncu yeniden doğduğunda puanın korunması ve sahne nesnelerinin doğru yenilenmesi.',
    rows: [
      ['01','Karakter ile taşıt arasında kontrolü devretmek','eksik','Oyuncu kimliği aynı kalmalı, giriş ve kamera tek hedefe aktarılmalı.',api],
      ['02','Oyuncu başlangıç noktası seçip yeniden doğmak','var','H1 ile aynı karakterin ayak konumu, yürüyüşü ve kamerası sıfırlanır. Kayıttan yüklemede oyun başlangıç noktasını seçer.','output/trail/README.md','https://dev.epicgames.com/documentation/en-us/unreal-engine/game-mode-and-game-state-in-unreal-engine'],
      ['03','Oyun kuralını sahne verisinden bağımsız değiştirmek','eksik','İki haritada aynı süreli yarış kuralını yeniden kullan, ardından serbest gezintiye geç.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/game-mode-and-game-state-in-unreal-engine'],
      ['04','Turun bekleme, oynama ve bitiş aşamalarını yönetmek','kismi','Kıyı Nöbeti menü, yürüyüş, mola, bitiş ve tekrar oynama durumlarını tek oyuncu için yönetir. Ortak oturum sistemi yok.','scripts/trail/src/main.ts','https://dev.epicgames.com/documentation/en-us/unreal-engine/game-mode-and-game-state-in-unreal-engine'],
      ['05','Karakter değişse de oyuncunun bilgilerini korumak','eksik','Bir oyuncunun puanını karakter ömründen ayrı izle ve ikinci oyuncuyla karışmadığını doğrula.',api],
      ['06','Oyun kapatılıp açıldığında kayıtlı ilerlemeye dönmek','var','K1 bağımsız TypeScript oyununa tek JSON kaydı sağlar. JavaScriptCore ve Chrome yeniden açılışta son işareti yükledi. Birden çok yuva ve eşitleme yok.','output/trail/README.md','https://dev.epicgames.com/documentation/en-us/unreal-engine/saving-and-loading-your-game-in-unreal-engine'],
      ['07','Büyük kayıtları oynanışı durdurmadan yazmak','eksik','Arka planda kayıt sürerken giriş gecikmesini ve başarısız yazmada eski kaydı ölç.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/saving-and-loading-your-game-in-unreal-engine'],
    ],
  },
  {
    id: 'GAS', title: 'Oyun yetenekleri, etkiler ve etiketler · GAS',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-the-unreal-engine-gameplay-ability-system',
    lesson: 'Gameplay Ability System, bir etkinin sahibini, uygulanmasını ve sunumunu ayırır. Luma önce tek oyuncuda iptal edilebilen bir beceriyi sınayabilir. Ağ tahmini ayrı bir karardır.',
    rows: [
      ['01','Bir beceriyi nesneye verip geri almak','eksik','Bir eşya takılınca hızlanmayı aç, çıkarınca kullanımını kapat.',api],
      ['02','Hiyerarşik etiketlerle durum sorgulamak','eksik','Hareket.Yüzme durumunu hem kendi adı hem üst grubu ile bul.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/using-gameplay-tags-in-unreal-engine'],
      ['03','Dayanıklılık gibi değişen nitelikleri izlemek','eksik','Harcamayı sınırla, değer değişince yalnız ilgili göstergeyi güncelle.',api],
      ['04','Süreli etki uygulayıp güvenle geri almak','eksik','İki hız etkisinin süreleri bittiğinde özgün değere dön.',api],
      ['05','Bekleme süresi ve kaynak maliyetiyle etkinleştirmeyi sınırlamak','eksik','Peş peşe iki istek geldiğinde kaynağı yalnız bir kez harca.',api],
      ['06','Devam eden beceriyi iptal edip bağlı işlemleri durdurmak','eksik','İptalden sonra gecikmiş animasyon veya görev tamamlaması eski etkiyi geri getirmesin.',api],
      ['07','Oyun olayını görsel ve sesli geri bildirimden ayırmak','eksik','Efekt kapalıyken aynı durum değişikliğini ve süreyi üret.',api],
      ['08','Sunucudan önce gösterilen beceriyi ret durumunda geri almak','eksik','Gecikmeli bir rette görseli, harcamayı ve bekleme süresini uzlaştır.',api],
    ],
  },
  {
    id: 'INP', title: 'Girdi ve kontrol düzeni · Enhanced Input',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/enhanced-input-in-unreal-engine',
    lesson: 'Klavye, fare ve kumanda bir eylemi paylaşır. Eşlemeler projede saklanır. Öncelikli bağlam yığını ve süre tabanlı tetikleyiciler açık.',
    rows: [
      ['01','Klavyeden iki eksenli hareket yönü almak','var','WASD çapraz yönde birim uzunluğu korur. Mac ve tarayıcı girişleri sınandı.',input],
      ['02','Fareyle kamerayı döndürüp yakınlaştırmak','var','Dönüş pikselden hesaplanır. Takip, kabin ve stüdyoda imleci bırakıp yeniden sürükleme 306 karede izlendi. Oyunlar başlangıç kamerasını ilk tıklamada değiştirmez.','output/handling/README.md','https://dev.epicgames.com/documentation/en-us/unreal-engine/input-overview-in-unreal-engine'],
      ['03','İşaretçi konumunda tıklama ve sürüklemeyi ayırmak','var','Kısa tıklama ve sürükleme ayrı alanlar verir. Aynı karede son tıklama tutulur.',input,'https://dev.epicgames.com/documentation/en-us/unreal-engine/input-overview-in-unreal-engine'],
      ['04','Aynı eyleme klavye ve oyun kumandası atamak','var','U06 ile Game.json içinde bir eyleme tuş, fare ve kumanda bağlanır. İki oyunda WASD ve IJKL, tarayıcıda sanal kumanda doğrulandı. Fiziksel kumanda deneyi açık.','output/workbench/README.md'],
      ['05','Çalışma sırasında öncelikli giriş bağlamlarını değiştirmek','kismi','Oyun ve görüntüleyici WASD kullanımını paylaşır. Genel bağlam yığını sunulmuyor.','ARCHITECTURE.md'],
      ['06','Basılı tutma ve çift dokunma tetikleyicileri kurmak','kismi','pressed, held ve released olayları var. Basma süresi eşiğini ve çift dokunmayı oyun hesaplar.','output/workbench/README.md'],
      ['07','Analog girişe ölü bölge ve tepki eğrisi uygulamak','kismi','Girdi başına işaret, çarpan ve ölü bölge ayarlanır. Merkez ve bağlantı kesilmesi sınandı. Özel tepki eğrisi yok.','output/workbench/README.md'],
      ['08','Kumandaya süreli titreşim geri bildirimi vermek','eksik','Destekleyen bir aygıtta titreşimi oynat, duraklamada kes.',api,'https://dev.epicgames.com/documentation/unreal-engine/force-feedback-in-unreal-engine?lang=en-US'],
    ],
  },
  {
    id: 'CTRL', title: 'Karakter hareketi ve kamera',
    source: 'https://dev.epicgames.com/documentation/unreal-engine/movement-components-in-unreal-engine',
    lesson: 'Unreal’ın karakter hareketi ayrı bir bileşene bağlı. Luma’nın tek çağrılı başlangıcı korunurken hareket, görünüm ve kamera ayrı ayrı değiştirilebilmeli.',
    rows: [
      ['01','Görüş yönüne göre yürüyen karakter başlatmak','var','scene.character tek yerel karakter, kinematik kapsül ve takip kamerası kurar.',walker],
      ['02','Sabit engelin önünde durup kenarı boyunca kaymak','var','Kaide önünde duruş ve yana kaçış ölçüldü. Dekoratif glTF engel oluşturmaz.',walker],
      ['03','Basamak ve eğim sınırlarında karakteri zeminde tutmak','var','18 cm’lik basamaktan çıkış ve iniş ile 20 derecelik rampada yere temas sınandı.','src/physics/character.rs'],
      ['04','Duvar araya girdiğinde takip kamerasını yaklaştırmak','var','Kamera küre süpürmesiyle boşluğu denetler. Çok dar yerde karakter görüntüden geçici çıkabilir.',walker,'https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Engine/GameFramework/USpringArmComponent?application_version=5.5'],
      ['05','Karakterin yerden sıçrayıp inişe geçmesini sağlamak','eksik','Giriş örneğinde zıplayan küre var. Yerleşik karakterde sıçrama yok.',walker],
      ['06','Yürüyüşten koşuya kontrollü hız değiştirmek','eksik','Karakterin ivmesi var, ayrı koşu komutu ve koşu durumu yok.',walker],
      ['07','Suya girerken yüzme hareketine geçmek','eksik','Su çizimi var. Karakterin yüzme ve kıyıya çıkma durumları yok.',api],
      ['08','Karakterin hareketli fizik kutusunu itmesini sağlamak','eksik','Kinematik kapsül kutulara itki aktarmıyor. U08 bu alan için bir seçenek.',walker],
    ],
  },
  {
    id: 'MENU', title: 'Oyun içi arayüz · UMG ve CommonUI',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-ui-designer-quick-start-guide-in-unreal-engine',
    lesson: 'CommonUI açık katmana göre girdi yönlendirir. Fener Rotası’nda iki dil ve iki hedef aynı odak sırasını kullanıyor. Yerel editörün egui paneli ayrı kalır.',
    rows: [
      ['01','Oyun sahnesinin üstünde canlı durum göstergesi çizmek','var','Fener Rotası toplanan küp sayısını ve ilerleme çubuğunu birlikte güncelliyor.',menu],
      ['02','Başlangıç menüsünden oyuna girmek ve duraklatmak','var','Başla, duraklat ve devam et iki dilde ve iki hedefte sınandı. Molada oyun saati ilerlemiyor.',menu],
      ['03','Farklı pencere oranlarında arayüzü kenarlara sabitlemek','var','Geniş ekranda ve 320 piksel eninde menü sağ alt köşeyi koruyor. Metal’de 1,5× ve 2× ölçek denendi.',menu,'https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-anchors-in-unreal-engine-ui'],
      ['04','Üst üste menülerde odağı doğru katmana yönlendirmek','var','Ayarlar arkadaki Başla düğmesine tıklamayı engelliyor. Kapanınca odak Ayarlar düğmesine dönüyor.',menu,'https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-advanced-multiplatform-user-interfaces-with-common-ui-for-unreal-engine'],
      ['05','Etkin giriş aygıtına göre düğme ipucu değiştirmek','eksik','Klavye ve kumanda arasında geçerken gösterilen simge yenilensin.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-advanced-multiplatform-user-interfaces-with-common-ui-for-unreal-engine'],
      ['06','Sahne içine üç boyutlu bir bilgi paneli yerleştirmek','eksik','Panel dünya konumunu korusun ve öndeki duvar tarafından örtülsün.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/widget-components-in-unreal-engine'],
      ['07','Bir arayüz bileşenine animasyon uygulamak','eksik','Menüyü ekran dışından taşırken saydamlığı da kademeli değiştir.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/animating-umg-widgets-in-unreal-engine'],
    ],
  },
  {
    id: 'ACC', title: 'Erişilebilirlik ve yerelleştirme',
    source: 'https://dev.epicgames.com/documentation/unreal-engine/supporting-screen-readers-in-unreal-engine',
    lesson: 'Epic’in deneysel ekran okuyucu belgesi Windows ve iOS örneklerini veriyor. Luma’nın macOS VoiceOver ve tarayıcı erişilebilirliği için ayrı doğrulama gerekiyor.',
    rows: [
      ['01','Menü düğmelerini ekran okuyucuyla tanımak','eksik','Ad, rol ve seçili durumunu hem Mac hem tarayıcıda dinle.',api],
      ['02','Özel bir bileşen için erişilebilir açıklama tanımlamak','eksik','Simgeli bir öğenin amacını görünen metne gerek kalmadan okut.',api],
      ['03','Yerelleştirilmiş konuşma altyazılarını açıp kapatmak','eksik','Konuşmanın başlangıcında altyazıyı getir, bitişte kaldır.',api,'https://dev.epicgames.com/documentation/unreal-engine/general-engine-settings-in-the-unreal-engine-project-settings'],
      ['04','Dil değişiminde çevrilmiş metin ve yedek dili seçmek','eksik','Bölgesel çeviri bulunmadığında tanımlı üst dile dön.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/localization-overview-for-unreal-engine'],
      ['05','Sayı, tarih ve çoğul biçimlerini etkin dile uyarlamak','eksik','Aynı görev sayacını farklı dil kurallarında doğrula.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/localization-overview-for-unreal-engine'],
    ],
  },
  {
    id: 'NAV', title: 'Yol bulma ve kalabalıklar',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/navigation-system-in-unreal-engine',
    lesson: 'Unreal erişilebilir yüzeyleri çarpışma verisinden çıkarır. Luma’da görünen arazi ile yürünebilir alanı ayırıp değişen parçalara yeniden yol hesaplamak gerekir.',
    rows: [
      ['01','Bir karaktere engelleri aşan rota buldurmak','eksik','Karakter elle yöneltiliyor. Duvarın arkasındaki hedefe yürünebilir bir yol üret.',walker],
      ['02','Boyuta göre geçilebilir yolları seçmek','eksik','Dar kapıdan geçen küçük karakterle kapıyı dolaşan büyük karakteri karşılaştır.',api],
      ['03','Yüzey maliyetine göre rota seçmek','eksik','Çamuru pahalı işaretleyince daha uzun taş yolu seçtir.',api],
      ['04','Kopuk yürüyüş bölgelerini özel geçişle bağlamak','eksik','Tek yönlü atlama noktasından geç ve ters yönde yeni yol ara.',api],
      ['05','Çalışırken değişen engelde rotayı yenilemek','eksik','Kapı kapanınca etkilenen karoları yenile ve eski rotayı bırak.',api],
      ['06','Karşılaşan karakterlerin birbirini dolaşmasını sağlamak','eksik','Zıt yönde ilerleyen iki grubun dar geçitte sıkışma süresini ölç.',api],
    ],
  },
  {
    id: 'BOT', title: 'Oyun içi yapay zekâ ve kararlar',
    source: 'https://dev.epicgames.com/documentation/unreal-engine/artificial-intelligence-in-unreal-engine',
    lesson: 'Unreal algı, hedef seçimi ve eylem yürütmeyi ayırır. Luma’da hazır bir uçuş eğrisi karakterin ortamına göre karar verdiğini kanıtlamaz.',
    rows: [
      ['01','Görüş ve işitmeyle hedefi edinip unutmak','eksik','Ses kesilip görüş kaybolduktan sonra son algının zaman aşımını doğrula.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/ai-perception-in-unreal-engine'],
      ['02','Ortak karar verisiyle görev değiştirmek','eksik','Behavior Tree bir Blackboard anahtarı değişince beklemeyi kesip hedefi izlesin.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/behavior-trees-in-unreal-engine'],
      ['03','Hiyerarşik durumlarda eşzamanlı görev yürütmek','eksik','StateTree benzeri bir düzende alt durum değişirken üst durumun izleme işi sürsün.',api,'https://dev.epicgames.com/documentation/unreal-engine/overview-of-state-tree-in-unreal-engine'],
      ['04','Çevredeki en uygun noktayı puanla seçmek','eksik','EQS gibi görünürlüğü ve yol uzunluğunu birlikte değerlendirip erişilemeyen adayı çıkar.',api,'https://dev.epicgames.com/documentation/unreal-engine/environment-query-system-overview-in-unreal-engine'],
      ['05','Etkileşim yerini tek karaktere ayırmak','eksik','Smart Objects benzeri düzende iki karakter aynı sandalyeye talip olsun, biri ayrılınca sıra değişsin.',api],
      ['06','Karakterin neden durduğunu oyunda incelemek','eksik','Seçilen karakterin geçerli hedefini, algısını ve karar dalını aynı anda göster.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/ai-debugging-in-unreal-engine'],
    ],
  },
  {
    id: 'NET', title: 'Çok oyunculu oyun ve eşleme',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/networking-overview-for-unreal-engine',
    lesson: 'Unreal’da oyun durumunun yetkisi sunucudadır. Deneysel ve isteğe bağlı Iris’i temel ağ desteğiyle bir tutmamak gerekir. Luma’nın kare paketi yerel iletişimi çözüyor.',
    rows: [
      ['01','Aynı dünyayı bir sunucu ve iki oyuncuyla çalıştırmak','eksik','İki istemcinin gördüğü nesneleri ve sunucunun kesin durumunu karşılaştır.',deps],
      ['02','Oyuncusuz bağımsız oyun sunucusu çalıştırmak','eksik','Pencere ve GPU olmadan oturumu başlatıp dışarıdan katıl.',api],
      ['03','Sonradan katılan oyuncuya güncel durumu aktarmak','eksik','Daha önce açılmış kapı yeni istemcide açık başlasın.',api],
      ['04','Ağ üzerinden yetkili işlem çağırmak','eksik','RPC çağrısını nesne sahibi ve diğer istemciyle dene, sunucu sonucunu denetle.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/remote-procedure-calls-in-unreal-engine'],
      ['05','Gönderilen nesneleri oyuncunun bölgesine göre sınırlamak','eksik','Replication Graph benzeri dağıtımda oyuncu hücre değiştirince alınan nesneleri ve baytları ölç.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/replication-graph-in-unreal-engine'],
      ['06','Ağ bütçesi dolunca kritik değişikliklere öncelik vermek','eksik','Düşük bantta yakındaki hareketin gecikmesini uzaktaki süs nesneleriyle karşılaştır.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/introduction-to-iris-in-unreal-engine'],
      ['07','Oturumu kaydedip başka kameradan oynatmak','eksik','Kayıtta belirli bir ana atla, nesne konumlarını özgün oturumla karşılaştır.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/using-the-replay-system-in-unreal-engine'],
    ],
  },
  {
    id: 'ONLINE', title: 'Çevrimiçi hizmetler',
    source: 'https://dev.epicgames.com/documentation/unreal-engine/online-services-in-unreal-engine',
    lesson: 'Epic, Unreal’ın Online Services eklentisini Beta olarak işaretliyor. Luma önce çevrimdışı oynanışı korumalı ve hesap sağlayıcısını oyun kurallarından ayırmalı.',
    rows: [
      ['01','Oyuncu hesabıyla giriş yapmak','eksik','Oturum süresi dolunca çevrimdışı ilerlemeyi koru ve tekrar giriş yap.',api],
      ['02','Lobiye katılıp birlikte oyun başlatmak','eksik','Davet, hazır durumu ve bir üyenin ayrılmasını iki hesapla doğrula.',api],
      ['03','Uygun oyun oturumunu bulup bağlanmak','eksik','Dolu ve sürümü farklı oturumları ele, uygun olana katıl.',api],
      ['04','Kalıcı başarı açmak','eksik','Aynı koşulu iki kez sağlayınca hesapta tek başarı saklansın.',api],
      ['05','Puanı sıralama tablosunda yayımlamak','eksik','İki oyuncunun farklı puanlarından sonra sıralamayı yeniden oku.',api],
      ['06','Oyuncu kaydını başka cihazda sürdürmek','eksik','Bir cihazda oluşturulan kullanıcı dosyasını aynı hesabın ikinci cihazında okuyup ilerlemeyi karşılaştır.',api],
    ],
  },
  {
    id: 'RIGID', title: 'Katı cisimler ve temas',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine',
    lesson: 'Chaos tek bir paket içinde farklı simülasyonlar sunar. Luma’da Rapier’in doğrudan yapabildikleri ile oyunun TypeScript üzerinden çağırabildiklerini ayrı sınamak gerekir.',
    rows: [
      ['01','Kutu ve küreleri yerçekimiyle birbirine çarptırmak','var','Sabit zeminli atölyede 100 km ötede dahi on domino devrildi.',physics],
      ['02','Uyuyan cismin desteği kalktığında düşmesini sağlamak','var','Tek küre ve zemin testinde kaydırma ve desteğin kaldırılması sınandı.','src/physics/tests.rs'],
      ['03','Çizim hızından bağımsız fizik yürütmek','var','120 Hz sabit fizik adımıyla 30, 60 ve 120 Hz sentetik döngüde örneklenen konumlar eşleşti.',physics,'https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-sub-stepping-in-unreal-engine'],
      ['04','Kayganlığı ve sıçramayı yüzeye göre belirlemek','eksik','Oyun kodundan buz ve kauçuk seçip aynı başlangıç hızında durma mesafesini karşılaştır.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/physical-materials-in-unreal-engine'],
      ['05','Temas katmanlarını ve engellemeden geçiş olayını tanımlamak','eksik','Algı bölgesinde yalnız seçilen nesne türünden giriş ve çıkış al.',api,'https://dev.epicgames.com/documentation/unreal-engine/collision-in-unreal-engine---overview'],
      ['06','Dünyada verilen iki nokta arasındaki ilk engeli sorgulamak','kismi','Ekrandan statik glTF parçası seçiliyor. Genel amaçlı fizik ışını ve şekil taraması eksik.','output/picking/README.md','https://dev.epicgames.com/documentation/en-us/unreal-engine/traces-in-unreal-engine---overview'],
      ['07','Kapıyı sınırları olan menteşeye bağlamak','eksik','İki gövdeyi tek eksende bağla, itildiğinde belirlenen açıda durdur.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-constraints-in-unreal-engine'],
      ['08','İçe alınan modele çarpışma şekli bağlamak','kismi','D1 modelinde merkezî sabit kutu aynı düğüme bağlanır. Regent zemini bu yolla çalışır. Kayayı izleyen özel bir şekil ve üçgen yüzeyler açık.','output/assembly/README.md','https://dev.epicgames.com/documentation/unreal-engine/collision-in-unreal-engine---overview'],
    ],
  },
  {
    id: 'CHAOS', title: 'Yıkım ve şekil değiştiren cisimler',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-in-unreal-engine',
    lesson: 'Kumaş, kırılma ve karakter fiziği ayrı veri ister. Önce hareketli kemik ile çarpışma şekli arasında doğrulanabilir bir bağlantı kurulmalı.',
    rows: [
      ['01','Karakteri darbe sonrası eklemli fizik hareketine geçirmek','eksik','Ragdoll başlayınca uzuvların eklem sınırını ve animasyona dönüşü izle.',api],
      ['02','Önceden bölünmüş bir duvarı darbeyle kırmak','eksik','Geometry Collection benzeri yapıda yalnız eşiği aşan bölgeler ayrı gövdelere dönüşsün.',api],
      ['03','Kuvveti uzamsal alanla uygulamak','eksik','Alan içine ve dışına düşen eş kütleli cisimlerin hız değişimini karşılaştır.',api],
      ['04','Kumaşı iskelete sabitleyip serbest uçları simüle etmek','eksik','Omza sabit kumaşın serbest kısmında çarpışmayı ve gerilmeyi kontrol et.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/clothing-tool-in-unreal-engine'],
      ['05','Yumuşak dokunun çarpışmada biçim değiştirmesini sağlamak','eksik','Chaos Flesh örneğindeki gibi hacmin basınç altında değişip yük kalkınca toparlanmasını ölç.',api],
    ],
  },
  {
    id: 'VEH', title: 'Tekerlekli araçlar',
    source: 'https://dev.epicgames.com/documentation/unreal-engine/how-to-set-up-vehicles-in-unreal-engine',
    lesson: 'Luma üç araçta tek şasiye tekerlek kuvvetlerini uygular. Koptuğunda panel ve tekerlek basit birer fizik gövdesi olur. Görsel katlar ve aşınma parçaya bağlı kalır. Eşlenmiş Chaos deneyi, fiziksel sac deformasyonu, eklemli araçlar ve ağ eşitlemesi açık.',
    rows: [
      ['01','Tekerlek süspansiyonunu zeminle birlikte çalıştırmak','var','Vela ve Kora’da tek teker tümseğinde sol yay 58 ve 47,82 mm sıkıştı. Gövde 27,81 ve 22,09 mm yükseldi. Kora’nın 40 bağlantısı teker pozlarını izliyor. Boşta kalan teker kütle, yay ve sönümle açılıyor.','output/vehicles/README.md'],
      ['02','Tahrik, direksiyon ve frenle aracı sürmek','var','Üç araçta 120 Hz fizik, tam gazla sağ ve sol dönüş, fren ve sıfırlama sınandı. R08 hasarı isteğe bağlıdır. R09’da kopan parçalar araçlara, zemine ve birbirine çarpar. Görsel ezikler ve boya izleri kopunca korunur. R10 ile cam çatlayıp kırılır, darbe alan far kararır ve tampon sarkar. R11 basınç kaybını, jantı ve rot sapmasını sürüşle ilişkilendirir. R12 temasın yerine ve süresine göre iki yanda çizik, kapıda göçük, tavanda ezik ve camda açıklık üretir. R13 ile parça başına 12 iz, sac katlanması, astar ve açık metal var. R14 yerel temas ve kalıcı çarpışma hacmi, R15 mekanik arızalar ekler. Üç araç ve 24 düzenlenebilir deney var.','output/impact/systems/README.md'],
    ],
  },
  {
    id: 'CLIP', title: 'İskelet animasyonu ve geçişler',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-sequences-in-unreal-engine',
    lesson: 'Unreal tek klip, otomatik durum geçişi ve katmanlı oynatımı ayrı araçlarla sunar. Luma’da başarılı bir karışım testi karar sistemini de kanıtlamaz.',
    rows: [
      ['01','İskeletli modelin klibini adıyla oynatmak','var','Turnanın 23.912 köşesinde GPU pozu CPU ile karşılaştırıldı, güneş gölgesi değişti.',animation],
      ['02','Aynı modeli farklı evre ve hızlarda oynatmak','var','İkinci turna 0,83 saniyeden 0,91 hızla bağımsız oynuyor.',animation],
      ['03','Klip değişimini yarıda tersine çevirmek','var','Turnada geri dönüş anında ölçülen kanat ucu sıçraması 0 m. Hız sürekliliği yaklaşık.','output/transitions/README.md','https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-blueprints-in-unreal-engine'],
      ['04','Durum kurallarıyla animasyon seçmek','var','N03-B iki gezginde hız, etkileşim, çıkış fazı, kesinti ve elle devralmayı sınar. Ayrı yürüme ve durma eşikleri var. Ayak sabitleme yok.','output/animator/README.md','https://dev.epicgames.com/documentation/en-us/unreal-engine/state-machines-in-unreal-engine'],
      ['05','Hız ve yöne göre birden çok klibi harmanlamak','eksik','Blend Space gibi iki boyutlu örneklemede çapraz hareketi ve ara hızları dene.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/blend-spaces-in-unreal-engine'],
      ['06','Klibin belirli anında oyun olayı göndermek','kismi','Kanat sesi klibi, Kıyı Nöbeti adımları gerçek mesafeyi izler. Tekil klip işareti ve ayak olayı yok.',audio,'https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-notifies-in-unreal-engine'],
      ['07','Yürürken üst gövdede ayrı bir klip oynatmak','eksik','El sallama sırasında bacakların önceki yürüyüş ritmini koruduğunu doğrula.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-montage-in-unreal-engine'],
      ['08','Kök kemik hareketiyle karakteri taşımak','eksik','Uçuş rotasını oyun kodu veriyor. Klibin yer değiştirmesini çarpışmalı yürüyüşe aktarmayı dene.','game/flight.ts','https://dev.epicgames.com/documentation/en-us/unreal-engine/root-motion-in-unreal-engine'],
    ],
  },
  {
    id: 'RIG', title: 'İskelet uyarlama ve hareket seçimi',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/control-rig-in-unreal-engine',
    lesson: 'Unreal’da farklı vücut oranları için kemik zincirleri eşlenir. Luma’da ikinci bir iskeletle sınamadan hazır yürüyüşü genel uyarlama olarak sunmamak gerekir.',
    rows: [
      ['01','Ayakları basamağa göre yerleştirmek','kismi','Çam Geçidi’nde temas ölçüldü. Ayak uyarlaması belirli bir iskeletle sınırlı.',walker,'https://dev.epicgames.com/documentation/unreal-engine/pose-warping-in-unreal-engine?lang=en-US'],
      ['02','Bir elin erişilebilir hedefi izlemesini sağlamak','eksik','Hareketli tutamağa uzanan kol için bilek hatasını ve dirsek yönünü izle.',api],
      ['03','Klibi farklı oranlara sahip iskelete taşımak','eksik','IK Retargeting ile aynı hareketi kısa ve uzun bacaklı iki karakterde karşılaştır.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/ik-rig-animation-retargeting-in-unreal-engine'],
      ['04','Harekete uygun pozu bir arşivden seçmek','eksik','Motion Matching benzeri aramada ani dönüşte seçilen giriş pozunu ve ayağın kaymasını ölç.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-matching-in-unreal-engine'],
      ['05','Atlama klibini engelin gerçek konumuna uyarlamak','eksik','Motion Warping gibi farklı uzaklıklarda yaklaşma ve iniş noktasını düzelt.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-warping-in-unreal-engine'],
    ],
  },
  {
    id: 'AUDIO', title: 'Konuma bağlı ses ve karıştırma',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine',
    lesson: 'Unreal ses kaynağı, dinleyici ve ortam etkilerini ayırır. Luma’nın ölçülen stereo yön ve uzaklık davranışını koruyup oda akustiğini bağımsız sınamak gerekir.',
    rows: [
      ['01','Birden çok ortam sesini bağımsız döndürmek','var','Rüzgâr 10,25 ve su 9,75 saniyelik döngülerde birlikte çalıyor.',audio],
      ['02','Hareketli kaynağı kameraya göre yönlendirmek','var','Kamera ters dönünce güçlü kanal yer değiştirdi. 6 m’den 30 m’ye giderken düzey yaklaşık 11,1 dB düştü.',audio],
      ['03','Klip değişirken bağlı sesi yumuşakça kısmak','var','İki kuşun kanat sesleri kendi uçuş hızlarına ve geçişlerine bağlı. Ortam sesleri kesilmiyor.',audio],
      ['04','Tek kaynağı diğerlerini bozmadan durdurup sürdürmek','eksik','Genel yaşam döngüsü kurtarması var. Oyun kodundan tek ses denetimi sunulmuyor.','output/sound/lifecycle/README.md'],
      ['05','Ses kaynağıyla dinleyici arasındaki duvarı hesaba katmak','eksik','Araya engel girince seviyeyi ve yüksek frekans kaybını ayrı ölç.',audio],
      ['06','İç ve dış mekânın yankısını yumuşak değiştirmek','eksik','İki hacim arasında yürürken yankı kuyruğunu ve geçişteki seviye farkını izle.',audio,'https://dev.epicgames.com/documentation/unreal-engine/audio-volumes-in-unreal-engine?lang=en-US'],
      ['07','Aynı anda çalan seslere öncelik ve sayı sınırı koymak','eksik','Kapasiteyi aşınca önemli diyalog korunurken uzak efektler geri çekilsin.',api],
      ['08','Konuşma başladığında ortam grubunu otomatik kısmak','eksik','Konuşma bitince ortamın önceki seviyesine kademeli döndüğünü ölç.',api],
    ],
  },
  {
    id: 'DSP', title: 'Üretken ses ve müzik · MetaSounds ve Quartz',
    source: 'https://dev.epicgames.com/documentation/en-us/unreal-engine/metasounds-reference-guide-in-unreal-engine',
    lesson: 'MetaSounds işlem düğümleriyle ses üretir. Quartz müziğin zamanlamasını düzenler. Luma’nın çevrimdışı sentezlenmiş kayıtları bu iki işlevi sağlamıyor.',
    rows: [
      ['01','Oyun çalışırken parametrelerle ses sentezlemek','eksik','Rüzgâr hızını değiştirip aynı kaynağın tayfını ve genliğini dinamik değiştir.',audio],
      ['02','Tek bir ses tanımını değişik parametrelerle yeniden kullanmak','eksik','MetaSounds Preset gibi temel tanımı paylaşan iki kuşun çağrı aralığını ayrı ayarla.',api],
      ['03','Bir ses tetikleyicisini diğerinin sonuna bağlamak','eksik','Döngünün bitişinde bir sonraki sesin ilk örneğini kesintisiz çalıştır.',api],
      ['04','Müzik bölümünü ölçü başında değiştirmek','eksik','Quartz benzeri bir ses saatinde oyun karesi gecikse de müzikal geçişin örnek konumunu koru.',api,'https://dev.epicgames.com/documentation/unreal-engine/audio-in-unreal-engine-5'],
      ['05','Bir ses grubuna ortak işlem zinciri uygulamak','eksik','Submix ile yalnız ortam grubuna filtre uygula, konuşma kanalını değişmeden tut.',api,'https://dev.epicgames.com/documentation/en-us/unreal-engine/audio-engine-overview-in-unreal-engine'],
    ],
  },
]
