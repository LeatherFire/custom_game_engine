# Luma’da TypeScript ve Rust ile oyun yazmak

20 Aralık 2026 · Mimari öneri, uygulama onayı bekliyor · [İş planı](../ROADMAP.md)

**Ürün yönü.** TypeScript hızlı başlangıç ve sıcak yenileme için kalır. Bir profesyonel veya ajan oyunun tamamını Rust ile de yazabilmeli. Blueprint benzeri görsel betik sistemi planlanmıyor. Dil seçimi görüntü kalitesini değiştirmemeli.

**Bugün.** [Motor](../src/lib.rs) Rust kütüphanesi olarak kullanılabiliyor. [Yansıma testi](../examples/reflection_check.rs) Rust’tan elle sayısal komutlar yazıyor. [Sahne](../src/scene.rs) motorun içinde. [Mac oyuncusu](../src/main.rs) ve [tarayıcı](../web/app.js) oyun için [TS girişini](../ts/entry.ts) kullanıyor. Dışarıdan Rust ile bir oyun başlatan, tip denetimli ve belgelenmiş bir arayüz henüz yok.

| Seçenek | Nasıl çalışır? | Bedeli |
|---|---|---|
| A · Rust komut yazıcısı | Tipli yardımcılar mevcut kare paketini üretir. Küçük bir ilk deneme. | Rust kodu da sayılara çevirip geri okur. Erişim mevcut TS işlemleriyle sınırlı kalır. |
| **B · Bağımsız Rust oyun paketi** | [Cargo](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) ile oyun ve motor birlikte derlenir. Rust oyunu doğrudan tipli komutlar üretir. TS paketi aynı işlemlere çevrilir. | İki giriş yolunun eşdeğerliği sınanmalı. İlk Rust sürümünde değişiklikler yeniden derleme ve başlatma gerektirir. |
| C · Çalışırken yüklenen eklenti | Mac için sürümlü bir eklenti sınırı, web için ayrı WASM modülü tasarlanır. | [Rust’ın yerel çağrı düzeni](https://doc.rust-lang.org/reference/items/external-blocks.html) sürümler arası kararlılık vaat etmiyor. Bellek sahipliği, durum aktarımı ve iki farklı yükleyici ek iş getirir. |

**Önerim B.** J01’de oyun projesi motoru bağımlılık olarak alsın. İlk aşamada her proje tek oyun dili seçsin. Böylece iki dil aynı nesnenin konumunu aynı karede değiştirmez. Karma oyunlar için sahiplik ve çalışma sırasını daha sonra tartışalım.

- TS, [mevcut tek paket ve sıcak yenileme](../ARCHITECTURE.md#typescript-sözleşmesi) yolunu korusun. Rust kendi sistemlerini ve verisini çalıştırsın, sahne değişikliklerini karede tek toplu adımda uygulasın. Her iki girişte aynı doğrulama, nesne kimlikleri, uzak konum hassasiyeti ve çizim kuralları geçerli olsun.
- Rust’a ilk ek yetki olarak toplu sahne sorguları ve özel simülasyon adımları öneriyorum. Örneğin bir ajan bin aracın rotasını Rust’ta hesaplayıp yalnız değişen konumları iletebilsin. Özel GPU geçişi ve malzeme için J02’de kaynak ömrü, bağımlılıklar ve platform desteği ayrıca kararlaştırılsın.
- Mac’te Rust oyunu yerel oyuncuya, web’de motorla aynı WASM modülüne derlensin. [Tarayıcı katmanı](../src/web.rs) ve JS olay, yükleme ve ses başlatma görevlerini korusun. [WASM hedefinde](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) yerel dosya sistemi ve işletim sistemi iş parçacıkları varsayılmasın. Native editör ve geliştirme araçları oyuncuya girmesin.

**Kabul deneyi.** Aynı küçük oyunu iki dilde, motor kaynaklarını değiştirmeden paketle. Mac ve web’de aynı giriş kaydını oynat. Merkezde ve 100 km ötede konum, nesne silme, hatalı komut, kare görüntüsü ve ses olaylarını karşılaştır. Ajan için derleyici hatası, sahne kimliği ve görüntü aynı sürümü göstermeli. Derleme süresi, CPU oyun adımı, aktarım, GPU ve canlı p95 ayrı ölçülsün. Rust kullanmak tek başına 60 FPS garantisi vermez.

## Oyun paketi hangi modelleri taşıyacak?

[Fener](../assets/LICENSE.md) Khronos örneğinin özgün dosyası. [Otomobil](../assets/car/LICENSE.md) Khronos uyarlamamız. [İlk tasarım](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept/README.md#description) Sketchfab’daki Unity Fan modelinden geliyor. Kullandığımız sonraki Eric Chadwick sürümü CC BY 4.0. [Orman](../assets/nature/LICENSE.md) Poly Haven kaynaklarıyla özgün geometriyi birleştiriyor. [Turna](../scripts/crane.mjs), [karakter](../scripts/walker.mjs) ve [cam atölyesi](../scripts/atelier.mjs) proje içinde üretiliyor.

Q03’te [Sketchfab](https://sketchfab.com/features/free-3d-models) dış model kaynakları arasına alınsın. İndirilebilir [CC0](https://creativecommons.org/publicdomain/zero/1.0/) ve [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) örneklerine öncelik verelim. Her model için üretici, kaynak, lisans sürümü, değişiklik ve dosya özeti kaydedilsin. CC BY atfı ve lisans bağlantısı dağıtıma eşlik etsin. Doku ve marka kapsamı ayrıca kontrol edilsin. [Fab Standard](https://www.fab.com/eula) tek başına varlık dağıtımını kısıtlıyor. [Bugünkü Mac paketleyicisi](../scripts/package-macos.mjs) varlık ağacını büyük ölçüde kopyalıyor. J01’de yalnız seçilen oyunun ihtiyaç duyduğu, dağıtım koşulları doğrulanmış dosyalar ve bildirimler paketlensin.
