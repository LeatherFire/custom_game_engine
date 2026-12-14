# Luma ile devam

Bu depoda Türkçe çalış. Yeni sohbetin ilk adımında [ROADMAP.md](ROADMAP.md) içindeki dört kabul ölçütünü, sıradaki işi ve engelleri oku. `git status -sb`, `git log -3 --oneline` ve `npm run roadmap:next` ile gerçek durumu kontrol et. İlgili [mimari](ARCHITECTURE.md) bölümünü ve kanıtları aç. Kullanıcının son yönlendirmesi önceliklidir.

## Ürün kararı

- Ayarsız küp, küre, zemin ve güneş ile kaliteli statik glTF ilk açılışta sinematik görünmeli. Görsel hedef UE5, geliştirici deneyimi Three.js kadar pratik ve ajanlar için sade olmalı.
- Kararlaştırılan temel saf Rust ve wgpu, önce Apple Silicon ve Metal, sonra WebGPU ve WASM. Ortak TypeScript, geliştirmede sıcak yenileme, kare başına tek komut paketi. Mac'te sistem JavaScriptCore'u çalışıyor.
- Editör tamamen native masaüstü uygulaması olacak. İlk hedef macOS. Sahne paneli ve editör araçlarını web veya oyuncu paketine ekleme. WebGPU ve WASM oyun hedefi korunacak. Oyun içi menü ve göstergeler ayrı bir karar. UI01 için egui onaylandı. `npm run editor` yerel geliştirmeyi, `npm run editor:app` ayrı editör paketini hazırlar. [Kütüphane kararı](roadmap/UI.md) ve [panel ölçümü](output/editor.md) depoda.
- Quality öncelikli. D seçimi DDGI ve SSGI birlikte. Gölge haritaları kademeli. Yansımalar yerel ve ekran uzayında. Ayrıntı kaybını, çözünürlük düşürmeyi veya bir kusuru gizlemeyi hız kazancı sayma.
- Genel mimari, ana kütüphane, TypeScript oyun API’si, GI veya gölge tekniği, MVP kapsamı değişecekse **koddan önce** kısa seçenekleri ve önerini verip kullanıcının onayını bekle. Onaylı uygulamanın küçük kararlarını kendin ver ve kaydet. Önemli parçalarda mevcut çözümü genişletme ile yeni uygulamayı kıyasla, kaynak ve lisansları kontrol et.
- M1 MacBook 1080p60 ile UE5 yakınlığını ilgili cihaz veya eşlenmiş gerçek görüntü olmadan doğrulanmış sayma. M3 Pro ve WebGPU sonuçlarını ayrı tut. Güç ve yük belirsizse yaz. Adaptör ve pil zayıf olabiliyor, ağır testleri üst üste bindirme.
- UE5 ve M1 doğrulamaları kullanıcının isteğiyle sonraya bırakıldı. İlk native sahne paneli ve Orman Gölü teslim edildi. W01 için [C seçeneği](roadmap/WATER.md) onaylandı. [Göl ölçümleri](output/lake/README.md) saklandı. Bu karar tek su seviyeli göle özgü. W03 Orman Nehri için [B seçeneği](roadmap/RIVER.md) onaylandı ve [ölçüldü](output/river/README.md). Sabit kayalar veya yatak değişirse akışı yeniden üret. W04 için önce seçenekleri sun ve seçimi bekle. Sonraki sıra deniz, okyanus, prosedürel arazi, büyük dünya ve akış, fizik, animasyon, ses. Bu başlıkları önce birlikte tartış. Uzun vadeli yön Three.js ile yapılabilen 3B işleri kapsamak.

## İşi devretme

- Kullanıcı yalnızca “devam” derse önce açık işin kanıtını kontrol et. Eksik donanım veya referansla kilitli iş varsa uygulanabilir sıradaki işe geç. Büyük karar onayı gerektiren bir adımı bu yolla geçme.
- Tek kayıt [roadmap/plan.mjs](roadmap/plan.mjs). Kimlikleri yeniden kullanma. Aynı sonucu birkaç küçük kontrolle çoğaltma. Durumlar `done`, `active`, `next`, `blocked`, `deferred`, `decision`, `proposal`. `decision` karar belgesine bağlıdır. Kullanıcı seçim yapmadan uygulamaya geçme. Kullanıcının ertelediği (`deferred`) doğrulamaları yeni kanıt veya yönlendirme gelene kadar beklet. Bunlar sonraki aşamaya geçişi durdurmaz. Bağımlılığı bitmemiş `next` otomatik olarak bekler. Bir öneri kullanıcı kararı olmadan uygulama sırasına girmez.
- Sonuç doğrulanınca kabul cümlesini ve depoda açılabilen kanıtları yaz. Deney başarısızsa sonucu kaydet, hedefi kapatma. Tarihi, gerekirse öncelik listesini güncelle. `npm run roadmap` ile Markdown ve çevrimdışı haritayı yenile. `npm run check` çıktılardaki sapmayı denetler. Raporu veya sayaçları elle düzeltme.
- İlgili testleri çalıştır. Çizim değişirse [doğrulama](README.md#doğrulama) adımlarından etkilenenleri, Metal ve WebGPU'yu kontrol et. Performansı önceki sürümle aynı sahne ve kamerada, ölçüm paneli kapalıyken de karşılaştır. Bulgu, sınırlama ve sonraki iş kimliğini son yanıtta belirt.
