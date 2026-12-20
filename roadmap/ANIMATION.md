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

Varsayılan süre 0,35 saniye. Turna Göleti’nde otomatik geçişe geniş kanatlar için 0,55 saniye tanıdık. İkinci turna kendi temposunda devam ediyor. E ile otomatiğe dönülür. [Video](../output/transitions/flight.mp4) · [Geçiş ve kesinti ölçümleri](../output/transitions/README.md) · [Uygulama](../src/skin/playback.rs)

## N03 · Animasyon durum makinesi

**Kullanıcının sonraya bıraktığı C seçeneği.** Amaç, oyun her karede klip seçmek zorunda kalmadan hareketin koşullara göre değişmesi. Örneğin kuş bir komutla süzülmeye başlar, hız kaybedince kendiliğinden kanat çırpar. Yürüme, koşma ve zıplama gibi durumlarda da aynı mekanizma kullanılabilir.

- Korunacaklar arasında basit `play` çağrısı, nesne başına bağımsız durum, tek TS paketi, N02’nin kesintideki poz ve hız devamlılığı, ortak GPU pozu ve uzak koordinat kararlılığı var.
- Uygulamadan önce açıkça tanımlanan durumlar ile koddan yönetilen geçişleri karşılaştır. Koşulların önceliğini, çakışan istekleri, döngünün uygun anını beklemeyi ve manuel kontrolün nasıl geri verileceğini örnekle. TS tasarımını ayrıca onaylat.
- Kabul örneği olarak aynı modeli kullanan iki karakterden yalnız birini hızlandır. Geçişin ortasında komutu değiştir. Klip ve durum sırası, tekrar üretilebilirlik, ayak kayması, gölge ve yansıma ile CPU/GPU maliyetini iki platformda sınayalım. N02 kayıtlarını karşılaştırma için sakla.

Klip olayları, ayak sabitleme ve kök hareketi ayrıca tartışılacak. C henüz uygulanmadı.

### U05 öncesinde N03 için yöntem seçimi

N02’de geleceğe bırakılan C, durum makinesinin kapsamıdır. Aşağıdaki seçenekler N03’ün nasıl uygulanacağı içindir. **Karar bekliyor.** Oyun API’si de koddan önce onaylanmalı.

| Yöntem | Oyunun yapacağı iş | Sınır |
|---|---|---|
| N03-A · Oyun kodu | Hızı ve eylemi okuyup hangi klibe geçeceğini oyunun kendi kodu belirler. Mevcut `play` yeterlidir. | Durum önceliği, kesinti ve tekrarlar her oyunda ayrıca çözülür. |
| **N03-B · Karakter başına durumlar** | Oyun klipleri, geçiş koşullarını ve önceliği bir kez tanımlar. Hareket ve eylem değiştikçe ilgili değerleri yollar. | Koşulların kapsamı ve elle denetimin nasıl devralınacağı açıkça tanımlanmalı. |
| N03-C · Katmanlı durumlar | Yürüme ve üst gövde eylemleri gibi eşzamanlı hareketler ayrı tanımlanır. | Karışım ve kemik maskeleri ek kapsam gerektirir. |

**Öneri N03-B.** İlk örnekte hız sıfırdan yükselince duruştan yürüyüşe geçilsin. Bir etkileşim isteği yürüyüşü kesebilsin. Hareket tamamlandığında güncel hıza göre uygun klibe dönülsün. Aynı varlığı kullanan ikinci karakter sabit kalsın. Geçiş koşullarını insan ve ajan aynı kayıttan okuyabilsin. N02’nin basit klip kontrolü tek başına çalışmaya devam etsin. Bu öneri yürütme veya API onayı değildir.
