# Luma’da ortak arayüz seçimi

**14 Aralık 2026 · UI01 · Karar bekliyor**

[İş ağacı](index.html#UI01) · [Sonraki aşama](../ROADMAP.md) · [Motorun bağımlılıkları](../Cargo.toml)

Önce Mac’te ve tarayıcıda aynı küçük sahne panelini kullanalım. Önerim **egui 0.32.3 + egui_wgpu_backend 0.35.0**. Bu ikiliyle mevcut wgpu 26.0.1 ve pencere sistemimizi koruyabiliyoruz. En büyük risk, çizim bağlantısının bir topluluk projesinde tutulması ve ileride sürüm geçişi gerekmesi. İlk denemeyi geliştirici araçlarıyla sınırlandırmayı öneriyorum.

## Hangi arayüzü ne zaman yapacağız?

| Aşama | Ne işe yarayacak? | Ne zaman? |
|---|---|---|
| **UI01 · Sahne paneli** | Klavye kısayollarını ezberlemeden sahne seç, kamerayı geri getir, rüzgârı, sisi ve bulutları karşılaştır. FPS’i izle. | Kütüphane onayından sonra, ilk göl sahnesinden önce. |
| **W01 → W02 · Göl ve kıyı** | Sığlık, dalgalar, yansıma ve kırılma için yöntemleri seç. Aynı göl sahnesinde hareket sırasında incele. | Panelden hemen sonra teknik kararı birlikte verelim. Sonra nehir, deniz ve okyanus. |
| **UI02 · Oyun içi arayüz** | Menü, can göstergesi, yazı, odak, ölçekleme ve farklı kontrol cihazları. | İlk oynanabilir örnekten önce. Oyunun TypeScript arayüzünü ayrıca kararlaştıralım. |
| **UI03 · Sahne editörü** | Nesne seç, taşı, geri al, kaydet. Kullanıcının TS dosyalarındaki değişikliklerini koru. | Arazi ve sahne yerleştirme aşamasında. |

Panel bir geliştirici aracıdır. Oyuncunun gördüğü menüler ve tam editör farklı gereksinimler taşıyor. Bu kararla onların kütüphane seçimini açık bırakıyoruz. UE5 görsel kabulü ve M1 ölçümü ayrıca takip ediliyor.

## Kütüphaneler

Luma’nın [Mac penceresi](../src/main.rs) winit, [tarayıcı tarafı](../web/app.js) HTML canvas ve WebGPU kullanıyor. Bir UI çizicisinin motorun GPU aygıtı ve hedef dokusuyla aynı wgpu türlerini kullanması gerekiyor.

| Yol | Teknik sonuç | Karar gerekçesi |
|---|---|---|
| **A · egui ve uyumlu topluluk çizicisi** | [egui 0.32.3](https://docs.rs/egui/0.32.3/egui/) ve [egui_wgpu_backend 0.35.0](https://docs.rs/crate/egui_wgpu_backend/0.35.0) aynı wgpu 26 üzerinde. Mac girdileri için [egui-winit](https://github.com/emilk/egui/blob/0.32.3/crates/egui-winit/Cargo.toml) 0.32.3 kullanılabilir. | **Önerim.** İki platformda tek panel tanımı, motor sürümünü koruyan en kısa yol. Web girişi ve ekran ölçeğini biz bağlarız. Çiziciyi küçük bir modülde tutarak ileride değiştirebiliriz. |
| **B · egui ve resmî çizici** | [0.32.3](https://github.com/emilk/egui/blob/0.32.3/Cargo.toml) wgpu 25, [0.33.3](https://docs.rs/crate/egui-wgpu/0.33.3) wgpu 27 istiyor. İkinci seçenekte bağımlılık ağacında iki wgpu sürümü oluştu. | Sürüm yükseltme kararı ayrıca alınırsa iyi bir seçenek. Önce çekirdeği, tarayıcı derlemesini ve tüm görüntü testlerini yeniden doğrulamak gerekir. |
| **C · egui ve kendi wgpu çizicimiz** | egui’nin şekil ve yazı çıktısını mevcut motorumuzda biz çizeriz. | Renk dönüşümü, yazı dokuları, kırpma, doku ömrü ve tamponların bakımını üstleniriz. A seçeneği bir kalite veya uyumluluk engeline takılırsa mantıklı. |
| **Iced** | [iced_wgpu 0.14.0](https://docs.rs/crate/iced_wgpu/0.14.0) wgpu 27 istiyor. [Iced](https://github.com/iced-rs/iced) olay ve durum odaklı bir uygulama modeli sunuyor. | Büyük, form ağırlıklı bir editörde tekrar değerlendirebiliriz. İlk panel için ek sürüm ve uygulama uyarlaması gerektiriyor. |
| **Dear ImGui** | [Rust bağlayıcısının](https://github.com/Latias94/dear-imgui-rs) wgpu 26 ile eşleşen 0.3.0 sürümü incelendi. Bu sürümün [derleme betiği](https://github.com/Latias94/dear-imgui-rs/blob/v0.3.0/dear-imgui-sys/build.rs) wasm32-unknown-unknown üzerinde C/C++ adımını varsayılan olarak atlıyor. | Hata ayıklama araçları için aday. İki hedefte çalışan bağlama ve dağıtım süreci ayrıca kanıtlanmalı. |
| **Platforma özel kontroller** | macOS’ta AppKit, tarayıcıda HTML. | Yerel odak ve klavye davranışı için yararlı. İki görsel uygulamanın aynı kalması için ek bakım gerektirir. |

## Neyi doğruladık?

14 Aralık'ta Apple Silicon üzerinde Rust 1.93.1 ile **ayrı klasörlerde** projenin aynı kaynak ve kilit dosyasından başladık. Her satır bağımsız bir bağımlılık çözümüdür. Ana projeye UI paketi eklenmedi. Panel henüz çalıştırılmadı.

| Ayrı deneme | Mac ek paket | WASM ek paket | Çözülen wgpu sürümleri |
|---|---:|---:|---|
| A · egui + topluluk çizicisi | 14 | 12 | 26.0.1 |
| B · egui + resmî çizici 0.33.3 | 24 | 19 | 26.0.1 ve 27.0.1 |
| iced_wgpu 0.14.0 | 64 | 61 | 26.0.1 ve 27.0.1 |
| dear-imgui-wgpu 0.3.0 | 110 | 112 | 26.0.1 |

[Paket ve sürüm listesinde](ui-dependencies.tsv) 1 ilgili hedefe eklenen paketleri gösterir. 0 olanlar o sütundaki toplama katılmaz. Her hedefte `cargo tree --edges normal,build --prefix none` çıktısında benzersiz isim ve sürüm çiftleri sayıldı. Luma’nın mevcut ağacında zaten bulunanlar çıkarıldı. egui adaylarına yalnız Mac için eşleşen egui-winit, varsayılan özellikleri kapalı şekilde dahil edildi. Diğer iki adayın yalnız çizim paketleri sayıldı. Paket sayısı indirme boyutu veya hız ölçüsü vermez.

A seçeneğiyle `cargo check --locked --release --lib` hem Apple Silicon hem `--target wasm32-unknown-unknown` için geçti. Mevcut winit 0.30.13, wasm-bindgen 0.2.114 ve web-sys 0.3.91 sürümleri korundu. Bu kontrol son çalıştırılabilir dosyanın üretilmesini, panelin davranışını ve GPU maliyetini kapsamıyor.

- **Türkçe.** Paketle gelen Ubuntu Light ve Hack karakter tablolarında Çç, Ğğ, İı, Öö, Şş, Üü ve â bulundu. Gerçek görünüm, metin girişi ve farklı ölçekler ayrıca sınanmalı.
- **Erişilebilirlik.** [egui’nin AccessKit desteği](https://docs.rs/egui/0.32.3/egui/#feature-flags) platform bağlantısı gerektiriyor. Tuşla gezinti, görünür odak ve VoiceOver testlerini ayrıca yapalım. Canvas içindeki düğmelerin ekran okuyucuya aktarıldığını varsayamayız.
- **Lisanslar.** [egui](https://github.com/emilk/egui/blob/0.32.3/Cargo.toml) ve [topluluk çizicisi](https://docs.rs/crate/egui_wgpu_backend/0.35.0/source/Cargo.toml.orig) MIT veya Apache-2.0 sunuyor. [Varsayılan yazı tipi paketinin](https://github.com/emilk/egui/blob/0.32.3/crates/epaint_default_fonts/Cargo.toml) ayrıca OFL ve Ubuntu Font lisansları var. Seçim yapılırsa dağıtılan dosyaların bildirimlerini hem Mac hem web paketinde taşıyalım.

## Onaydan sonra ilk deneme

1. Paneli aynı Rust tanımından üret. Mac’te pencere olaylarını, web’de tarayıcı girdilerini bağla. Oyun kodundaki mevcut toplu TS komut aktarımını koru.
2. Sahne düğmelerini mevcut kısa yollarla aynı duruma bağla. Kamerayı geri getirirken oyunu ve rüzgâr saatini koru. Paneldeki sürükleme veya tekerlek sahneyi oynatmasın.
3. Paneli son renk dönüşümünden sonra çiz. Yazılar pozlamayı, TAA geçmişini veya bloom’u etkilemesin. Panel gizliyken UI çizimi atlanmalı. Görüntü ve performans testlerinde otomatik kapalı kalsın.
4. Retina ve düşük yoğunluklu ekranda Türkçe etiketleri, dar pencerede yerleşimi, açılır listeyi, odak değişimini ve sıcak yenilemeyi dene. Aynı kamerada açık ve kapalı kare maliyetini ve WASM boyutunu raporla.

**Karar** · İlk deneme için A, B veya C seçilecek. A onaylanırsa yalnız geliştirici panelini uygulayıp iki platformda sınayacağız.
