# R01 · Fizik altyapısı seçimi

[R03 · Araçlar](VEHICLES.md) aynı Rapier dünyasına 120 Hz lastik teması, yay, amortisör, aks, motor ve şanzıman ekler. [R05–R07](VEHICLES.md) son fizik adımından ses, fren, takılı vites ve göstergeleri sürer. Panel ve kol modelleri görseldir. Kapılara ek kuvvet veya çarpışma gövdesi bağlanmaz. [Kullanım](../scripts/vehicles/README.md) · [Sürüş deneyi](../output/vehicles/README.md) · [R02 fizik atölyesi](../output/physics/workshop/README.md).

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

**R02 tamamlandı** · [Fizik Atölyesi](../game/physics.ts) hazır sahnelerden açılır. Tekrar denemek için sahneyi yeniden başlat. Dinamik bir nesnede `set` nesneyi oyun kodunun verdiği poza sıfır hızla yerleştirir. Sıcak yenileme başarılıysa fizik sıfırdan başlar. [Mimari ve sınırlar](../ARCHITECTURE.md#r02--katı-cisimler) · [Lisanslar](../licenses/physics/THIRD-PARTY.txt)

N01 için [iskelet ve klipler](ANIMATION.md) ayrı bir karar bekliyor.

## U04 · Kinematik karakter ve kamera

**A onaylandı.** [Rapier 3D f64](../Cargo.toml) 0.36.1 içindeki kinematik karakter denetleyicisini R02 dünyasına bağladık. Çarpışmayı kendimiz çözseydik aynı eğim, basamak ve köşe temaslarını iki ayrı yerde tutmak gerekirdi. Kamera, hareket hissi ve [ayak uyarlaması](../src/skin/footing.rs) Luma içinde. Yeni çalışma zamanı bağımlılığı yok. Dağıtımda mevcut Apache 2.0 lisans metni korunuyor.

- Kapsülün boyu 1,78 m, yarıçapı 32 cm. Temas payı 2 mm. Üst hız 1,65 m/sn. Hızlanma 8,25 m/sn², frenleme 11 m/sn². Dönüş saniyede en çok 10 radyan.
- Hedef basamak yüksekliği en çok 18 cm, yeterli basış derinliği 31 cm. Yere oturma payı 19 cm. Yokuş çıkma sınırı 43°, kayma sınırı 47°. [Testlerde](../src/physics/character.rs) 20° eğim, 18 cm tek basamak ve art arda dört 14 cm basamak var. Bu testler her eğim ve kenar birleşimini kapsamıyor.
- Yerleşik oyuncu, fizik gövdesi verilmiş kutu, küre ve sonlu düz zeminlerle etkileşir. İstenen hareketi ve yerçekimini temas sonucuna göre sınırlar. Çizilen bir glTF tek başına çarpışma yüzeyi sağlamaz. [Kayıtlar](../output/character/README.md) ve [onaylı TS kullanımı](PARITY.md).

## U08 · B seçeneğine geçiş

Kinematik kapsül bugün yalnız sorgu yapar. Kutuları itmez, fiziksel darbeyle savrulmaz. Dinamik seçenekte mevcut yön girdisini hedef hıza çeviren bir kuvvet denetleyicisi, dengeli gövde ve temas bilgisi gerekecek. Kamera ve animasyon yine çözülen ayak noktası, bakış yönü, gerçek hız, yatay mesafe ve yere temas bilgisini tüketebilir. Bunlar [CharacterPose](../src/physics/character.rs) içinde ayrıldı.

B için önce aynı merdiven, duvar ve eğim rotasında A ile yana yana ölç. Ardından hafif ve ağır kutu itme, yan darbe, kayan platform ve kontrolü geri kazanma denemeleri yap. Merkez ve 100 km, 30/60/120 Hz, Metal ve WebGPU sonuçlarını ayrı tut. B yeni onay gerektiren öneri olarak kalır.
