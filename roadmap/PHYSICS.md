# R01 · Fizik altyapısı seçimi

**B onaylandı ve uygulandı.** Kullanıcı önce ortak API’yi, ardından aynı Mac’te [düşüş ve yığılma deneylerini](../output/physics/README.md) karşılaştırdıktan sonra sert temas ayarlı Rapier 3D’yi seçti. [Etkileşimli karşılaştırma](../output/physics/index.html) · [Uygulama ve sınamalar](../output/physics/workshop/README.md) · [Video](../output/physics/workshop/physics.mp4)

| Seçenek | Kazanım | Maliyet ve sınır |
|---|---|---|
| A · Basit çözücüyü kendimiz yazalım | Mevcut Rust matematiğiyle küre, kutu ve zemin için küçük bir başlangıç. Yeni dış bileşen yok. | Yığılma, sürtünme, hızlı nesnelerin ince yüzeyleri geçmemesi ve kararlı temas için daha fazla geliştirme ve bakım gerekir. |
| **B · Rapier 3D** | [Rapier](https://rapier.rs/) Rust ve WebAssembly desteği sunuyor. Mevcut Rust çekirdeğinde iki hedef için aynı entegrasyonu denemek mümkün. [Apache 2.0 lisansı](https://github.com/dimforge/rapier/blob/master/LICENSE). | WASM boyutu gzip ile yaklaşık 858 KB arttı. [Derleme seçenekleri](https://rapier.rs/docs/user_guides/rust/getting_started/) arasında tek ve çift hassasiyet ile platform tutarlılığı için tercihler var. |
| C · Jolt Physics | [Jolt](https://github.com/jrouwe/JoltPhysics) C++ tabanlı ve MIT lisanslı. macOS ARM64 hedefi ile [WebAssembly uyarlaması](https://github.com/jrouwe/JoltPhysics.js) mevcut. | Rust ile C++ arasındaki sınır, iki derleme zinciri ve web için veri aktarımı ayrıca ele alınmalı. |

**Seçim gerekçesi** · M3 Pro’da 100 km ötede 512 kutu aktifken adım başına yaklaşık 0,40 ms ve uykuya izin verildiğinde 1,00 mm son yükseklik hatası ölçüldü. Jolt’ta 1 mm tolerans ve artırılmış yinelemeyle aynı ölçümler 0,61 ms ve 1,12 mm. İkisi de bu ayarlarla tamamen durdu. Jolt tek kutunun düşüşünde daha az yana kaydı. Temel ayarlardaki süreler çok yakın. Rapier’in mevcut Rust ve WASM hattına uyumu seçimde ayrıca etkili.

**TS API kararı A onaylandı.** Kullanıcı fizik seçimini nesne oluştururken vermek istiyor. Her iki motor seçeneğinde de örnek aynı.

```ts
scene.ground({ body: 'fixed' })
scene.box({ position: [-1, 4.5, 0], body: 'dynamic' })
scene.sphere({ position: [1, 4.5, 0], body: 'dynamic' })
```

Kutu ve kürede sabit veya dinamik, zeminde yalnız sabit gövde kullanılabilir. `body` yoksa fizik kapalı kalır. Su etkileşimi, karakter kontrolü, yeni TS çağrıları ve glTF çarpışma şekilleri ayrı kararlar.

**R02 tamamlandı** · [Fizik Atölyesi](../game/physics.ts) X ile açılır ve yeniden başlatılır. Dinamik bir nesnede `set` nesneyi oyun kodunun verdiği poza sıfır hızla yerleştirir. Sıcak yenileme başarılıysa fizik sıfırdan başlar. [Mimari ve sınırlar](../ARCHITECTURE.md#r02--katı-cisimler) · [Lisanslar](../licenses/physics/THIRD-PARTY.txt)

N01 için [iskelet ve klipler](ANIMATION.md) ayrı bir karar bekliyor.
