# R01 · Fizik altyapısı seçimi

**Karar bekleniyor.** Amaç bir kutunun veya kürenin yere düşmesi, çarpması ve durması. Aynı deneyi merkezde ve 100 km ötede, farklı ekran yenileme hızlarında tekrarlamak istiyoruz. Henüz bağımlılık eklenmedi.

| Seçenek | Kazanım | Maliyet ve sınır |
|---|---|---|
| A · Basit çözücüyü kendimiz yazalım | Mevcut Rust matematiğiyle küre, kutu ve zemin için küçük bir başlangıç. Yeni dış bileşen yok. | Yığılma, sürtünme, hızlı nesnelerin ince yüzeyleri geçmemesi ve kararlı temas için daha fazla geliştirme ve bakım gerekir. |
| **B · Rapier 3D** | [Rapier](https://rapier.rs/) Rust ve WebAssembly desteği sunuyor. Mevcut Rust çekirdeğinde iki hedef için aynı entegrasyonu denemek mümkün. [Apache 2.0 lisansı](https://github.com/dimforge/rapier/blob/master/LICENSE). | Ek bağımlılıklar ve WASM boyutu ölçülmeli. [Derleme seçenekleri](https://rapier.rs/docs/user_guides/rust/getting_started/) arasında tek ve çift hassasiyet ile platform tutarlılığı için tercihler var. |
| C · Jolt Physics | [Jolt](https://github.com/jrouwe/JoltPhysics) C++ tabanlı ve MIT lisanslı. macOS ARM64 hedefi ile [WebAssembly uyarlaması](https://github.com/jrouwe/JoltPhysics.js) mevcut. | Rust ile C++ arasındaki sınır, iki derleme zinciri ve web için veri aktarımı ayrıca ele alınmalı. |

**Önerim B.** Önce Rust tarafında küçük bir karşılaştırma yapalım. Render için kullanılan hareketli referansın fizik nesnelerine hız vermediğini doğrulayalım. İlk deneyde aynı sabit zaman adımını 30, 60 ve 120 Hz görüntü döngülerinde çalıştıralım. Temas yüksekliği, kayma, en uzun fizik adımı, WASM boyutu ve sahne kapanınca serbest kalan kaynakları kaydedelim. Performans sıralaması veya platformlar arasında bit düzeyinde eşitlik varsaymıyoruz.

R01 seçimi kütüphane değerlendirmesini kapsar. Ürüne eklenecek sürümün lisans ve bildirimlerini bağımlılıklarıyla birlikte kontrol edeceğiz. TypeScript oyun API’si için ayrıca seçenek sunulacak. Sahnedeki her görsel nesneye otomatik fizik eklemek, su etkileşimi ve karakter kontrolü bu ilk kararın dışında.
