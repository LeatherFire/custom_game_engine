# R08 · Araç çarpışma deneyi

Bu sayfa ilk kopma ve motor arızası denemelerini saklar. [R09 ile eklenen ezikler, boya aşınması ve enkaz çarpışmaları](dents/README.md) ayrı ölçüldü.

[R10 karşılaştırması](fracture/README.md) üç araçta cam, far ve tamponun nasıl değiştiğini gösterir. Sürücü koltuğu, yakın planlar ve süre ölçümleri ayrı kaydedildi.

[R11 teker deneyi](wheels/README.md) bir lastik indiğinde aracın ne kadar çektiğini ölçer. İki yandan çekilen görüntülerde lastiğin yere oturuşunu ve janttaki eğilmeyi karşılaştırabilirsiniz.

[Regent LX](metal-regent.mp4) · [Vela GT](metal-coupe.mp4) · [Kora 4×4](metal-kora.mp4) · [Kural ve sınırlar](../../roadmap/VEHICLES.md#r08--çarpışma-hasarı)

**Proje Merkezi → Hazır sahneler → Regent LX** veya **Sürüş Pisti** ile başla. Proje açıksa **⌘O** tuşlarına bas, **impact** yaz ve Enter ile aç. Merkezde **Sahneyi düzenle** listesinden de seçebilirsin. İstediğin aracı seç, **Oynat** ve gaz ver. Turuncu engel tam hız, sarı engel kısa mesafe, açık mavi engel tek taraftan temas içindir. Engelleri taşıyabilir ve hızını değiştirebilirsin. **Aracı sıfırla** ile başlangıca dön. Hasar, kopan parçalar ve duman temizlenir. **Durdur** sahne düzenlemeye döner.

![Regent’in şasisinden ayrılan kaput ve ön tekerlekler](metal-regent-10.png)

## Ölçüm

Aynı sahnede daha düşük hızla da çarpıştık. İki koşulda da Rapier’in 120 Hz fizik adımındaki normal darbe toplamı kütleye bölünür. Tablodaki değerler bu hız değişiminin karşılığıdır. Gösterge hızı farklı olabilir. Her kayıtta tek darbe sayıldı. Daha hafif deneyde üç araçta da kaput ayrıldı, duman çıktı ve motor çalışmayı sürdürdü.

| Araç | Kısmi hasar · m/s | Ağır hasar · m/s | Ağır darbede ayrılanlar |
|---|---:|---:|---|
| Regent LX | [14,346](partial-regent.json) | [26,052](metal-regent.json) | Ön tekerlekler, kaput, sağ ön kapı |
| Vela GT | [14,355](partial-coupe.json) | [36,583](metal-coupe.json) | Ön tekerlekler, kaput, sağ kapı |
| Kora 4×4 | [14,365](partial-kora.json) | [29,025](metal-kora.json) | Ön tekerlekler, kaput, sol ayna |

| Araç | Kısmi hasar | İlk darbe | Duman | Sıfırlama |
|---|---|---|---|---|
| Regent LX | [![Kaput](partial-regent-10.png)](partial-regent-76.png) | [![Ağır darbe](metal-regent-03.png)](metal-regent-10.png) | [![Duman](metal-regent-76.png)](metal-regent-26.png) | [![Yeniden sürüş](metal-regent-91.png)](metal-regent-91.png) |
| Vela GT | [![Kaput](partial-coupe-10.png)](partial-coupe-76.png) | [![Ağır darbe](metal-coupe-03.png)](metal-coupe-10.png) | [![Duman](metal-coupe-76.png)](metal-coupe-26.png) | [![Yeniden sürüş](metal-coupe-91.png)](metal-coupe-91.png) |
| Kora 4×4 | [![Kaput](partial-kora-10.png)](partial-kora-76.png) | [![Ağır darbe](metal-kora-03.png)](metal-kora-10.png) | [![Duman](metal-kora-76.png)](metal-kora-26.png) | [![Yeniden sürüş](metal-kora-91.png)](metal-kora-91.png) |

[Metal koşucusu](../../examples/impact_check.rs) hareketi normal gaz ve direksiyon girdileriyle yürütür. Darbe anını araç bildirir. Kamera turu sürüşü değiştirmez. 1280 × 720 filmler çevrimdışı 30 kare/sn üretildi. Ses, aynı araç kaynaklarından 48 kHz stereo karışımdır. Bu deney canlı oyun hızını veya fiziksel ses çıkışını ölçmez.

### Native editörde Oynat

`impact` belgesinde gazı basılı tutarak aynı testi yaptık. Ağır çarpışmadan 66 kare sonra üç motor da duruyordu. Sıfırlamadan sonra gaz hâlâ basılıyken üçü de yeniden hızlandı. Durdurunca araçların konumu, diğer araç ve kaynak belge korundu. [Deney kodu](../../src/editor/level/tests/panels.rs) 30 Hz örnekleme kullanır.

| Araç | Çarpışma | Motor durmuşken | Yeniden hareket |
|---|---|---|---|
| [Regent LX](editor-regent.json) | [26,052 m/s](editor-regent-hit.png) | [Duman](editor-regent-disabled.png) | [2,24 m/s](editor-regent-reset.png) |
| [Vela GT](editor-coupe.json) | [36,585 m/s](editor-coupe-hit.png) | [Duman](editor-coupe-disabled.png) | [5,08 m/s](editor-coupe-reset.png) |
| [Kora 4×4](editor-kora.json) | [29,025 m/s](editor-kora-hit.png) | [Duman](editor-kora-disabled.png) | [4,59 m/s](editor-kora-reset.png) |

### WebGPU

Ayrı paketlerde sanal bir hasar komutu kullanılmadı. [Tarayıcı deneyi](../../scripts/vehicles/impact-web.mjs) gerçek araç verilerinde darbe, motor durması, motorun gazla yeniden çalışmaması ve sıfırlamadan sonra dört tekerle hareketi sınar.

| Araç | TypeScript | Rust |
|---|---|---|
| Regent LX | [Darbe](ts-regent-hit.png) · [Duman](ts-regent-smoke.png) · [Sıfırla](ts-regent-reset.png) · [Veri](ts-regent.json) | [Darbe](rust-regent-hit.png) · [Duman](rust-regent-smoke.png) · [Sıfırla](rust-regent-reset.png) · [Veri](rust-regent.json) |
| Vela GT | [Darbe](ts-coupe-hit.png) · [Duman](ts-coupe-smoke.png) · [Sıfırla](ts-coupe-reset.png) · [Veri](ts-coupe.json) | [Darbe](rust-coupe-hit.png) · [Duman](rust-coupe-smoke.png) · [Sıfırla](rust-coupe-reset.png) · [Veri](rust-coupe.json) |
| Kora 4×4 | [Darbe](ts-kora-hit.png) · [Duman](ts-kora-smoke.png) · [Sıfırla](ts-kora-reset.png) · [Veri](ts-kora.json) | [Darbe](rust-kora-hit.png) · [Duman](rust-kora-smoke.png) · [Sıfırla](rust-kora-reset.png) · [Veri](rust-kora.json) |

## Kendi aracına ekle

1. **Ayrıntılar → Araç → Darbe ve hasar** ile etkinleştir. Duman kaynağını motor bölmesine taşı. Eşikler ve kopabilen parçalar araca özgüdür.
2. Kopacak bir paneli ayrı model olarak bağla. `damage.panels` satırı kapalı panelin kimliğini, merkezini ve tam boyutunu şasinin yerel ekseninde metreyle taşır. Teker ve panel bağlantısı olmayan bir araçta da motor arızası kullanılabilir.
3. TS’de `car.damage`, Rust’ta `world.vehicle(car)` içindeki `damage` ile toplam hasarı, son darbeyi, ayrılan parçaları ve motoru oku. Sahne örneği [burada](../../scripts/vehicles/impact.mjs). `main` ile `impact` ayrı D1 belgeleridir. Bağımsız oyunda aynı sahneyi kullanmak için yüklenen belge adını `impact` yap.

Varsayılan olarak hasar kapalıdır. Darbe bölgesi ve şiddeti seçilen parçaları belirler. Bir araç en çok altı ayrı basit fizik gövdesi ve 96 efekt parçacığı üretir. Tüm sahnede 768 parçacık çizilebilir. Ana şasi çarpıştırıcısı sabit biçimde kalır. Bu yaklaşım sac ezilmesini, gerçek yanmayı ve fiziksel araç güvenliğini modellemez.

## Parçalara ayrılan modelin görünümü

Kopan kapıyı ayrı dosyaya almak Vela’nın camından görünen iç mekânı değiştiriyordu. İki neden bulduk. Yerel yansıma kaydında kapılar kendi araçlarını kapatıyordu. Ayrıca aynı malzemeyi paylaşan karşılıklı camlar tek bir uzaklıkla sıralanıyordu. Şasiye bağlı parçalar artık [aynı yansıma grubunda](../../src/physics/vehicle/damage.rs). Ayrılan parça o gruptan çıkar. Çizici, katı glTF düğümlerindeki saydam bölümleri [kameradan uzaklığa göre](../../src/renderer/alpha.rs) sıralayıp ardışık olanları birlikte çizer. Kaynak ağ ve malzeme kopyalanmaz. Kesişen yüzeylerin üçgen düzeyinde doğru sıralanması hâlâ garanti edilmez.

| 2560 × 1440 Metal | Tek gövde | Parçalara ayrılmış | Tam kare farkı | Yan cam farkı |
|---|---|---|---:|---:|
| İlk deneme | [Kaynak](reflection/initial-whole-coupe-back.png) | [Parçalar](reflection/initial-panels-coupe-back.png) | 1,6143 | 16,6462 |
| Ortak yansıma | [Kaynak](reflection/reflection-whole-coupe-back.png) | [Parçalar](reflection/reflection-panels-coupe-back.png) | 0,1351 | 6,8110 |
| Yansıma ve cam sırası | [Kaynak](reflection/sorted-whole-coupe-back.png) | [Parçalar](reflection/sorted-panels-coupe-back.png) | 0,0017 | 0,0091 |

[Farklar](reflection/difference.json) aynı ayarlarda çekilmiş iki görüntü arasındaki kanal başına ortalama mutlak farktır. RGB kanalları 0–255 aralığındadır. [Dört açıdaki bağımsız tekrarda](reflection/angles.json) ön, arka, profil ve üst çekimlerde tam kare ortalaması Vela’da en fazla 0,0028, Kora’da 0,0010 çıktı. Tekil kanal farkları 43’e çıkabildi. Yerel ışık, arka plan ve pozlama her çiftte aynı kaldı.

## Tekrarlama

`node scripts/vehicles/compare-body.mjs --capture .tools/yeni-govde` ile 16 yeni stüdyo karesi al. `node scripts/vehicles/compare-body.mjs --pixels` ile kayıtlı ilk altı görüntüden tabloyu yeniden hesapla.

`npm run test:impact -- .tools/yeni-carpisma` yeni bir dizinde iki dili ve her hedefi çalıştırır. Hazır iki test projesini kullanmak için sonuna sırasıyla Sürüş Pisti ve Regent test dizinlerini ekle. `node scripts/vehicles/damage-report.mjs --video` kayıtları, ses düzeylerini ve film sürelerini denetler. `node scripts/vehicles/partition.mjs` parçalara ayrılan modellerin üçgenlerini ve malzemelerini kaynakla karşılaştırır.

Buradaki Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma logoları kaldırdı, boyayı, malzemeleri ve çamurlukları değiştirdi, hareketli yürüyen aksamı, lambaları ve aerodinamik parçaları ekledi. [Değişiklikler ve atıf](../../assets/vehicles/LICENSE.md). Vela ve Kora için bu sürümde mevcut yüzeyleri bağımsız parçalara ayırdık. Ham çalışma dosyaları ve kullanıcı referansları dağıtıma dahil değildir.
