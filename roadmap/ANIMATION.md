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

İlk poz, ara kareler, döngü sınırı, görüş alanı sınırları, önceki poz, sahne sıfırlama, güneş gölgesi, göl yansıması ve uzak koordinat testleri [ölçüm sayfasında](../output/animation/README.md). [Teknik sözleşme](../ARCHITECTURE.md#n01--iskelet-animasyonu) bir modelde aynı anda tek klibi destekler. Kök hareketini oyun nesnesine veya Rapier gövdesine aktarma, yüz ifadeleri ve ters kinematik kapsam dışında.

## N02 · Klip geçişleri ve oyun kontrolü

**Karar bekleniyor.** Bir turna kuvvetli kanat çırpmadan süzülmeye geçerken kanatları aniden konum değiştirmesin. Oyuncu yeniden hızlanırsa devam eden geçiş yumuşak biçimde yön değiştirsin.

| Seçenek | Oyunda kullanım | Sınır |
|---|---|---|
| A · Doğrudan değiştir | Yeni klibe hemen geç | Poz farkı görünür bir sıçramaya yol açabilir |
| **B · Süreli geçiş** | Oyun bir klip ve geçiş süresi seçer. Rust eski ve yeni eklem pozlarını karıştırır. | Geçiş boyunca iki klip örneklenir |
| C · Durum makinesi | Yürüme, koşma ve zıplama gibi durumlara kurallar bağlanır | İlk kullanımda daha çok tanım, araç ve hata ayıklama gerekir |

**Önerim B.** Önerilen TypeScript çağrısı `bird.play('Glide', { fade: 0.35 })`. Süre saniye cinsinden. Yalnız değişiklik anında komut gönderelim. Ardışık veya yarıda kesilen geçişlerde mevcut pozu koruyalım. Önce iki turnayı ve 100 km’deki hareketi, sonra oyun girdisiyle kesilen geçişleri ölçelim. Klip içi olay bildirimlerinin API’si ayrıca değerlendirilecek. Bu öneri henüz uygulanmadı.
