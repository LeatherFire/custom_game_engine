# Luma için teknoloji takibi

26 Aralık 2026 · [İş planı](../ROADMAP.md) · [Unreal karşılaştırması](unreal/README.md) · [Önceki kaynak incelemesi](REFERENCES.md)

**Öncelik yeni oyun yapabilmek.** [J05](RUST-GAME.md) için Rust ve WebGPU sürümlerini koruduk. [Q03-B](MODEL-CHECK.md) sırasında yalnız geliştirme için ayrı bir Khronos doğrulayıcısı kullandık. Oyuncuya bağımlılık eklenmedi. [AI02-B](DIAGNOSTICS.md) için mevcut TypeScript ve Node araçlarını kullandık.

## Oyun geliştirme

### J07 · Geliştirici önizlemesi

26 Aralık 2026 · [S1](PROJECTS.md#j07--geliştirici-önizlemesi) · [Sürüm araçları](../scripts/preview/doctor.mjs)

- [Unreal paketleme](https://dev.epicgames.com/documentation/en-us/unreal-engine/build-operations-cooking-packaging-deploying-and-running-projects-in-unreal-engine) derleme, içerik hazırlığı, dağıtım ve çalıştırmayı ayırıyor. Luma’nın J01 paketleyicisi varlıkları ve lisansları zaten seçiyor. Onu üç oyun için yeniden kullanıp yerelde hazırlanmış bir sürümü yeniden açarak sınamayı seçtik. Uzak derleme, yeni kurucu, kendi kendini güncelleme veya J06 proje yöneticisi eklenmedi.
- [Git archive](https://git-scm.com/docs/git-archive) bir commit’i dışa aktarır. [Git LFS](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-git-large-file-storage) kanıtlarının yer tutucuları pakette kalır. [npm ci](https://docs.npmjs.com/cli/v11/commands/npm-ci/) ve kilitli Cargo sürümleri temiz kaynak üzerinde çalışır. [Node ESM](https://nodejs.org/api/esm.html#importmetamain) giriş denetimi ve [TypeScript desteği](https://nodejs.org/api/typescript.html) için sürüm kontrolü var. Node 25.9.0 ve Rust 1.93.1 ile denendi. İki hedefin kilitli normal bağımlılığı [wide 1.8.0](https://docs.rs/crate/wide/1.8.0/source/Cargo.toml) en az Rust 1.90 istiyor.
- [Cargo](https://doc.rust-lang.org/cargo/reference/environment-variables.html) ile [rustc kaynak yolu eşleme](https://doc.rust-lang.org/rustc/remap-source-paths.html) Mac ve WASM dosyalarına geliştirme makinesinin ev dizininin yazılmasını önler. Eşleme tek başına yeterli kabul edilmiyor. Önceki J01 ikililerinde Cargo dosya yollarına rastladık. [Ortak denetim](../scripts/projects/distribution.mjs) artık her bağımsız oyunun dağıtım ikilisini tarıyor. J07 ayrıca arşivin tamamını denetliyor.
- [egui-winit 0.32.3](https://github.com/emilk/egui/tree/af96e0373c18477b77236e2bfc89735af007b1c2/crates/egui-winit) ve [web-time 1.1.0](https://docs.rs/crate/web-time/1.1.0) MIT veya Apache 2.0. Editörün [mevcut bildiriminde](../scripts/mac/Editor-Licenses.txt) Apache 2.0 seçildi. Motor ve değişiklikler için [MPL 2.0 açıklaması](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) ve eşleşen kaynaklar pakette. Yeni ana kütüphane yok.
- [Apple dağıtım belgeleri](https://developer.apple.com/developer-id/) ve [macOS güvenlik bilgileri](https://support.apple.com/tr-tr/102445) doğrultusunda yerel ad hoc imzayı, Developer ID imzasını ve noter onayını ayrı kaydediyoruz. Web için [WebGPU](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API) ve yerel HTTP veya HTTPS gerekiyor.

### U05 · Küçük kayıt ve karakter

26 Aralık 2026 · [K1, H1](PARITY.md#u05--oyun-apisi) · [Deney](../output/trail/README.md)

- [Apple dizin kılavuzu](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileSystemOverview/FileSystemOverview.html) ile kullanıcıya ait Application Support alanını seçtik. [Rust 1.93.1](https://doc.rust-lang.org/std/fs/fn.rename.html) ile aynı dizinde eksiksiz yazılmış geçici dosyayı yeniden adlandırıyoruz. Hata durumunda önceki kayıt okunabiliyor. Zorla güç kesilmesi sınanmadı.
- [MDN localStorage](https://developer.mozilla.org/en-US/docs/Web/API/Window/localStorage) aynı origin içinde kalır. [Web Storage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API) eşzamanlı çalışır. Oyun yalnız işaret ve silme olaylarında yazıyor. Üst sınır 16 KiB. Büyük dünyalarda veya çoklu yuvalarda IndexedDB ve arka plan yazmayı yeniden değerlendir. [Unreal SaveGame](https://dev.epicgames.com/documentation/en-us/unreal-engine/saving-and-loading-your-game-in-unreal-engine) ile [Godot kayıt öğreticisi](https://docs.godotengine.org/en/stable/tutorials/io/saving_games.html) karşılaştırma kaynakları. Belge kodu alınmadı.
- H1 mevcut Rapier adımından konum ve mesafe alır. Ayrı hareket simülasyonu yok. [serde_json](https://github.com/serde-rs/json) 1.0.157, MIT veya Apache 2.0. Oyun iki ses döngüsü ve özgün iki adım kullanır. Çevrimdışı [Three.js r187](https://github.com/mrdoob/three.js/blob/r187/LICENSE) MIT altında geometri üretir. Oyuncuda Rust ve wgpu çalışır. [Poly Haven CC0](https://polyhaven.com/license) orman ve kıyı varlıklarının [kaynakları](../assets/nature/LICENSE.md) paketle birlikte gelir. Yeni çalışma zamanı kütüphanesi eklenmedi.

- [winit 0.30.13](https://docs.rs/winit/0.30.13/winit/event/enum.WindowEvent.html#variant.Occluded) Apache 2.0. Test penceresi örtüldüğünde 24 karelik açılış denemesi ilerleyemedi. Yalnız `--smoke` örtülü pencerede gerçek Metal yüzeyine çizimi sürdürür. Olağan oyun, süre deneyi, ses ve sıfır boyutlu pencere davranışı korunur.

### UI03 · Native sahne editörü

20 Aralık 2026 · [B kararı](UI.md#ui03--native-sahne-editörü) · [Deney kaydı](../output/editing/README.md)

- **macOS menü çubuğu.** [Apple’ın arayüz kılavuzu](https://developer.apple.com/design/human-interface-guidelines/the-menu-bar) uygulama, dosya, düzenleme, görünüm, pencere ve yardım menülerinin sırasını tarif eder. Luma’da dosya işlemleri Sahne menüsündedir. [winit 0.30.13](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/macos/menu.rs) uygulama menüsünü kurar. [Editör](../src/editor/mac_menu.rs) aynı [AppKit ana menüsüne](https://developer.apple.com/documentation/appkit/nsapplication/mainmenu) beş menü ekler. Pencere içindeki araçlar ve menüler aynı [komutları](../src/editor/controller.rs) kullanır. Metin odağında ⌘Z ve ⇧⌘Z metne ayrılır.
- **Sürüm ve lisans.** [Cargo.lock](../Cargo.lock) içindeki [objc2 0.5.3](https://github.com/madsmtm/objc2/blob/5237cbf081d04ef75a1f6a207b4018e7c1ae7438/LICENSE.txt), [objc2-app-kit ve objc2-foundation 0.2.2](https://github.com/madsmtm/objc2/blob/e282618be4c3a3b9542957e0c8540e9588472ce8/LICENSE.txt) zaten winit üzerinden kullanılıyordu. macOS editörü bu üç MIT paketine doğrudan bağlanır. [Bildirimler](../scripts/mac/Editor-Licenses.txt) editör paketine girer. Yeni paket veya sürüm eklenmedi.
- **Dönüşüm araçları.** [Epic’in nesne dönüştürme kılavuzu](https://dev.epicgames.com/documentation/en-us/unreal-engine/transforming-actors-in-unreal-engine) tutamaç ve sayısal alanlarla düzenlemeyi birlikte gösterir. Luma’nın [tutamaçları](../src/editor/gizmo.rs) mevcut [egui 0.32.3](https://github.com/emilk/egui/blob/0.32.3/Cargo.toml) ve [glam 0.30.10](https://github.com/bitshifter/glam-rs/blob/0.30.10/Cargo.toml) ile çalışır. İkisi de MIT veya Apache 2.0 sunar. Taşıma ve döndürmede dünya veya nesne eksenleri seçilebilir. Dönmüş bir nesnede kayma oluşmaması için ölçek nesne eksenlerini kullanır. [Deneyde](../src/editor/gizmo_tests.rs) panel taşınınca tutamacın tıklama konumunu, [işlem geçmişinde](../src/editor/edit.rs) ise tek sürüklemenin tek adımda geri alınmasını denetle.
- **Alternatif.** [transform-gizmo 0.11.0](https://github.com/urholaukkarinen/transform-gizmo/releases/tag/0.11.0) hazır taşıma, döndürme ve ölçekleme araçları sunar. [MIT veya Apache 2.0 lisanslı sürüm](https://github.com/urholaukkarinen/transform-gizmo/blob/0.11.0/Cargo.toml) Rust 1.96 ister. [egui bağlantısı](https://docs.rs/crate/transform-gizmo-egui/0.11.0) egui 0.36 ister. Yerel araçlar Rust 1.93.1 ve egui 0.32.3. [Eski 0.7.0 bağlantısı](https://docs.rs/crate/transform-gizmo-egui/0.7.0) egui 0.32 ile uyumlu olsa da sürükleme, sahne kimliği ve geri alma yine Luma’ya bağlanmalı. UI03’te mevcut araçları genişlettik. Çoklu seçim gerekirse iki çözümü aynı kamera, uzak koordinatlar ve geri alma deneyiyle tekrar karşılaştır.

### UI04 · Native editör çalışma alanı

20 Aralık 2026 · [Yerleşim ve kullanım](UI.md#ui04--native-editör-çalışma-alanı) · [Deney kaydı](../output/workspace/README.md)

- **İş akışı.** [Epic’in Unreal Editor kılavuzu](https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-editor-interface) sahne ağacı, seçime bağlı ayrıntılar ve içerik tarayıcısının birlikte kullanımını gösterir. [Godot’un editör kılavuzu](https://docs.godotengine.org/en/stable/tutorials/editor/customizing_editor.html) panel taşıma, boyutlandırma ve düzeni geri yüklemeyi anlatır. Luma bu etkileşimleri tek bir Metal penceresinde sunar. İki projeden kod, simge veya görsel aktarılmadı.
- **Mevcut çözüm.** [egui 0.32.3](https://github.com/emilk/egui/blob/0.32.3/Cargo.toml) ve [egui-winit 0.32.3](https://docs.rs/crate/egui-winit/0.32.3/source/Cargo.toml) aynı sürümü kullanır. [egui_wgpu_backend 0.35.0](https://github.com/hasenbanck/egui_wgpu_backend/blob/1e3a07f859d5a9be6fd758bf3cb77d12e5b8a102/Cargo.toml) egui 0.32 ve wgpu 26 ile uyumludur. Üç paket de MIT veya Apache 2.0 seçeneği sunar. [Luma’nın sürümleri](../Cargo.lock) winit 0.30.13 ve wgpu 26.0.1. UI04 ek bağımlılık getirmez. Oyuncu ve web hedefleri editörün panel ve pencere kodunu almaz.
- **Alternatif.** [egui_dock 0.17.0](https://docs.rs/egui_dock/0.17.0/egui_dock/) egui `^0.32` ister. [MIT lisanslıdır](https://github.com/Adanos020/egui_dock/blob/master/LICENSE). `DockState` içinde bölünebilen bir ağaç ve birden fazla yüzey yönetebilir. UI04’te dört sekme grubu ve ortada tek 3B alan yeterli. [Luma’nın yerleşimi](../src/editor/dock.rs) bu alanın sınırını hem çizime hem girdiye verir. Ayırıcı sürüklenirken yalnız kılavuz çizgisi hareket eder. Yeni boyut bırakıldığında uygulanır. Böylece her işaretçi hareketinde görüntü kaynaklarını yeniden kurmak gerekmez. Serbestçe iç içe bölmeler veya yüzen paneller gerekirse ek bakımı ve sürüm uyumunu yeniden karşılaştır. Ayrı işletim sistemi pencerelerinin olay ve yüzey yönetimi ayrıca ele alınmalı.

### UI02 · Oyuncu arayüzü

[C kapsamı](UI.md#ui02--oyun-içi-menü-ve-göstergeler) ve T1 ile P1 onaylandı. [Fener Rotası](../output/ui/README.md) bu seçimin iki hedefteki ölçümlerini içerir.

- **Yerleşim.** [Taffy 0.12.2](https://docs.rs/taffy/0.12.2/taffy/) esnek kutu ve ızgara düzeni hesaplar. [Kaynak ve MIT lisansı](https://github.com/DioxusLabs/taffy/blob/bb351fcc056c93dbb967292acc4242a5d1c46b3c/LICENSE.md). T1’de yerleşim için Taffy, metin ölçümü ve denetimler için egui kullanılıyor. T2’de [egui’nin kendi düzeni](https://docs.rs/egui/0.32.3/egui/) kullanılır. Karşılaştırma için aynı ayar listesini dar ekranda tek, geniş ekranda iki sütuna geçir. Metin taşmasını, yeniden yerleşim süresini ve büyük listede işlenen satır sayısını ölç.
- **Çizim.** [egui 0.32.3](https://github.com/emilk/egui/blob/0.32.3/Cargo.toml) ve [egui_wgpu_backend 0.35.0](https://github.com/hasenbanck/egui_wgpu_backend/blob/1e3a07f859d5a9be6fd758bf3cb77d12e5b8a102/Cargo.toml) MIT veya Apache 2.0. Bu ikili [Metal editöründe](../output/editor.md) wgpu 26 ile çalışıyor. WebGPU’da arayüzü aynı dokunun sRGB görünümüne çizerek yarı saydam alanlardaki koyulaşmayı giderdik. Kendi çizicimizi yazarsak metin için [glyphon 0.9](https://docs.rs/crate/glyphon/0.9.0) wgpu 25, [0.10](https://docs.rs/crate/glyphon/0.10.0) wgpu 28 istiyor. Her iki sürümde [MIT, Apache 2.0 veya Zlib](https://docs.rs/crate/glyphon/0.9.0/source/Cargo.toml) seçilebiliyor. [0.10.0 arşivindeki](https://static.crates.io/crates/glyphon/glyphon-0.10.0.crate) bildirim de kontrol edildi. İki sürüm de mevcut aygıtla doğrudan eşleşmiyor.
- **Yazı tipleri.** [epaint_default_fonts 0.32.3](https://github.com/emilk/egui/blob/0.32.3/crates/epaint_default_fonts/Cargo.toml) kod lisansına ek olarak OFL 1.1 ve Ubuntu Font Licence 1.0 bildiriyor. Yerel arşivde dört TTF dosyası toplam 1.407.752 bayt. `fc-query` ile Ubuntu Light ve Hack içinde ÇĞİÖŞÜçğıöşü gliflerini kontrol ettik. [Dört yazı tipinin bildirimleri](../licenses/ui/THIRD-PARTY.txt) oyuncu paketine [J01 lisans aracıyla](../scripts/projects/notices.mjs) giriyor. Türkçe düğme metinleri iki hedefte incelendi.
- **Odak.** [Epic CommonUI](https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-advanced-multiplatform-user-interfaces-with-common-ui-for-unreal-engine) katmanlara göre girdi yönlendirmeyi, [W3C diyalog örüntüsü](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) açılışta, klavye gezinmesinde ve kapanışta odağı tarif ediyor. Bunları davranış deneyi olarak kullan. Tuşla gezinebilmek tek başına ekran okuyucu uyumunu kanıtlamaz.

**Başlangıç ölçümü · a086c1c.** Her hedefte `cargo tree --offline --locked --target HEDEF --edges normal,no-proc-macro --prefix none --format '{p}'` komutunu varsayılan özelliklerle ve `--features editor` ile çalıştırdık. Luma hariç benzersiz paket ve sürüm çiftleri sayıldı. Her dört ağaçta yalnız wgpu 26.0.1 var. Önceki UI01 ölçümünde derleme bağımlılıkları da sayılıyordu.

| Hedef | Varsayılan | editor açık | egui |
|---|---:|---:|---|
| aarch64-apple-darwin | 139 | 153 | Yalnız editörde |
| wasm32-unknown-unknown | 103 | 103 | İkisinde de yok |

**UI02 sonrasında** aynı sayımla Mac’te 154 normal bağımlılık ve editor özelliğiyle 156, WebAssembly’de her iki durumda 118 bağımlılık var. Eklenen 15 paket ve sürüm çifti, arayüz kullanmayan oyuncuyu da büyütüyor. [Paket ölçümü](../output/ui/README.md) aynı J01 oyununa göre karşılaştırır. Her hedefte yalnız wgpu 26.0.1 var. egui-winit ve Luma’nın editör paneli yalnız Mac editöründe etkin.

### J01 · İki dil için aynı proje araçları

[cargo-generate 0.25.1](https://github.com/cargo-generate/cargo-generate/releases/tag/v0.25.1) Git şablonundan proje oluşturabiliyor. [MIT veya Apache 2.0](https://github.com/cargo-generate/cargo-generate/blob/v0.25.1/Cargo.toml). Rust şablon sayısı artarsa değerlendir. Bugün TS ve Rust için iki küçük yerel şablon, ortak varlık listesi ve AI02 bağlantısı yeterli. J05 paketleyicisini genişlettik. Yeni bağımlılık eklemedik. Deneyde Node 25.9.0, TypeScript 5.9.3, esbuild 0.28.2, Cargo 1.93.1 ve wasm-bindgen 0.2.114 kullanıldı.

[Cargo derleme iletilerinden](https://doc.rust-lang.org/cargo/reference/external-tools.html) gerçek çıktı yolunu ve özellikleri oku. [metadata biçim 1](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) ile [hedefe göre bağımlılık ağacını](https://doc.rust-lang.org/cargo/commands/cargo-tree.html) birleştir. [Bildirim aracı](../scripts/projects/notices.mjs) bu örneklerde Metal için 139, WebAssembly için 103 normal Cargo bağımlılığı buldu. Bu sayılar nihai ikilide kalan kod miktarını göstermez. Arşivinde tam metin bulunmayan kaynaklarda sabit revizyon kullanıldı. Örneğin [wgpu 26.0.1 için MIT](https://github.com/gfx-rs/wgpu/blob/0c978d0d46c7eaf68f6d1ecf2ea1bd03a96b7c47/LICENSE.MIT). [Poly Haven gökyüzü](https://polyhaven.com/license) ve [Microsoft feneri](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/Lantern/README.md#legal) CC0.

[Dört paket](../output/projects/README.md) oyun kaynakları silindikten sonra açıldı. Her web dağıtımı yalnız beklenen dosyaları istedi. [Apple’ın dağıtım testi yazısı](https://developer.apple.com/forums/thread/130560) aynı makinedeki önceki açılışların etkisini anlatıyor. Boş çalışma diziniyle yapılan deneye ek olarak temiz bir Mac’te ilk açılışı kaydet.

### J05 · Aynı Rust davranışını tarayıcıda sınamak

[wasm-bindgen-test](https://wasm-bindgen.github.io/wasm-bindgen/wasm-bindgen-test/browsers.html) Rust testlerini gerçek tarayıcıda çalıştırabiliyor. Varsayılan ortam Node.js. Luma’nın [kilit dosyasındaki](../Cargo.lock) `wasm-bindgen 0.2.114` ile eşleşen test paketi [0.3.64, MIT veya Apache 2.0](https://github.com/wasm-bindgen/wasm-bindgen/blob/0.2.114/crates/test/Cargo.toml). Daha yeni [0.3.80](https://github.com/wasm-bindgen/wasm-bindgen/blob/0.2.130/crates/test/Cargo.toml) ise 0.2.130 istiyor.

**Sonuç.** [Mevcut Chrome test yaklaşımını Kehribar’a uyarladık](../games/amber/verify/browser.mjs). [Metal ve WebGPU verisi](../output/rust-game/README.md) elde edildi. Bir sahne komutundaki farkı görüntüden ayırmak zorlaşırsa tarayıcıda yalnız oyun mantığını çalıştır. Aynı girdide Mac ve WASM için 100 km ötede konum, silinen kimlik ve hatalı komutun sahneye etkisini karşılaştır. Görüntü ve canlı sunum ayrıca ölçülsün.

### Q03 · glTF hatasının kaynağını bulmak

[Khronos glTF-Validator](https://github.com/KhronosGroup/glTF-Validator) glTF 2.0 yapısını ve kaynakları denetleyerek JSON raporu üretiyor. Apache 2.0. Modelin ve dokuların lisansları ayrıca incelenmeli.

[Geliştirme aracı](../scripts/models/validator/package-lock.json) 2.0.0-dev.3.10 sürümüne sabitlendi. [Sonuçlarda](../output/models/README.md) 12 özgün dosyanın hiçbirinde şema hatası yokken Luma iki modeli çizemedi. Eksik dosya, geçerli olup desteklenmeyen özellik ve görüntü incelemesi ayrı tutuldu.

### M06 · Işığı dağıtarak geçiren malzemeler

20 Aralık 2026 · [C kararı](MODEL-CHECK.md#m06--ince-malzemede-renkli-ışık) · [Levha hesabı](../scripts/scattering/reference.mjs) · [36 durum](../output/scattering/reference.tsv)

- **glTF 2.0** · Khronos’un 8 Aralık sürümünde [dağınık geçirgenlik](https://github.com/KhronosGroup/glTF/blob/5fee79829eb718a9a62c5913de82ef0b02f81f05/extensions/2.0/Khronos/KHR_materials_diffuse_transmission/README.md) sürüm adayıydı. Miktar dokusunun alfa kanalı ve renk dokusunun sRGB kanalları bağımsızdır. Geçen payı ön yüzün dağınık yansımasından düş. Fresnel yansımasını koru. Cam geçişi varsa kalan payı böl. Onaylı [hacim uzantısı](https://github.com/KhronosGroup/glTF/blob/5fee79829eb718a9a62c5913de82ef0b02f81f05/extensions/2.0/Khronos/KHR_materials_volume/README.md) kalınlık için yeşil kanalı kullanır. Yol uzunluğu ve sönüm mesafesi aynı birime çevrilir. Bu uzantıda hacim içi saçılma katsayısı sıfır kabul edilir.
- **Taslaklar** · [KHR_materials_volume_scatter](https://github.com/KhronosGroup/glTF/pull/2453) 30 Kasım’da ana dala alınmadan kapandı. İnce yüzey ve hacim davranışlarını birleştirmeyi öneren [KHR_materials_scatter](https://github.com/KhronosGroup/glTF/pull/2579) hâlâ açık. Bir malzemenin soğurma renginden saçılma payı çıkarılamaz.
- **Yöntem** · [PBRT’nin ışın geçirgenliği](https://www.pbr-book.org/4ed/Volume_Scattering/Transmittance) homojen ortamda Beer–Lambert hesabını açıklar. [Hanrahan ve Krueger](https://graphics.stanford.edu/papers/subsurface/) katmanları, [Jensen ve diğerleri](https://graphics.stanford.edu/~srm/publications/SG01-subsurf-abstract.html) ışığın yüzey altında komşu noktalara taşınmasını ele alır. [UE 5.9 Substrate](https://dev.epicgames.com/documentation/unreal-engine/overview-of-substrate-materials-in-unreal-engine) renk kanalı başına ortalama serbest yol ve saçılma profilleri sunar. Luma’nın tek noktadaki sönüm hesabı bu yanal yayılımı ölçemez.
- **Bağımsız deney** · Homojen levhaya dik giren birim ışının enerjisini, sınır yansıması olmadan izledik. Yeşil kanalda 21 cm boyunca doğrudan geçen pay %9,07. Aynı sönümde etkileşimlerin %80’ini [izotropik saçılma](https://www.pbr-book.org/4ed/Volume_Scattering/Phase_Functions) olarak seçince ayrıca %12,93 ileri, %27,41 geri dağıldı. %50,60 soğuruldu. İleri saçılan ışığın yanal yayılımı (RMS) 16,66 cm. 96’dan 192 hücreye geçişte en büyük akı farkı 0,000406’nın altında. `node scripts/scattering/reference.mjs --check` ile tekrarla.
- **İki akı** · [Kubelka–Munk](https://opg.optica.org/josa/abstract.cfm?uri=josa-38-5-448) dağınık ışığı ileri ve geri akıya indirger. [Sonlu levha denklemleri](https://lspwww.epfl.ch/publications/colour/fooarfcr_15.pdf#page=45) (109–110) yanal yayılımı vermez. Sönüm katsayısı `σₜ = −ln(renk) / sönüm mesafesi` ve saçılma oranı `a` için deneyde `K = (1 − a)σₜ`, `S = aσₜ / 2` seçtik. [Ortam içindeki yol uzunluğu](https://opg.optica.org/josaa/abstract.cfm?uri=josaa-21-10-1933) değişebildiği için bu katsayılar genellenemez. GPU’da `a = 0,8` yalnız `scattering-check` deneyine aittir.
- **CPU karşılaştırması** · Dik ışınla farkı görmek için [iki akı çözümünü](../scripts/scattering/two-flux.mjs) aynı üç pozitif kalınlıkta ve üç kanalda [karşılaştırdık](../output/scattering/two-flux.tsv). `a = 0,8` için model her örnekte fazla ışık verdi. Toplam iletimde ortalama mutlak fark 0,040383, en büyük fark 0,077019 (21 cm, yeşil). Geri akıda ortalama mutlak fark 0,052563, en büyük fark 0,096743 (33,67 cm, mavi). Bu değerler model farkını ölçer. GPU hesabının doğruluğu ayrıca sınanır. `node scripts/scattering/two-flux.mjs --check` ile tekrarla.
- **Lisans** · [pbrt-v4 kodu](https://github.com/mmp/pbrt-v4/blob/20e41fd83789f12550e2c31b2047898c9e20e46c/LICENSE.txt) Apache 2.0 lisanslı. Khronos metinlerinin kendi telif koşulları var. Kaynaklar yöntem karşılaştırması için kullanıldı. Kod, makale görseli veya Epic içeriği aktarılmadı.

### AI02 → AI03 · Ajan hatayı doğru sahnede mi görüyor?

[Cargo JSON](https://doc.rust-lang.org/cargo/reference/external-tools.html) içindeki `compiler-message` kaydını dosya, satır ve denenen kaynak özetiyle ilişkilendirdik. TypeScript 5.9.3 ve esbuild 0.28.2 projede zaten vardı. [Node SourceMap](https://nodejs.org/api/module.html#sourcemapfindentrylineoffset-columnoffset) ile JSC ve Chrome hataları oyun dosyasına eşlendi. Canlı sorgular gerektiğinde [resmî Rust MCP SDK’sı rmcp 3.16.0](https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.16.0/README.md) yerel standart girdi ve çıktı üzerinden iletişim sunuyor. [Lisans geçişi](https://github.com/modelcontextprotocol/rust-sdk/blob/rmcp-v3.16.0/LICENSE) nedeniyle MIT ve Apache 2.0 kapsamındaki katkıların bildirimlerini kontrol et.

[AI02-B deneyi](../output/diagnostics/README.md) iki hedefte başarılı yükleme, eksik doku, hatalı derleme, çalışma zamanı hatası ve düzeltmeyi ayırdı. AI03 için [MCP kaynakları](https://modelcontextprotocol.io/specification/latest/server/resources) üzerinden sürümlü ve salt okunur görünüm değerlendirilebilir. Önce şema ile erişim sınırlarını netleştir. Yeni sunucu veya SDK eklenmedi.

## Görüntü ve büyük dünyalar

### Q04 ve Q06 · Bevy Solari ile ışık karşılaştırması

[Bevy 0.20](https://bevy.org/news/bevy-0-20/) gerçek zamanlı yol izlemeyi Metal’e taşıdı. [Solari](https://github.com/bevyengine/bevy/blob/v0.20.0/crates/bevy_solari/Cargo.toml) MIT veya Apache 2.0. Bu sürümde macOS için yerleşik gürültü giderici yok. [M2 Max’te bildirilen örnekleyici sınırı](https://github.com/bevyengine/bevy/issues/26131) tek cihaz raporu. M1 ve WebGPU desteği ayrıca kanıt gerektiriyor.

**Deney.** İç mekân testi hazır olunca aynı oda, kamera, güneş ve pozlamayla bağımsız bir Metal referansı al. Kapı açılınca gölgenin geciktiği kareleri, ıslak zeminde titreşimi ve gürültüyü [DDGI ve SSGI](../ARCHITECTURE.md#d-seçeneği--ddgi-ve-ssgi) ile kıyasla. Karşılaştırma mevcut GI kararını değiştirmez.

### B04 · Uzak yerleşimler için meshoptimizer

[meshoptimizer 1.3](https://github.com/zeux/meshoptimizer/releases/tag/v1.3) deneysel olarak yüzeyleri üç boyutlu bir ızgara üzerinden yeniden kurabiliyor. [MIT](https://github.com/zeux/meshoptimizer/blob/v1.3/LICENSE.md). Küçük açıklıklar kapanabilir, teller kaybolabilir ve malzeme ayrıntılarının yeni yüzeye aktarılması gerekir.

**Deney.** İlk köyde uzak yapı grubunun tek bir temsilini çevrimdışı üret. [B01](../output/static-lod/README.md) taşlarda üçgenleri %3,12 azaltırken çizim çağrılarını artırmıştı. Bu kez ikisini, yükleme belleğini ve canlı p95’i birlikte takip et. Geçişte pencere, çatı silueti veya gölge değişirse mevcut ayrıntı düzeylerine dön.

### J04 · wgpu sürüm geçişi

[wgpu 31.0](https://github.com/gfx-rs/wgpu/releases/tag/v31.0.0) Metal’de piksel programından önce derinlik testi istemeyi destekliyor. [31.0.1](https://github.com/gfx-rs/wgpu/blob/v31.0.1/Cargo.toml) MIT veya Apache 2.0 lisanslı. Web hedefinde en az `wasm-bindgen 0.2.127` istiyor. Luma’da [wgpu 26 ve wasm-bindgen 0.2.114](../Cargo.toml) kullanılıyor. [Metal sunum ölçümü](../scripts/live/build-metal.mjs) doğrudan `wgpu-hal 26.0.6` sürümünü denetliyor.

**Deney.** Sürüm yükseltmesi gündeme geldiğinde ayrı dalda önce editör, oyuncu, WASM, komut satırı aracı ve ölçüm kodunu birlikte doğrula. [Yeni WebGPU arka ucunda](https://docs.rs/wgpu/31.0.1/wgpu/struct.Queue.html#method.submit) başarılı gönderimde de `None` dönebilir. Bu değeri hata sayma. [H12-A](../output/reflection-coverage/README.md) ancak destek bildiren aygıtta ve aynı görüntüyle net kazanç bekleniyorsa yeniden incelensin.

## Güncelleme sıklığı

Her yeni özellik öncesinde ilgili satırın sürüm notunu, açık sorunlarını ve lisansını yeniden kontrol et. Yeni bulgu kararı değiştiriyorsa tarihi, ilgili iş kimliğini, deneyi ve kanıt bağlantısını güncelle. Her yeni depo için iş açma. Bu inceleme elle yenilenir. Uygulama sırası ve onaylar [tek iş listesinde](plan.mjs) kalır.

## N03 · Klip seçimi ve öncelik

26 Aralık 2026 · [B1](ANIMATION.md#n03--animasyon-durum-makinesi) · [Deney](../output/animator/README.md)

[Unreal geçiş kuralları](https://dev.epicgames.com/documentation/en-us/unreal-engine/transition-rules-in-unreal-engine) oyun değişkenlerinden koşul oluşturmayı, [Unity 6](https://docs.unity3d.com/6000.0/Documentation/Manual/class-Transition.html) normalize klip zamanını aşan kareyi, [Godot](https://docs.godotengine.org/en/stable/classes/class_animationnodestatemachinetransition.html) otomatik geçiş, öncelik ve karışımı ayrı ayarlar olarak ele alıyor. Luma’da her kare tek hedef, büyük öncelik değeri ve eşitlikte tanım sırası seçildi. Oyun yalnız değişen parametreleri yollar. Görsel düğüm editörü veya ayrı animasyon çalışma ortamı eklenmedi.

[Godot kaynakları](https://github.com/godotengine/godot/blob/master/LICENSE.txt) MIT koşullarıyla incelenebilir. Epic ve Unity belgeleri davranış karşılaştırması içindir. Kod kopyalanmadı. Yeni çalışma ortamında N02’nin kesinti geçmişi, klip sesi ve ortak GPU pozunu yeniden bağlamak gerekecekti. Mevcut oynatıcıyla [Cargo.lock](../Cargo.lock) içindeki [serde 1.0.230](https://github.com/serde-rs/serde) ve [serde_json 1.0.157](https://github.com/serde-rs/json) kullanıldı. İkisi de MIT veya Apache 2.0 seçeneği sunuyor. Yeni bağımlılık yok. 178 karede el ile seçilen pozla matris eşitliği, CPU ve GPU süreleri, ayak kayması ve iki hedefteki gölge ile yansıma farkları ölçüldü.

[Bitki hareketi notu](REFERENCES.md#ağaçlar--crysiste-rüzgâr) F04’ü genişletme fikrini saklıyor. Yalnız teknik karşılaştırma yapıldı.
