# N01 · glTF iskeleti ve klipler

**Karar bekleniyor.** İlk hedef, bir GLB modelinin kolları hareket ettiğinde gölgesinin ve sudaki yansımasının da aynı hareketi izlemesi. Aynı TypeScript sahnesi Mac’te Metal, tarayıcıda WASM ve WebGPU ile çalışacak.

[Mevcut yükleyici](../src/mesh.rs) düğüm dönüşümlerini köşelere uygulayıp statik parçaları birleştiriyor. Animasyonlu parçalarda düğüm hiyerarşisini, eklemleri ve köşe ağırlıklarını korumamız gerekiyor. Luma’nın zaten kullandığı `gltf` kütüphanesinin [iskelet](https://docs.rs/gltf/latest/gltf/skin/struct.Skin.html#method.reader) ve [klip kanalı](https://docs.rs/gltf/latest/gltf/animation/struct.Channel.html#method.reader) okuyucularıyla yükleyicimizi genişletebiliriz. Yeni bir ana kütüphane önermiyorum.

## Eklem hareketini modele nasıl uygulayalım?

| Seçenek | Kazanım | Maliyet |
|---|---|---|
| A · CPU | Rust her köşenin yeni konumunu hesaplar. Küçük bir modelde doğrulaması kolaydır. | Hareket eden modelin köşe verilerini her karede GPU’ya aktarmak gerekir. |
| **B · GPU’da kare başına bir kez** | Rust klibi örnekler. GPU her etkin modelin köşelerini bir hesaplama geçişinde günceller. Kamera, gölgeler ve yansımalar sonucu paylaşır. | Hareketli modeller için ek GPU belleği ve çizim öncesi bir hesaplama geçişi gerekir. |
| C · GPU’da her çizimde | Her çizim sırasında köşe gölgelendiricisi eklem matrislerini uygular. Ara geometri tamponu gerekmez. | Aynı hareket, gölge kademelerinde ve yansımalarda tekrar hesaplanır. |

**Önerim B.** Luma aynı modeli birkaç açıdan çiziyor. [Mevcut köşe tamponlarını](../src/vertices.rs) statik modellerde koruyup hareketli olanlarda tek bir poz paylaşalım. Hız ve bellek maliyetini iki platformda ayrı ölçelim.

## Kabul ölçütleri ve sınırlar

- Lisansı doğrulanmış bir modelde [iskeletin başlangıç pozunu](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#skins), [klibin](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#animations) ara pozlarını ve döngü sınırını karşılaştıralım. Aynı modelin iki örneği farklı zamanlarda oynayabilsin.
- Hareketli parçalar kadraj kenarında erken kaybolmasın. Gölgeler ve yansımalar güncel pozu kullansın. Hareket vektörleri için önceki pozu saklayalım. İlk karede ve yeniden yüklemede eski pozdan iz kalmasın. [100 km’de referans değişimini](../output/distance/README.md) de sınayalım.
- Oyun kodu eklem başına çağrı yapmasın. Kare başına tek paket korunsun. **TypeScript oynatma API’si ayrıca onay bekliyor.**

N01’de tek seferde bir klip çalınacak. Kök hareketini oyun nesnesine veya Rapier gövdesine aktarma, yüz ifadeleri ve ters kinematik kapsam dışında. Klipler arası geçişler ve oyun olayları N02’de ele alınacak.
