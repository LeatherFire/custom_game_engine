// Bu dosya tek kayıt. Kimlikler kalıcıdır. Düzenledikten sonra npm run roadmap.
// Kanıt yolları depo köküne göredir. Çıktı dosyası ve onu üreten kaynak birlikte verilebilir.
const done = (id, title, check, files, needs) => ({ id, title, check, needs, status: 'done', files: files.split(' ') })
const next = (id, title, check, needs = [], status = 'next') => ({ id, title, check, needs, status })
const idea = (id, title, check, needs) => next(id, title, check, needs, 'proposal')
export const updated = '2026-12-15'
export const mission = 'Küp, küre, zemin ve güneş ilk karede sinematik görünsün. Kaliteli bir glTF modeli ek ayar istemesin. Aynı sade TypeScript kodunu önce Mac’te, sonra tarayıcıda çalıştır.'
export const groups = [
  { id: 'CORE', scope: 'mvp', title: 'Motor ve platformlar', items: [
    done('C01', 'Ortak Rust ve wgpu çekirdeği', 'Metal ve WebGPU aynı çizim hattını ve WGSL kaynaklarını kullanır.', 'Cargo.toml src/lib.rs src/renderer.rs'),
    done('C02', 'Apple Silicon üzerinde yerel uygulama', 'Metal penceresi, kamera girişi ve kendi varlıklarını taşıyan imzalı Mac paketi oluşturulur.', 'src/main.rs scripts/package-macos.mjs'),
    done('C03', 'Tarayıcıda WebGPU ve WASM', 'Aynı sahne tarayıcıda açılır, yeniden boyutlandırma ve varlık yükleme çalışır.', 'src/web.rs web/app.js output/playwright/web.png'),
    done('C04', 'Aynı TS paketini iki ortamda çalıştırma', 'Mac’te JavaScriptCore ve web’de JS aynı paketle aynı sahne dizisini çalıştırır.', 'scripts/bundle.mjs src/script.rs ts/host.js ts/entry.ts'),
    done('C05', 'Platformlar arası sabit kare kontrolü', '13 eşlenmiş 1080p çiftin RGB farkları kaydedilir. Bu kayıt hareketi ve tarayıcı hızını kapsamaz.', 'output/parity.txt reference/README.md'),
  ] },
  { id: 'TS', scope: 'mvp', title: 'İnsan ve ajan için TypeScript', items: [
    done('T01', 'Dört çağrıyla temel sahne', 'Zemin, güneş, kutu ve küre için çizim hattı ayarı gerekmiyor.', 'game/main.ts ts/engine.ts'),
    done('T02', 'Tipler ve girdi doğrulama', 'Hatalı dönüşüm ve renk gibi geçersiz değerler Rust’a gönderilmeden reddedilir.', 'ts/engine.ts ts/engine.test.mjs'),
    done('T03', 'Tek paketle nesne güncelleme', 'Yalnız değişen nesneler bir Float32Array içinde aktarılır. Boş kare ile ekleme, güncelleme ve silme sınanır.', 'ts/engine.test.mjs src/scene.rs'),
    done('T04', 'Durumu koruyan sıcak yenileme', 'Geliştirmede başarılı değişiklik JSON durumunu korur. Bozuk modül önceki oyunu devre dışı bırakmaz.', 'src/script.rs ts/host.js ts/engine.test.mjs'),
    done('T05', 'Model ve oyun döngüsü örnekleri', 'Sahne kodu bir model yükler, kamera ve güncelleme işlevleri tipli arayüzde bulunur.', 'game/car.ts ts/engine.ts README.md'),
  ] },
  { id: 'LIGHT', scope: 'mvp', title: 'Gökyüzü, ışık ve gölgeler', items: [
    done('L01', 'Güneş yönüne bağlı atmosfer', 'Aynı teras gündüz ve gün batımında farklı ışık ve gökyüzü üretir.', 'src/shaders/sky.wgsl game/sky.ts output/sky-check.txt'),
    done('L02', 'Hareketli hacimsel bulutlar', 'Gökyüzü ve yansımalar bulut aydınlatmasını paylaşır. Zaman seçimi iki platformda sınanır.', 'src/clouds.rs output/sky-parity.txt'),
    done('L03', 'Hibrit dolaylı ışık', 'D seçimi olan DDGI ve SSGI ile kadraj dışındaki duvarın rengi görünür yüzeye yansır. Engel koyunca etki azalır.', 'src/probes.rs src/screen/indirect.wgsl output/gi-check.txt'),
    done('L04', 'Ortam kapanması ve temas', 'Yakın engeller yüzey birleşimlerinde gölgeleme üretir. İnce duvarın diğer yüzü kontrol edilir.', 'src/screen/indirect.wgsl output/contact-check.txt output/wall-check.txt'),
    done('L05', 'Yumuşak güneş gölgeleri', 'Yakın, orta ve uzak gölge haritaları farklı derinliklerde örneklenir. Hareketli güneş testi çalışır.', 'src/shaders/lighting.wgsl output/shadow-work.txt'),
    done('L06', 'Ekran içi ve kadraj dışı yansımalar', 'SSR, yerel küp haritası ve çevre ışığı birlikte çalışır. Krom sahnesinde kadraj dışı renk görülür.', 'src/reflections.rs output/reflection-check.txt'),
    done('L07', 'Hacimsel sis ve ışık huzmeleri', 'Işık galerisindeki huzmeler Metal ve WebGPU kayıtlarında ölçülür. Geniş zeminin ufku, yakın kenarlar ve 150 m uzaktaki siluet ayrıca sınanır.', 'src/fog.rs output/light-check.txt output/light-check-web.txt examples/horizon_check.rs output/horizon/results.txt'),
  ] },
  { id: 'LENS', scope: 'mvp', title: 'Kamera ve görüntü kararlılığı', items: [
    done('K01', 'Otomatik pozlama', 'Aydınlık ve karanlık geçişlerinde uyum ve sıfırlama sınanır.', 'src/screen/meter.wgsl output/exposure-check.txt'),
    done('K02', 'AgX yaklaşımı ve hafif bloom', 'HDR görüntü varsayılan olarak parlaklık filtresinden ve AgX ton eşlemesinden geçer.', 'src/screen/display.wgsl src/screen/bloom.wgsl output/metal.png'),
    done('K03', 'TAA ve kamera hareketi', 'Hareket vektörleri, kapalı yüzeylerin açılması ve kamera kesmesi için geçmiş denetlenir.', 'src/screen/temporal.wgsl output/motion-check.txt'),
    done('K04', 'Derinlik hassasiyeti', 'Ters derinlik ve kararlı sıra ile uzak yüzeylerin titremesi sınanır. Tam çakışmanın her türünü çözmez.', 'src/renderer.rs output/depth-check.txt'),
    done('K05', 'İsteğe bağlı alan derinliği', 'Odak ve ön plan bulanıklığı örnekleri iki platformda sınanır. Varsayılanda kapalıdır.', 'src/screen/focus.wgsl output/optics-check.txt output/optics-parity.txt'),
  ] },
  { id: 'PBR', scope: 'mvp', title: 'Malzemeler ve modeller', items: [
    done('M01', 'Statik glTF ve GLB yükleme', 'Statik üçgenler ve JPEG/PNG dokuları ortak yükleyiciden geçer. Destek sınırları belgelenir.', 'src/assets.rs src/mesh.rs README.md'),
    done('M02', 'PBR ve çevre ışığı', 'Metaliklik, pürüzlülük, normal ve emisyon ile filtrelenmiş ortam ışığı kullanılır.', 'src/shaders/lighting.wgsl src/environment.rs output/car.png'),
    done('M03', 'Değiştirilmemiş örnek GLB', 'Khronos feneri özel malzeme ayarı olmadan iki platformda görünür. Otomobil uyarlanmış ek örnektir.', 'assets/LICENSE.md output/lantern.png output/playwright/web-model.png output/parity.txt'),
    done('M04', 'Cam, vernik ve geçirgenlik', 'Cam atölyesinde kırılma ve yüzey ayrıntıları eşlenmiş görüntülerle sınanır.', 'src/shaders/transparent.wgsl output/glass-check.txt output/glass-parity.txt'),
    done('M05', 'Doku filtreleme ve alfa kapsamı', 'Küçük doku seviyelerinde yaprak silueti ve yüzey ayrıntısı kontrol edilir.', 'src/mips.rs output/texture-check.txt'),
  ] },
  { id: 'PROOF', scope: 'mvp', title: 'Görsel kabul ve 60 FPS', items: [
    done('D01', 'Three.js ile yan yana görüntü', 'Temel sahne, varsayılan ve elle aydınlatılmış Three.js WebGL örnekleriyle karşılaştırılır. Pah ve zemin farkı belgelenir.', 'reference/README.md output/compare.html output/playwright/comparison.png'),
    done('D02', 'UE5 çekim koşulları ve karşılaştırıcı', 'Kamera, nesne ve ışık tarifi, hizalama çizgileri, üçlü görünüm ve PNG’ye bağlı ayar kaydı doğrulandı. Çevrimdışı paket npm run reference:pack ile üretilir.', 'reference/UE5.md output/compare.html output/playwright/alignment.png output/alignment.js scripts/pack-reference.mjs scripts/reference.test.mjs'),
    {
      ...next('D03', 'Eşleşen UE5 referans karesi', 'Gerçek UE5 karesinde kamera, ölçek ve güneşi kontrol et. Kayıt varsa PNG özetiyle eşleştir. Galerinin boyut kontrolü ve kılavuz tek başına yeterli değil. Eşleşen kare henüz yok.', ['D02'], 'deferred'),
      input: 'UE5’ten 1920 × 1080 PNG, sürüm ve çekim ayarları',
      files: ['reference/UE5.md', 'output/compare.html'],
    },
    next('D04', 'Sinematik kaliteyi görsel olarak değerlendir', 'Küp ve kürede Three.js, Luma ve UE5 karelerini yan yana incele. Temas, malzeme, ışık ve kenarlardaki açıkları kaydet. Kullanıcı her iki görsel hedefe ulaşıldığını doğrularsa kapat.', ['D01', 'D03']),
    done('D05', 'Tekrarlanabilir Metal hız testi', '1080p sabit çözünürlük, 32 ısınma, 180 ölçüm karesi, ortalama ve p95 kaydedilir.', 'src/main.rs output/benchmark.txt'),
    {
      ...next('D06', 'M1 MacBook temel ölçümü', 'Gerçek M1 MacBook’ta npm run bench:pack ile hazırlanan paketi çalıştır. Quality 1920×1080 ve ölçüm paneli kapalıyken temel sahneyi, örnek GLB’yi ve ormanı ayrı ölç. Güç, yük, ortalama ve p95’i kaydet. Hazır rapor M3 Pro’ya ait.', ['D05'], 'deferred'),
      input: 'Apple M1 MacBook’tan Luma.html veya olcum.tsv, örnek kontrol komutu npm run bench:review -- Luma.html',
      files: ['scripts/mac/pack-mac.mjs', 'scripts/mac/Kullanim.txt', 'scripts/mac/Measure.command', 'scripts/mac/review.mjs', 'output/mac-metal.html'],
    },
    next('D07', 'M1’de 60 FPS hedefini karara bağla', 'Öncelikle temel sahnenin 16,67 ms bütçesini doğrula. Model ve yoğun sahneleri ayrı raporla. Temel sahne 60 FPS altında kalırsa açığı kaydet ve işi açık tut.', ['D06']),
  ] },
  { id: 'FOREST', scope: 'support', title: 'Bitkiler ve uzak sahne', items: [
    done('F01', 'Orman ve çam sırtı sahneleri', 'İki yoğun bitki sahnesi aynı TS API’si ile çalışır.', 'game/nature.ts game/ridge.ts output/ridge.png'),
    done('F02', 'Uzakta titreşen ince yüzeyler', 'Yaprak ve dallarda yavaş ve hızlı kamera hareketi kıyaslanır.', 'src/screen/temporal.wgsl output/foliage-check.txt'),
    done('F03', 'Yaprak geçirgenliği', 'Arkadan ışıkta ve gölgede yaprak tepkileri ayrı ölçülür.', 'src/shaders/lighting.wgsl output/leaf-check.txt'),
    done('F04', 'Rüzgâr ve eşleşen gölgeler', 'Çam, eğrelti ve otların uçlarıyla birlikte gölgeleri de hareket eder.', 'src/wind.rs output/wind-check.txt'),
    done('F05', 'Hareketli gölgelerde eleme', 'Güneş yönünde görünmeyen bitkiler atlanırken etkin alanda derinlik kontrol edilir.', 'src/renderer/receivers.rs src/renderer/shadow_test.rs output/shadow-work.txt'),
    done('F06', 'Yaprak maskelerinin maliyeti', 'Uygun yapraklarda tek kanallı maskelerin sonucu renkli referansla sınanır.', 'src/renderer/shadow_test.rs output/leaf-alpha.txt'),
    done('F07', 'Bitkilerde ayrıntı düzeyleri', 'Kamera ve gölgelerde ekrandaki boyuta göre geometri seçilir. Geçişler hareketli kamerayla incelenir.', 'src/lod.rs output/lod.txt'),
    done('F08', 'Çok uzak ağaçlarda impostor', 'Uzak çamlar çok açılı görünümlere kademeli geçer. Işık ve rüzgâr korunur.', 'src/renderer/impostor.rs output/impostors.txt'),
    done('F09', 'Görünmeyen nesneleri eleme', 'Arazi veya duvarla tamamen kapanan nesneler için eşlenmiş kamera derinliği sınanır.', 'src/renderer/occlusion.rs src/renderer/terrain.rs output/occlusion.txt'),
  ] },
  { id: 'PERF', scope: 'support', title: 'Hız ve kalite kontrolleri', items: [
    done('P01', 'Sabit GI yüzeylerini yeniden kullanma', 'Güneş hareketinde saklanan örnekler tam yüzey kaydıyla karşılaştırılır.', 'src/probes/samples.rs output/gi-reuse-check.txt'),
    done('P02', 'GPU zaman ölçümü', 'H tuşu, WebGPU paneli ve Metal aşama raporu hazırdır. Ölçüm desteklenmediğinde uygulama çalışır.', 'src/profile.rs output/gpu-profile.html output/playwright/gpu-profile.png'),
    done('P03', 'Görüntü testlerini tek komutta çalıştırma', 'Derinlik, hareket, GI, bitkiler, yansımalar ve pozlama yeni karelerle sınanır.', 'scripts/check-render.mjs'),
    done('P04', 'Uyarlamalı ekran ışığı · katkısız örnekler', 'Aynı 14 örnekle gereksiz renk okumalarını atla. Metal’de eşlenmiş hız ve RGB sonuçlarını, WebGPU’da çalışan sahneyi kaydet.', 'src/screen/indirect.wgsl output/adaptive-light.txt', ['P02']),
    done('P05', 'Hareketli ışık için referans sekansı', 'Üç sahnede 108 eşlenmiş kareyle kamera hareketi, güneş değişimi ve kamera kesmesi sırasında renk ve ardışık kare farkları ölçülür.', 'examples/light_motion.rs output/adaptive-light.txt', ['P04']),
    done('P06', 'Önceki ışık örneklerini güvenle kullanma', 'İki ekran geçmişi deneyi elendi. Sabit ortam kapanması haritasında yalnızca bütün filtre alanı doğrulanınca okumalar atlanıyor. P05 ve hız testleri geçti. Yoğun ormanda belirgin kazanç yok.', 'output/ambient-reuse.txt src/renderer/ambient.rs src/shaders/ambient_bounds.wgsl src/shaders/lighting.wgsl src/renderer/shadow_test.rs', ['P05']),
    done('P07', 'İlk model yükleme maliyeti', 'Altı sahnede motor önbelleği boşken ilk kare, ağaç kaydı ve sabit kareler ayrıldı. Ormanın ilk karesi M3 Pro’da 516 ms’den 316 ms’ye indi. İlk yükleme hâlâ duraklayabilir.', 'output/load-check.txt src/load.rs src/mesh.rs src/mips.rs examples/texture_check.rs', ['P02']),
    done('P08', 'Sürüm öncesi platform eşlemesi', 'Dört sahnede 148 Metal ve WebGPU çifti ölçüldü. Kamera düzeltmesiyle kanal farkı 3’ü aşan konum sayısı 110.736’dan 2.730’a indi. Ufuk düzeltmesinden sonra 5.230 ve 3.031 ölçüldü. Ormanda kamera kesmesinde değişkenlik var.', 'output/platform/index.html output/platform/report.txt output/platform/camera.tsv output/platform/metrics.tsv output/platform/horizon-repeat.tsv output/platform/frames.js scripts/check-platform.mjs examples/platform_check.rs src/scene.rs', ['P05']),
    done('P09', 'Yoğun ormanda kamera ve gölge filtresi', 'M3 Pro’da altışar turda 1080p orman ortalaması 46,0 → 48,6 FPS. Kamera için %16,56 daha az bitki üçgeni, 16 kare boyunca eşleşen kamera ve gölge derinlikleri. 60 FPS hedefi açık.', 'output/forest-performance.md output/forest-timing.tsv output/forest-frames.tsv output/nature.png output/playwright/nature.png src/renderer/tree_ranges.rs src/renderer/shadow_test.rs src/shaders/lighting.wgsl', ['F08','P02','P08']),
    done('P10', 'Gövde arkasındaki bitkiler ve güneş gölgeleri', 'M3 Pro 1080p turunda ormanda kameraya %8,1 ve güneşe %5,3 daha az bitki üçgeni gönderildi. Ormanda süre değişken. Gölde düşüş %4,9 ve %33,5. Göl turu aynı derlemede 37,9 → 39,6 FPS, ayrı oyuncu paketlerinde 42,1 → 44,2 FPS. 48 kamera derinliği, 27 güneş haritası çifti ve Metal ile WebGPU görüntüleri kontrol edildi. 60 FPS açık hedef.', 'output/plant-culling.md output/plant-culling/metal.txt output/plant-culling/packages.tsv output/plant-culling/gpu.txt output/plant-culling/frames.tsv output/plant-culling/repeat.tsv src/renderer/trunk.rs src/renderer/woods.rs src/renderer/receivers.rs src/renderer/tree_ranges.rs src/renderer/shadow_test.rs src/wind.rs examples/plant_culling.rs', ['P09','W07']),
    done('P11', 'Ağaç çizimlerini aynı üçgen sayısıyla birleştirme', '1080p turda kameranın bitki çağrıları ormanda %33,0, gölde %28,5 azaldı. Aynanın toplam çağrıları %15,1 azaldı. Üçgenler, güneş çizimleri ve test edilen derinlikler korundu. M3 Pro oyuncu paketlerinde orman 50,6 → 50,3 FPS, göl 44,9 → 45,1 FPS. Düzenli hızlanma ölçülmedi.', 'output/tree-batches.md output/tree-batches/metal.txt output/tree-batches/packages.tsv output/tree-batches/frames.tsv src/renderer/tree_batches.rs src/renderer/shadow_test.rs examples/plant_culling.rs', ['P10']),
  ] },
  { id: 'UI', scope: 'future', parallel: true, title: 'Arayüz ve sahne araçları', items: [
    done('UI01', 'Native editörün ilk sahne paneli', 'Ayrı Mac editöründe egui ile 14 önizleme, kamera sıfırlama, rüzgâr, sis, bulutlar ve canlı FPS. M3 Pro’da iki sahnede ayrı ölçülen ortalama panel maliyeti CPU 0,18–0,20 ms, GPU 0,035–0,037 ms. Oyun ve web bağımlılıkları ayrı.', 'output/editor.md output/editor.png output/editor-forest.png output/editor-frames.tsv roadmap/UI.md roadmap/ui-native.tsv src/editor/panel.rs src/editor/mod.rs src/editor/tests.rs tests/editor.rs scripts/package-macos.mjs', ['P09']),
    idea('UI02', 'Oyuncu için menü ve göstergeler', 'İlk oynanabilir örnekten önce menü, metin, gösterge, ölçekleme ve girdi odağını Mac ve web üzerinde sına. TypeScript arayüzü için önce onay al.'),
    idea('UI03', 'Native sahne editörü', 'Arazi ve nesne yerleştirme aşamasında masaüstü editöründe seçim, dönüşüm, geri alma ve kaydetmeyi tasarla. TypeScript dosyalarındaki kullanıcı değişikliklerini koru.', ['UI01']),
  ] },
  { id: 'WATER', scope: 'future', title: 'Özel su sistemi', items: [
    done('W01', 'Göl ve kıyı için tasarım kararı', 'C onaylandı. Tek seviyeli gölde tam çözünürlüklü aynalanmış kamera, gerçek tabana göre sığlık ve rüzgârlı yüzey. Diğer su türlerinin kararları ayrı.', 'roadmap/WATER.md', ['UI01']),
    done('W02', 'Orman Gölü ve kıyı', 'Rüzgâr, dalgalar, Fresnel, kırılma, emilim, sığlık ışığı ve ıslak kıyı. 37 Metal ve WebGPU çifti. M3 Pro’da sabit 1080p kare süresi 22,02 ms’den 28,46 ms’ye çıktı. Su kadraj dışındayken üç geçiş de atlandı.', 'output/lake/README.md output/lake/lake.mp4 output/lake/lake.png output/lake/shore.png output/lake/low-webgpu.png output/lake/editor.png output/lake/parity.tsv output/lake/metal.txt output/lake/webgpu.txt game/lake.ts scripts/lake-land.mjs assets/nature/lakebed.glb src/renderer/lake.rs src/shaders/lake.wgsl examples/lake_check.rs', ['W01']),
    done('W07', 'Göl yansımasında görünmeyen ağaç ve yüzeyler', 'Tam çözünürlükte rüzgâr ve dalga payıyla eleme. M3 Pro 1080p turunda yansıma ışığı %32,6 daha az piksel işledi, üçgen sayısı %5,6 azaldı. Tüm sahne 40,1 → 42,1 FPS. 16 ham tampon ve 68 eşlenmiş kare kontrol edildi. 60 FPS açık hedef.', 'output/lake/visibility.md output/lake/visibility/metal.txt output/lake/visibility/webgpu.txt output/lake/visibility/parity.tsv output/lake/visibility/metal-diff.tsv output/lake/visibility/web-diff.tsv src/renderer/lake_view.rs src/renderer/lake_ranges.rs src/renderer/shadow_test.rs examples/lake_culling.rs', ['W02']),
    done('W03', 'Orman nehri', 'B onaylandı. 36 m boyunca 3,6 m alçalan yatakta sabit kayaları dolaşan akış, köpük ve ıslak kıyı. Eğimde ekran yansıması, düzlükte göl aynası. 37 Metal ve WebGPU çifti. M3 Pro 1080p turunda 42,4 FPS. Açılışta 31,66 ms. 60 FPS hedefi açık.', 'roadmap/RIVER.md output/river/README.md output/river/river.png output/river/river.mp4 output/river/top.png output/river/low-webgpu.png output/river/metal.txt output/river/tour.tsv output/river/parity.tsv output/river/lake-check.tsv game/river.ts scripts/river-land.mjs src/shaders/river.wgsl examples/river_check.rs', ['W02']),
    done('W04', 'Deniz · Ege Koyu', 'B onaylandı. 48 × 30 m kıyıda canlı sığ su, köpük, sıçrama ve yavaş kuruyan kum. C için dalga önü verisi saklanıyor. 810 karelik akış testi ve 37 eşlenmiş Metal ve WebGPU çifti. M3 Pro 1080p turunda 45,1 FPS. 60 FPS henüz sağlanmadı.', 'roadmap/SEA.md output/sea/README.md output/sea/sea.mp4 output/sea/sea.png output/sea/break.png output/sea/shore-webgpu.png output/sea/metal.txt output/sea/tour.tsv output/sea/parity.tsv output/sea/solver.txt output/sea/swash.png game/sea.ts scripts/sea-land.mjs src/renderer/sea.rs src/shaders/surf.wgsl src/shaders/sea.wgsl examples/sea_check.rs', ['W01']),
    done('W05', 'Açık okyanus', 'B onaylandı. Üç FFT katmanı, uzakta süzülen güneş parıltısı ve köpük, koya ortak dalga girişi. C için bölgesel etki çizimden ayrılabilir. 37 okyanus ve 37 koy kare çifti. M3 Pro 1080p Quality turunda okyanus 124,3 FPS, koy 45,0 FPS. Koyun süresi 0,57 ms arttı.', 'roadmap/OCEAN.md output/ocean/README.md output/ocean/ocean.mp4 output/ocean/ocean.png output/ocean/ocean-webgpu.png output/ocean/high.png output/ocean/far.png output/ocean/metal.txt output/ocean/fft.txt output/ocean/solver.txt output/ocean/parity.tsv output/ocean/cove-parity.tsv output/ocean/tour.tsv output/ocean/glints.tsv game/ocean.ts scripts/ocean-land.mjs src/renderer/ocean.rs src/shaders/fft.wgsl src/shaders/ocean.wgsl examples/ocean_check.rs', ['W01', 'W04']),
    done('W06', 'Su sahnelerinin bütçesi', 'Aynı sürüm ve 1080p Quality ile 5.760 zaman örneği, 16 GPU profili ve 296 Metal ve WebGPU kare çifti. Göl, nehir ve koyda ana kamera geometrisi, okyanusta bulutlar en uzun aşama. M3 Pro üzerinde ilk üç sahne su kapalıyken de ortalamada 16,67 ms sınırını aştı.', 'output/water/README.md output/water/index.html output/water/data.js output/water/summary.tsv output/water/timings.tsv output/water/stages.tsv output/water/plants.tsv output/water/parity.tsv output/water/build.txt scripts/check-water.mjs scripts/water/web.mjs scripts/water/metal.mjs scripts/water/report.mjs scripts/water.test.mjs roadmap/OCEAN.md', ['W02','W03','W04','W05']),
  ] },
  { id: 'LAND', scope: 'future', title: 'Prosedürel arazi', items: [
    done('A01', 'Tekrarlanabilir arazi üretimi', 'B onaylandı. Dağ Vadisi 256 parça, 524.288 üçgen ve 15.165 ortak kenar ve köşe noktası içeriyor. Ayrı üretimlerde aynı tohum aynı sonucu verdi. Metal’de 16 karede kamera, güneş ve yansıma derinlikleri eşleşti. İki sürüm için Metal ve WebGPU görüntüleri, süreler ve native süreç belleği kaydedildi.', 'roadmap/TERRAIN.md output/valley/README.md output/valley/valley.png output/valley/valley.mp4 output/valley/valley-webgpu.png output/valley/editor.jpg output/valley/grid.txt output/valley/depth.txt output/valley/tiles.tsv output/valley/summary.tsv output/valley/terrain.tsv output/valley/load.tsv game/valley.ts game/valley-field.ts scripts/valley-land.mjs scripts/check-valley-grid.mjs scripts/check-valley.mjs scripts/valley-bench.mjs src/renderer/terrain_tiles.rs assets/nature/valley.glb'),
    done('A02', 'Arazi, bitki ve su birleşimi', 'Dağ Vadisi’nde 444 çamın tüm taban örnekleri zemine oturdu. 2.106 model parçasında ve 1.380 çakılda temas doğrulandı. Orman Nehri’nde 80 sabit taş yatağa değiyor. 74 Metal ve WebGPU kare çifti kaydedildi. M3 Pro 1080p vadi turunda ek ayrıntılarla Metal süresi 1,30 ms, WebGPU süresi 0,52 ms arttı.', 'roadmap/TERRAIN.md output/contact/README.md output/contact/bank.mp4 output/contact/bank.png output/contact/ground.tsv output/contact/river.txt output/contact/gravel.txt output/contact/valley-metrics.tsv output/contact/river-metrics.tsv output/contact/summary.tsv output/contact/load.tsv output/contact/depth.txt game/valley-contact.ts game/valley.ts scripts/check-valley-contact.mjs scripts/check-river-contact.mjs scripts/footprint.mjs scripts/gravel.mjs scripts/shrub.mjs', ['A01','W03']),
  ] },
  { id: 'WORLD', scope: 'future', title: 'Büyük sahne ve açık dünya', items: [
    done('B01', 'Genel sahne LOD’u', 'B onaylandı. Vadi taşları ve otomobilde yakın ve dönüş derinliği eşleşti. 16 uzak görünümde en büyük siluet farkı bir piksel. Beş ayrıntı düzeyinde 340 taşın teması korundu. M3 Pro 1080p turunda kameraya %3,12 daha az taş üçgeni gönderildi. Çizim çağrıları arttı. Metal ve WebGPU sürelerinde güvenilir hız kazancı görülmedi.', 'roadmap/WORLD.md output/static-lod/README.md output/static-lod/valley-lod.png output/static-lod/valley-full.png output/static-lod/car-lod.png output/static-lod/car-full.png output/static-lod/shore-webgpu.png output/static-lod/car-near-webgpu.png output/static-lod/summary.tsv output/static-lod/levels.txt output/static-lod/static.tsv output/static-lod/load.tsv output/static-lod/web-load.tsv output/static-lod/depth.txt output/static-lod/edges.tsv output/static-lod/contact.tsv output/static-lod/car-summary.tsv output/static-lod/valley-summary.tsv src/lod/rigid.rs src/lod.rs src/renderer/shadow_test.rs scripts/check-static.mjs scripts/check-static-contact.mjs scripts/valley-bench.mjs', ['A02']),
    done('B02', 'Bölgesel yükleme ve boşaltma', 'B onaylandı. Vadinin yükseklikleri sabit kalıyor. 64 bölgenin yüzey ayrıntısı önden geliyor. Metal ve WebGPU’da platform başına 708 karede yakın alan hazırdı. İki turda 16,66 MB okundu. Arazi tamponlarının tepe boyutu %18,5 azaldı. Gecikme deneyinde 68 kare tabana dayandı. M3 Pro uzun turu 36,9 FPS. 60 FPS açık.', 'roadmap/WORLD.md output/streaming/README.md output/streaming/valley.png output/streaming/summary.tsv output/streaming/memory.tsv output/streaming/comparisons.tsv output/streaming/fault.tsv output/streaming/checks.txt src/stream.rs scripts/check-stream.mjs', ['B01']),
    done('B03', 'Uzak koordinatlarda kararlılık', 'B onaylandı. 1, 10 ve 100 km’de ölçüm yapıldı. 100 km’de 0,5 mm’lik 200 kamera adımında kayıp 187’den sıfıra indi. İki yönlü geçişte Metal kamera, gölge ve ayna derinlikleri eşleşti. Vadi ve okyanus Metal ve WebGPU’da karşılaştırıldı. Vadi standart turunda M3 Pro 46,8–47,1 FPS.', 'roadmap/WORLD.md output/distance/README.md output/distance/index.html output/distance/checks.txt output/distance/valley.tsv output/distance/ocean.tsv output/distance/valley.png ts/engine.ts src/scene.rs scripts/check-distance.mjs', ['B02']),
  ] },
  { id: 'PHYS', scope: 'future', title: 'Fizik', items: [
    done('R01', 'Fizik altyapısı seçimi', 'Aynı M3 Pro üzerinde iki motor karşılaştırıldı. Kullanıcı Rapier 3D f64 ve sert temas ayarını onayladı. Bağımlılık ve lisanslar Mac ve web dağıtımına eklendi.', 'roadmap/PHYSICS.md output/physics/README.md output/physics/index.html output/physics/quality.tsv output/physics/timing.tsv benchmarks/physics/src/main.rs Cargo.toml Cargo.lock scripts/physics-licenses.mjs licenses/physics/THIRD-PARTY.txt', ['B03']),
    done('R02', 'Çarpışma ve sabit zaman adımı', 'TS body seçeneği onaylandı. Fizik Atölyesi 120 Hz adımla çalışıyor. Merkezde ve 100 km’de, 30/60/120 Hz kare süreleri ile 24 koşuda fizik sonuçları eşleşti. Dört kamera geçişiyle 19 gövde 4,53 saniyede durdu. Metal ve WebGPU’da sekizer kare doğrulandı. M3 Pro’da 1080p turu 70,8–71,3 FPS.', 'output/physics/workshop/README.md output/physics/workshop/physics.mp4 output/physics/workshop/metal.png output/physics/workshop/web.png output/physics/workshop/steps.tsv output/physics/workshop/summary.tsv output/physics/workshop/checks.txt output/physics/workshop/sizes.tsv src/physics.rs src/physics/tests.rs src/physics/trace.rs src/scene.rs ts/engine.ts game/physics.ts scripts/check-physics-steps.mjs scripts/check-physics-render.mjs', ['R01']),
  ] },
  { id: 'ANIM', scope: 'future', title: 'Animasyon', items: [
    {
      ...next('N01', 'glTF iskeleti ve klipler', 'CPU, karede bir kez GPU hesabı ve çizim başına köşe hesabını karşılaştır. Ortak GPU pozu seçeneği B’yi öner ve onay bekle. Animasyonun TypeScript API’si ayrı bir karar.', ['R02'], 'decision'),
      files: ['roadmap/ANIMATION.md'],
    },
    idea('N02', 'Klip geçişleri ve oyun kontrolü', 'Klipler arasında kesintisiz geçiş ve oyun olaylarıyla zamanlamayı iki platformda sına.', ['N01']),
  ] },
  { id: 'SOUND', scope: 'future', title: 'Ses', items: [
    idea('S01', 'Oynatma ve mekânsal ses', 'Ses kaynağının uzaklık ve yöne göre davranışını aynı TS sahnesinde karşılaştır.'),
    idea('S02', 'Ses ve yaşam döngüsü', 'Duraklatma, sahne değişimi ve sıcak yenilemede sızıntı ve tekrarlı oynatmayı önle.', ['S01']),
  ] },
  { id: 'PARITY', scope: 'future', title: 'Uzun vadeli Three.js kapsamı', items: [
    idea('U01', 'Kullanım örneklerine göre açıkları çıkar', 'Model, malzeme, animasyon, etkileşim ve özel efekt örneklerinden bir uyumluluk tablosu oluştur. Yeni kapsamı ayrı tartış.'),
  ] },
]

// Kabul ölçütleri ayrı bir görünüm. Aynı işi ikinci kez sayma.
export const goals = [
  { title: 'Aynı TS oyunu Mac ve web’de', needs: ['C02','C03','C04','C05'], note: 'Ortak oyun paketi ve dört sahnede 148 eşlenmiş sabit ve hareketli kare çifti.' },
  { title: 'Ayarsız görüntü Three.js’i aşsın, UE5’e yaklaşsın', needs: ['T01','D01','D02','D03','D04'], note: 'Three.js karşılaştırması varsayılan WebGL ve elle aydınlatılmış sürümü kapsıyor.' },
  { title: 'Bir glTF modeli aynı kalite hattında', needs: ['M01','M02','M03'], note: 'Değiştirilmemiş fener örneği. Statik glTF alt kümesi sınandı.' },
  { title: 'M1 MacBook’ta 1080p ve 60 FPS', needs: ['D06','D07'], note: 'M3 Pro ölçümü ayrı tutulur. Yoğun ormanda M1 için 60 FPS sözü vermek erken.' },
]
export const priority = ['N01']
