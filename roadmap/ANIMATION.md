# N01 · glTF iskeleti ve klipler

**Onaylandı ve doğrulandı.** GPU yöntemi B, TypeScript API’si A. [Turna Göleti](../game/flight.ts) aynı modelin iki örneğini farklı başlangıç zamanları ve hızlarla oynatıyor. [Metal ve WebGPU sonuçları](../output/animation/README.md) ile [1080p kayıt](../output/animation/flight.mp4) hazır.

## Poz nerede hesaplanıyor?

| Seçenek | Kazanım | Maliyet |
|---|---|---|
| A · CPU | Küçük modellerde kolay doğrulama | Her karede değişen köşeleri GPU’ya göndermek gerekir |
| **B · GPU’da kare başına bir kez** | Rust klibi örnekler. GPU köşeleri günceller. Kamera, gölgeler ve yansımalar sonucu paylaşır. | Hareketli modeller için ek bellek ve bir hesaplama geçişi |
| C · Her çizimde köşe programı | Ara geometri tamponu gerekmez | Her görünümde aynı köşeye aynı eklem hesabı tekrarlanır |

Mevcut [glTF yükleyicisini](../src/mesh.rs) ve [bölünmüş köşe akışlarını](../src/vertices.rs) genişlettik. Yeni bir dosya okuyucusu veya animasyon kütüphanesi eklemedik. Zaten kullanılan [gltf 1.4.1](https://crates.io/crates/gltf/1.4.1) MIT veya Apache-2.0 lisanslı. Kütüphanenin iskelet ve kanal okuyucularını kullanıyoruz. Klip örnekleme, sınırlar ve GPU hesabı Luma’ya ait. [Özgün turna](../assets/animation/README.md) için mevcut MIT lisanslı Three.js geliştirme bağımlılığı bağımsız karşılaştırma sağlıyor.

## TypeScript kararı

A seçeneğinde oynatma ayarları modeli oluştururken verilir. Ayrı bir başlatma çağrısı gerekmez.

```ts
scene.model('assets/animation/crane.glb', {
  animation: { clip: 'Flight', start: 0.25, speed: 1, loop: true },
})
```

İlk poz, ara kareler, döngü sınırı, görüş alanı sınırları, önceki poz, sahne sıfırlama, güneş gölgesi, göl yansıması ve uzak koordinat testleri [ölçüm sayfasında](../output/animation/README.md). [N01](../ARCHITECTURE.md#n01--iskelet-animasyonu) ilk klibi başlatır. N02 bu klibi oyun sırasında değiştirebilir. Kök hareketini oyun nesnesine veya Rapier gövdesine aktarma, yüz ifadeleri ve ters kinematik kapsam dışında.

## N02 · Klip geçişleri ve oyun kontrolü

**15 Aralık 2026 · Kullanıcı B ve `play` API’sini onayladı.** Bir turna kuvvetli kanat çırpmadan süzülmeye geçerken kanatları aniden konum değiştirmesin. Oyuncu yeniden hızlanırsa devam eden geçiş yumuşak biçimde yön değiştirsin.

| Seçenek | Oyunda kullanım | Sınır |
|---|---|---|
| A · Doğrudan değiştir | Yeni klibe hemen geç | Poz farkı görünür bir sıçramaya yol açabilir |
| **B · Süreli geçiş** | Oyun bir klip ve geçiş süresi seçer. Rust eski ve yeni eklem pozlarını karıştırır. | Geçiş boyunca iki klip örneklenir |
| C · Durum makinesi | Yürüme, koşma ve zıplama gibi durumlara kurallar bağlanır | İlk kullanımda daha çok tanım, araç ve hata ayıklama gerekir |

**Neden B?** Süreli geçiş, bir klibin ortasında bile yön değiştirmeye izin veriyor. Tek model çağrısıyla çalışıyor. A, sıfır saniyelik geçişle kullanılabiliyor. Yeni bir animasyon çalışma ortamı eklemek yerine N01’in dosya okuyucusunu, bağımsız saatlerini ve ortak GPU pozunu genişlettik. Ek bağımlılık veya üçüncü taraf kodu alınmadı.

```ts
const bird = scene.model('assets/animation/crane.glb', {
  animation: { clip: 'Flight', loop: true },
})
scene.onUpdate(({ input }) => {
  if (input.axis < 0) bird.play('Glide', { fade: 0.35 })
  if (input.axis > 0) bird.play('Flight')
})
```

Varsayılan süre 0,35 saniye. Turna Göleti’nde otomatik geçişe geniş kanatlar için 0,55 saniye tanıdık. İkinci turna kendi temposunda devam ediyor. Otomatik uçuşa dönmek için sahneyi yeniden başlat. [Video](../output/transitions/flight.mp4) · [Geçiş ve kesinti ölçümleri](../output/transitions/README.md) · [Uygulama](../src/skin/playback.rs)

## N03 · Animasyon durum makinesi

**26 Aralık 2026 · N03-B ve B1 onaylandı.** N02’de C adıyla saklanan durum makinesi, her modele kendi kurallarını veriyor. [Çalışan TS örneği](../game/animator.ts) · [İskele deneyi](../output/animator/README.md) · [Teknik düzen](../ARCHITECTURE.md#n03--durum-makinesi)

| Yöntem | Oyunun yapacağı iş | Sınır |
|---|---|---|
| N03-A · Oyun kodu | Hızı ve eylemi okuyup hangi klibe geçeceğini oyunun kendi kodu belirler. Mevcut `play` yeterlidir. | Durum önceliği, kesinti ve tekrarlar her oyunda ayrıca çözülür. |
| **N03-B · Karakter başına durumlar** | Oyun klipleri, geçiş koşullarını ve önceliği bir kez tanımlar. Hareket ve eylem değiştikçe ilgili değerleri yollar. | Koşulların kapsamı ve elle denetimin nasıl devralınacağı açıkça tanımlanmalı. |
| N03-C · Katmanlı durumlar | Yürüme ve üst gövde eylemleri gibi eşzamanlı hareketler ayrı tanımlanır. | Karışım ve kemik maskeleri ek kapsam gerektirir. |

B, oyun koduna özgü koşulları aynı veriyle TS ve Rust tarafında ifade eder. N02'nin süreli geçişini, sesini ve ortak poz yolunu kullanır. Her model kendi durumunu ve klip saatini tutar. N03-C katmanları, kök hareketi, genel klip olayları ve ayak kilidi ayrı tasarım gerektirir.

### B1 · Kuralları bir kez tanımla

```ts
const model = scene.model('assets/animation/walker.glb')
const controller = model.animator({
  initial: 'rest',
  states: { rest: 'Idle', walk: 'Walk', greet: 'Wave' },
  transitions: [
    { from: 'rest', to: 'walk', when: { speed: { gt: 0.12 } } },
    { from: 'walk', to: 'rest', when: { speed: { lt: 0.05 } } },
    { from: 'walk', to: 'greet', when: { interacting: true }, priority: 2 },
    { from: 'greet', to: 'walk', when: { speed: { gt: 0.12 } }, exitTime: 0.9, priority: 1 },
    { from: 'greet', to: 'rest', when: {}, exitTime: 0.9 },
  ],
})
scene.onUpdate(({ input }) => {
  controller.set({ speed: Math.hypot(input.move.x, input.move.y), interacting: input.clicked })
})
```

- `model.animator` kurulumda bir kez çağrılır. Aynı modelde önceden `animation` veya `play` kullanma. Durum adını oyunda seçersin. Klip adları glTF’deki yazımla eşleşmelidir. İki nesneye aynı tanımı verebilirsin.
- İlk değerler `speed = 0` ve `interacting = false`. İstersen tek alanı güncelle. Hız geçiş girdisidir. Konumu oyun, klip zamanını motor ilerletir. Hız koşulu negatif olamaz. Karşılaştırma için `gt`, `gte`, `lt` veya `lte` arasından birini seç. Örnekteki iki farklı eşik, hız sınırda değişirken duruş ile yürüyüş arasında gidip gelmeyi engeller.
- Aynı `when` içindeki tüm koşullar gerekir. Her karede en fazla bir kural işler. Büyük `priority` kazanır, eşitlikte listedeki ilk uygun kural seçilir. Varsayılan öncelik 0, aralık 0–65535. `fade` saniye cinsinden, varsayılanı 0,35. Sıfır doğrudan geçer.
- `exitTime` 0–1 arasında klip fazıdır. Eşiğin aşıldığı karede koşula bakılır. O sırada sağlanmıyorsa sonraki çevrim beklenir. 0 girişte, 1 tam döngüde değerlendirilir. Boş `when` yalnızca bir çıkış fazıyla kullanılabilir.
- `model.play('Wave')` geçerli bir kliple elle denetimi alır. `controller.set` son girdileri saklamayı sürdürür. `controller.resume()` son otomatik durumdan güncel koşulu seçer. Uygun geçiş yoksa önceki klip karışımda hâlâ çalıyorsa onun saatine, aksi halde saklanan faza döner. Otomatik denetleyici kurmadan da `play` çalışır.
- Tanım 64 durum, 256 kural ve UTF-8 olarak 64 KiB ile sınırlı. Her ad en fazla 128 bayt. [AI02](DIAGNOSTICS.md) yüklenmiş modelde bulunmayan klibi nesne kimliğiyle bildirir. Ses takibinde durum adını değil glTF klip adını ver.
- Rust oyunlarında [Commands](../src/game.rs) üzerinden `animator`, `set_animation_inputs` ve `resume_animation` aynı denetleyiciyi kullanır. [İki giriş yolunun karşılaştırması](../src/scene.rs).
