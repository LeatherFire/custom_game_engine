# UI16 · Bağlantılı nesne şablonları

30 Aralık 2026 · M3 Pro · Native editör · Metal · 2560 × 1708 · Türkçe ve İngilizce

**İçerik → Şablonlar → + Seçimden** bir kaynak dosyası oluşturur. Sahneyi kaydettiğinde bağlantı da proje belgesine yazılır. [Adım adım kullanım](../../GUIDE.tr.md#bağlantılı-nesne-şablonları) · [Tasarım ve sınırlar](../../ARCHITECTURE.md#ui16--bağlantılı-nesne-şablonları) · [Metal deneyi](../../src/editor/level/tests/prefabs.rs)

## Regent LX · Türkçe · TypeScript

`impact` sahnesindeki `run-stop`, `short-stop` ve `offset-stop` farklı üstlere sahipti. Üçü birden seçilip **Stops** oluşturuldu. Dünya dönüşümleri önceki matrislerle 0,0000001 toleransında aynı kaldı. **Şablonlar** kartında açık sahnedeki bir örnek görünüyor.

![İçerikte Stops kartı ve sahne ağacında üç bağlı bariyer](library.png)

`main` sahnesine geçildi. Gerçek panelde karttan 3B görünüme işaretçi sürüklendi. Bırakmadan belge değişmedi. Grubun kökü 0,82 metreye oturdu. Geri al ve yinele ile belgenin iki hali karşılaştırıldı. Bu örneğe yerel bir renk verildi ve grup 1,25 metre kaydırıldı.

İlk sahnede bir bariyerin rengi ve pürüzlülüğüyle diğerinin adı değiştirildi. **Kaynağa aktar** üç alanı gösterdi. Kaynak yazılınca ikinci sahnenin kendiliğinden değişmediği kontrol edildi.

![Ana dosyanın değişecek üç alanı ve ayrı kaydetme işlemi](preview.png)

İkinci sahnede **Değişiklikleri gör** iki güncelleme ve bir çakışma gösterdi. Vazgeçince önceki belge ve geri alma geçmişi korundu. Tekrar açıp uygulayınca yerel `#219389` rengi ve kök dönüşümü kaldı. Pürüzlülük 0,74’ten 0,38’e indi, ikinci parçanın adı **Fren bariyeri** oldu. Tek geri al ile önceki belgenin tamamı geri geldi. Yineleme, kaydetme, bağı koparma ve koparmayı geri alma da sınandı.

![Çakışan renk ve uygulanabilecek iki değişiklik](conflict.png)

`Stops.luma.prefab.json` geçici olarak kaldırılınca aynı sahne açıldı. Kaynağı güncelleme isteği eksik dosyayı bildirdi. Sahne temiz kaldı.

## Sahne Atölyesi · İngilizce · Rust

İki koltuk sahne dosyasında üst gruptan önce tanımlanıyor. **Corner** bu dalı sakladı. Karta tıklayarak oluşturulan ikinci örnek farklı konuma taşındı. Doğu koltuğuna verilen **Reading chair** adı ana dosyaya yazıldı. **All in this scene (2)** açılınca önizlemede yalnız eski örneğin eksik alanı göründü. Güncelleme ve yeniden açma sonrasında iki koltuk da yeni adı taşıyordu.

![İki örneğin tek önizlemede incelenmesi](room.png)

## Kaynaksız çalışma

[Denetim betiği](../../scripts/scenes/prefabs.mjs) iki projede de kaynak klasörünü geçici olarak kaldırır. J01 tarafından seçilen dosyalar Regent LX için 41, Sahne Atölyesi için 47 olarak kaldı. Oyun kodu ve yapılandırmasına ait sekiz dosya değişmedi.

[AI03 kaydı](mcp.json) Regent LX için Metal ve WebGPU’da sekiz düğüm, dört teker teması ve sıfır sorun gösterdi. [TS paket deneyi](ts-package.json) her iki hedefte 28 araç varlığı ve 64 parçayı doğruladı. Aşağıdaki kareler AI02 tanı görüntüleridir. Canlı performans veya görüntü eşitliği ölçülmedi.

| Metal | WebGPU |
|---|---|
| ![Regent LX Metal tanı karesi](ai02-metal.png) | ![Regent LX WebGPU tanı karesi](ai02-web.png) |

[Rust paketinde](rust-package.json) 49 nesne ve 16 varlık var. Rust tanısı iki hedefte derlemeyi sınar. İki dilin Mac uygulamalarında yerel imza doğrulandı ve paketler 24’er kare çizdi. Şablonların ana dosyaları paketlere girmedi. Aynı projedeki kaydedilmiş sahne dosyalarının özetleri Mac ve web paketlerindekilerle eşleşti.

İki WebGPU paketi ayrı Chrome oturumlarında açıldı. [Regent LX](ts-web-start.png) için 38, [Sahne Atölyesi](rust-web-start.png) için 45 yerel istek kaydedildi. İki oyunda da şablon dosyası isteği veya tarayıcı hatası görülmedi.

## Editör kontrolleri

`npm run test:studio` içinde 161 editör testi ve 12 seçim testi geçti. Metal’de 1920 × 1080 sahne alanı panel açık ve kapalıyken aynı boyutta kaldı. En büyük kanal farkı 1 oldu. `npm run test:rules` ile iki projede de kayıtlı seçim kuralları yeniden sınandı.

`npm run editor:app` ile oluşturulan uygulamanın yerel imzası doğrulandı. Proje merkezi, Regent LX ve Sürüş Pisti’nin iki farklı sahnesi ve bu deneyin iki şablonlu sahnesi açıldı. Kaynak sahne dosyalarının içeriği değişmedi.

## Tekrarlama

- macOS’ta `npm run test:prefabs` boş bir çalışma dizininde iki proje oluşturur. Şablon oluşturma, sürükleme, kartı tıklama, kaynak önizlemesi, uygulama ve bağı koparma egui olaylarıyla çalışır. Seçimler, konum ve alan değişiklikleri, geri alma ve sahne kaydı test düzeneğinden uygulanır.
- `npm run test:prefabs -- --players` ek olarak AI02, salt okunur MCP, paket ve oyuncu denetimlerini çalıştırır. `node scripts/scenes/prefabs.mjs --check` kayıtlı kanıtı denetler.
- `cargo test --release --locked --features editor --lib prefab` üç belge testini, `cargo test --release --locked --features editor --bin luma-engine prefab -- --test-threads=1` on bir editör testini çalıştırır. Ayrı Metal deneyi için `npm run test:prefabs` kullanın. [Birleştirme sınamaları](../../src/editor/level/prefabs/tests.rs) yerel silme, yeni altlar, dışarı taşınmış parça, değişen üst, kilit ve harici dosya değişimini kapsar.

Kapalı belgeler otomatik güncellenmez. Kök konumu, dönüşü ve ölçeği örneğe aittir. Ana dosyaya yazmayı sahne geçmişi geri almaz. Yeni kaynak için aynı dizinde sabit bağlantı destekleyen bir dosya sistemi gerekir. İç içe şablon, kamera, güneş ve etkin dağıtım kuralı içeren dallar desteklenmez. Eşlenmiş UE5 ve gerçek M1 karşılaştırması ertelendi.
