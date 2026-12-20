# Luma’da TypeScript ve Rust ile oyun yazmak

20 Aralık 2026 · J05-B onaylandı ve uygulandı · [İş planı](../ROADMAP.md)

**Ürün yönü.** TypeScript hızlı başlangıç ve sıcak yenileme için kalır. Bir profesyonel veya ajan oyunun tamamını Rust ile de yazabilmeli. Blueprint benzeri görsel betik sistemi planlanmıyor. Dil seçimi görüntü kalitesini değiştirmemeli.

**Başlamak için** [Kehribar örneğini](../games/amber/README.md) çalıştır. Aynı Rust kaynağından macOS uygulaması ve WebGPU oyunu çıkıyor. [İki dildeki deneyi](../output/rust-game/README.md) ve [oyun sözleşmesini](../ARCHITECTURE.md#rust-oyun-sözleşmesi) incele.

| Seçenek | Nasıl çalışır? | Bedeli |
|---|---|---|
| A · Rust komut yazıcısı | Tipli yardımcılar mevcut kare paketini üretir. Küçük bir ilk deneme. | Rust kodu da sayılara çevirip geri okur. Erişim mevcut TS işlemleriyle sınırlı kalır. |
| **B · Bağımsız Rust oyun paketi** | [Cargo](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) ile oyun ve motor birlikte derlenir. Rust oyunu doğrudan tipli komutlar üretir. TS paketi aynı işlemlere çevrilir. | İki giriş yolunun eşdeğerliği sınanmalı. İlk Rust sürümünde değişiklikler yeniden derleme ve başlatma gerektirir. |
| C · Çalışırken yüklenen eklenti | Mac için sürümlü bir eklenti sınırı, web için ayrı WASM modülü tasarlanır. | [Rust’ın yerel çağrı düzeni](https://doc.rust-lang.org/reference/items/external-blocks.html) sürümler arası kararlılık vaat etmiyor. Bellek sahipliği, durum aktarımı ve iki farklı yükleyici ek iş getirir. |

**Karar B.** J01’in genel proje oluşturma aracını beklemeden bir Cargo projesiyle ilk sınırı kurduk. Her proje tek dil kullanır. Böylece aynı nesnenin konumunu aynı karede iki oyun kodu yazmaz. Karma oyun ve dinamik eklenti için yükleme, sahiplik ve aktarım sırası ayrıca kararlaştırılmalı.

- TS [tek paket ve sıcak yenilemeyi](../ARCHITECTURE.md#typescript-sözleşmesi) korur. Rust oyununda [Game](../src/play.rs) kendi verisini ve simülasyonunu yönetir. [Commands](../src/game.rs) tipli işlemleri bir arada uygular. TS paketi de aynı işlemlere çözümlenir. TS’nin tam hassasiyetli konum ekleri ve Rust’ın f64 konumları aynı sahnede çalışır.
- Rust oyunu bir nesneyi kimliğiyle okuyabilir veya tüm konumları tek sorguda dolaşabilir. Bin nesne deneyinde toplu okuma ve değişiklik test edildi. Özel GPU geçişi ve malzeme için J02’de kaynak ömrü, bağımlılıklar ve platform desteği ayrıca kararlaştırılacak.
- Mac’te [yerel oyuncu](../src/game_native.rs) çalışır. Web’de motorla oyun tek [WASM modülüne](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) derlenir. [Tarayıcı katmanı](../web/rust/player.js) olay, yükleme ve ses başlatma görevlerini korur. Native editör ve geliştirme araçları oyuncuya girmez.
- [Paketleyici](../scripts/package-rust.mjs) Rust projesinin Game.json listesine göre varlıkları seçer. Cargo çıktıları motorun derleme dizininden ayrıdır. [J05 deneyi](../output/rust-game/README.md) için TS eşdeğeri ayrıca derlenir. [J01-B](PROJECTS.md) her iki dili aynı komutlarla paketler. [İkinci oyun](../output/projects/README.md) çalıştı. Temiz cihaz doğrulaması bekliyor. [AI02](DIAGNOSTICS.md) Cargo hatalarını derleme düzeyinde tutar. Rust oyununa canlı görüntü tanısı bağlanmadı.

## Oyun paketi hangi modelleri taşıyacak?

[Fener](../assets/LICENSE.md) Khronos örneğinin özgün dosyası. [Otomobil](../assets/car/LICENSE.md) Khronos uyarlamamız. [İlk tasarım](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept/README.md#description) Sketchfab’daki Unity Fan modelinden geliyor. Kullandığımız sonraki Eric Chadwick sürümü CC BY 4.0. [Orman](../assets/nature/LICENSE.md) Poly Haven kaynaklarıyla özgün geometriyi birleştiriyor. [Turna](../scripts/crane.mjs), [karakter](../scripts/walker.mjs) ve [cam atölyesi](../scripts/atelier.mjs) proje içinde üretiliyor.

Q03’te [Sketchfab kökenli dosyaları](../output/models/sources.md) Khronos üzerinden denedik. Oyun paketine eklemedik. İndirilebilir [CC0](https://creativecommons.org/publicdomain/zero/1.0/) ve [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) örneklerine öncelik verelim. Her model için üretici, kaynak, lisans sürümü, değişiklik ve dosya özeti kaydedilsin. CC BY atfı ve lisans bağlantısı dağıtıma eşlik etsin. Doku ve marka kapsamı ayrıca kontrol edilsin. [Fab Standard](https://www.fab.com/eula) tek başına varlık dağıtımını kısıtlıyor. [TS örneklerinin Mac paketleyicisi](../scripts/package-macos.mjs) varlık ağacını büyük ölçüde kopyalıyor. J01-B’de [ortak varlık listesi](../scripts/projects/resources.mjs) bağımsız oyunlarda yalnız seçilen ana dosyaları, ilgili yan dosyaları ve bildirimleri taşır. Dağıtım koşullarını içerik sahibi doğrulamalı.
