# R01 · Fizik altyapısı seçimi

**Motor seçimi yeniden açık.** Kullanıcı ilk Rapier onayından sonra Jolt ile aynı Mac’te düşme ve yığılma deneylerini karşılaştırıp ardından seçmek istedi. [Deney](../output/physics/README.md) ve [etkileşimli sonuçlar](../output/physics/index.html) hazır. Oyuncunun, editörün ve web sürümünün bağımlılıkları aynı kaldı.

| Seçenek | Kazanım | Maliyet ve sınır |
|---|---|---|
| A · Basit çözücüyü kendimiz yazalım | Mevcut Rust matematiğiyle küre, kutu ve zemin için küçük bir başlangıç. Yeni dış bileşen yok. | Yığılma, sürtünme, hızlı nesnelerin ince yüzeyleri geçmemesi ve kararlı temas için daha fazla geliştirme ve bakım gerekir. |
| **B · Rapier 3D** | [Rapier](https://rapier.rs/) Rust ve WebAssembly desteği sunuyor. Mevcut Rust çekirdeğinde iki hedef için aynı entegrasyonu denemek mümkün. [Apache 2.0 lisansı](https://github.com/dimforge/rapier/blob/master/LICENSE). | Ek bağımlılıklar ve WASM boyutu ölçülmeli. [Derleme seçenekleri](https://rapier.rs/docs/user_guides/rust/getting_started/) arasında tek ve çift hassasiyet ile platform tutarlılığı için tercihler var. |
| C · Jolt Physics | [Jolt](https://github.com/jrouwe/JoltPhysics) C++ tabanlı ve MIT lisanslı. macOS ARM64 hedefi ile [WebAssembly uyarlaması](https://github.com/jrouwe/JoltPhysics.js) mevcut. | Rust ile C++ arasındaki sınır, iki derleme zinciri ve web için veri aktarımı ayrıca ele alınmalı. |

**Önerim B, Rapier 3D’nin sert temas ayarı.** M3 Pro’da 100 km ötede 512 kutu aktifken adım başına yaklaşık 0,40 ms ve uykuya izin verildiğinde 1,00 mm son yükseklik hatası ölçüldü. Jolt’ta 1 mm tolerans ve artırılmış yinelemeyle aynı ölçümler 0,61 ms ve 1,12 mm. İkisi de bu ayarlarla tamamen durdu. Jolt tek kutunun düşüşünde daha az yana kaydı. Temel ayarlardaki süreler çok yakın. Rapier’in mevcut Rust ve WASM hattına uyumu seçimde ayrıca etkili.

**TS API kararı A onaylandı.** Kullanıcı fizik seçimini nesne oluştururken vermek istiyor. Her iki motor seçeneğinde de örnek aynı.

```ts
scene.ground({ body: 'fixed' })
scene.box({ position: [-1, 4.5, 0], body: 'dynamic' })
scene.sphere({ position: [1, 4.5, 0], body: 'dynamic' })
```

Bu sözleşme henüz üründe çalışmıyor. Kutu ve kürede sabit veya dinamik, zeminde yalnız sabit gövde öngörülüyor. `body` yoksa fizik kapalı kalacak. Su etkileşimi, karakter kontrolü, yeni TS çağrıları ve glTF çarpışma şekilleri ayrı kararlar.

**Sonraki adım R02** · Kullanıcı motoru seçince lisans ve geçişli bildirimleri paketlerle birlikte doğrula. 120 Hz fizik adımını ve 30, 60, 120 Hz oyun döngülerini gerçek sahneye bağla. Fizik konumlarını kameradan bağımsız tut. 100 km’de çizim referansı değişirken duran cisimlere hız gelmediğini, yeniden yüklemede gövdelerin bırakıldığını, WASM boyutunu ve Metal ile WebGPU sonuçlarını ölç. Mevcut karşılaştırma yalnızca yerel CPU deneyidir.
