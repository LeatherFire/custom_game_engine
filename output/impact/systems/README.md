# R14 ve R15 · Göçükten motor arızasına

2 Ocak 2027 · Apple M3 Pro · [Araç kararı](../../../roadmap/VEHICLES.md) · [Teknik sınırlar](../../../ARCHITECTURE.md#r14--yerel-çarpışma-ve-kalıcı-şekil)

**Yeni proje → Hasar Alanı → Sahneyi düzenle** yolunda ⌘O ile `mechanics`, `vela-mechanics` veya `kora-mechanics` seçin. **Oynat** ile başlayın. W ile 10 numaralı duvara çarpıp gazı basılı tutun. **Ayrıntılar → Mekanik sistemler** içinde sıcaklık ve gücü izleyin. R ile aracı onarın. Aynı çarpışmada bu kez gazı bırakın. Bu üç istasyonda hızlı karşılaştırma için soğutma dayanımı 0,4. Varsayılan çarpan 1. Eski projeler korunur.

## R14 · Darbe nerede ve ne kadar geniş?

![Regent’in sol tarafında dört bağımsız darbe](multi-left.png)

[Sağ taraf](multi-right.png) · [Vela GT](vela-multi-left.png) · [Kora 4×4](kora-multi-left.png) · [Metal temasları](body.json) · [Yan sürtme, tavan ve cam](wear.json) · [Fizik ve GPU deneyleri](probe.txt)

- Rapier deneyinde sabit duvar, aynı duvarın iki parçası ve dar direk sırasıyla 10,303, 10,289 ve 10,299 m/sn eşdeğer hız değişimi üretti. Ölçülen temas genişlikleri 1,75 m, 1,75 m ve 0,20 m oldu. Aynı adımda ayrı merkezler korunuyor. Karşılıklı iki darbenin biri 4. adımda, diğeri 11. adımda işlendi. Aralarında 58,3 ms vardı.
- Ayrı Metal deneyinde aynı şiddetteki direk 24,34 cm, duvar 14,92 cm görsel derinlik verdi. Merkezden 75 cm uzakta değerler 0 ve 6,98 cm oldu. 12 izin tamamında gölge konumu da sınandı. 124 örnekte astar, 43 örnekte çıplak metal okundu. Bu sayılar seçili yüzey örneklerine aittir.
- Çarpışma sınırı daha kaba bir ızgara kullanıyor. Tekrarlı darbe deneyinde aynı bölge 0, 125, 175 ve 175 mm içeri gitti. Kütle, atalet ve çarpıştırıcı kimliği korundu. Onarım başlangıç şeklini geri getirdi. Fizik yüzeyi ince kıvrımları birebir izlemiyor.
- `multi` deneyinde her araç dördü soldan ve dördü sağdan sekiz göçük aldı. Bu hafif yükler mekanik hasar eşiğini aşmadı. WebGPU’da Regent’in yanal hız farkında sekiz ayrı darbe görüldü. [TypeScript](ts-multi-detail.png) ve [Rust](rust-multi-detail.png) aynı yönde aynı sırayı verdi. Hareketli küçük cisimler artık teker kütlesinin yarısının altında kalıyorsa yay desteği sayılmıyor. Şasiyle çarpışmaya devam ediyorlar. Bu kural tüm araçlara uygulanıyor.

## R15 · Yük altındaki motor

![Gaz açıkken Regent’te ısı uyarısı](ts-mechanics-warm.png)

[Editörde hararet](mechanics-hot.png) · [Gaz bırakıldığında](mechanics-idle.png) · [Kora duruşu](kora-mechanics-stop.png) · [Rust oyuncusu](rust-mechanics-warm.png) · [Editör verileri](metal.json)

Editörde aynı vuruştan sonra gazı tutmayı ve bırakmayı karşılaştırdık. Fizik 120 Hz, kayıt 15 Hz. Süreler ilk temastan itibaren oyun saatine göre. İlk darbede gövde, motoru anında durduracak eşiğin altında kaldı.

| Model | Darbenin eşdeğer hız değişimi | Gaz açık, uyarı | Gaz açık, duruş | Gaz bırakıldı, 15. saniye |
|---|---:|---:|---:|---:|
| Regent LX | 9,89 m/sn | 3,80 sn | 8,47 sn | 96,71 °C |
| Vela GT | 9,76 m/sn | 3,93 sn | 8,80 sn | 96,14 °C |
| Kora 4×4 | 10,14 m/sn | 3,93 sn | 8,73 sn | 96,61 °C |

Chrome WebGPU’da [TS](ts-mechanics.json) ve [Rust](rust-mechanics.json) ile Regent denendi. 30 Hz giriş kaydında çarpma öncesi hız 9,60 m/sn. Gaz basılıyken uyarı 3,83 sn, duruş 8,47 sn, en yüksek sıcaklık 132 °C. Gaz 130. adımda bırakıldığında [TS](ts-idle.json) ve [Rust](rust-idle.json) 96,14 °C tepe değerinde çalışmayı sürdürdü. İki denemede de tek darbe vardı. R ile tam güç, 88 °C ve sağlam parçalar geri geldi. Editördeki deney gazı ilk temasta bıraktığı ve 15 saniye izlediği için zaman çizelgeleri farklı.

Aynı 30 Hz sürüşü Metal’de [JavaScriptCore ile TS](ts-native.json) ve [Rust](rust-native.json) için tekrarladık. Mac paketinin kaynaklarını iki oyuncuda da kullandık. Rust örnek kodu test ikilisine derlendi. Her iki dil ve hedefte temas 123., uyarı 238., duruş 377. adımda. Tepe sıcaklığı farkı 0,001 °C altında. Bu dört koşu Regent’e aittir. Vela ve Kora için bu turda Metal editör kayıtları var.

Ayrı testlerde bozuk sol fren ile sağlam sağ fren 253 ve 570 Nm verdi. Hasarlı şanzımanda vitesin devreye girmesi 20 adımdan 54 adıma çıktı. Motor, yağlama, egzoz, kopan tekerin diferansiyeli, süspansiyon, kilit ve menteşe ayrı denetlendi. Üç araçta ayrı orta darbe denemesinde birer parça koptu. Ağır darbede örneklerin açık olan patlama seçeneği çalıştı. Hararet tek başına patlama üretmedi.

## Çizim maliyeti

[Ham ölçümler](timings.json) · M3 Pro, Metal, 1280 × 720. Adaptör bağlıydı, pil başta ve sonda %78 ve şarj almıyordu. Arka plan yükü ve güç sınırı sabitlenmedi. Aynı R13 projesi, sabit kamera, özgün kalite, 16 ısınma ve 100 ölçüm çizimi. Dört turda sürüm sırası dönüşümlü. Tablo tur ortalamalarının ortancasını gösteriyor.

| Regent | 6b22035 | R14 ve R15 | Fark |
|---|---:|---:|---:|
| Sağlam | 4,781 ms | 4,784 ms | +0,003 ms |
| Sekiz iz | 5,572 ms | 5,638 ms | +0,066 ms |

Sekiz izde yaklaşık %1,18 ek süre ölçüldü. Çizim sırasında oyun zamanı durdu ve hareketli deney yükleri iki sürümde de gizlendi. GPU kuyruğunun bitişi süreye dahil. Bu deney aktif fizik, mekanik sistemlerin CPU yükü, ekran sunumu veya canlı FPS için sonuç vermez. Editör görüntülerindeki seyrek örneklenmiş sayaçları performans ölçümü olarak kullanmayın. H16, M1 ve eşlenmiş UE5 karşılaştırması açık.

## İşlemci maliyeti

[Aynı sürümde arızalar kapalı ve açık](cpu.json). Çizim olmadan her girişte dört sabit fizik adımı, komut aktarımı ve telemetri kopyası ölçüldü. İki ısınma turundan sonra her koşulu 12 defa, sırasını dönüşümlü değiştirerek çalıştırdık. Her tur 460 giriş aralığı içerir. Sahne yükleme ve JSON yazma süreleri dışarıda. Tablodaki değerler tur ortalamalarının ortancasıdır.

| Regent, dört adım | R15 kapalı | R15 açık |
|---|---:|---:|
| Önden darbe ve gazı bırakma | 36,75 µs | 37,55 µs |
| Sekiz yan darbe | 74,78 µs | 74,78 µs |

İlk deneyde fark yaklaşık 0,8 mikrosaniye. İkincide fark turdan tura değişimin altında kaldı. İki koşulda da R14 açıktı. Sonuçlar tek araç içindir. Çok araçlı trafik ve uzun sürüşte sunum ayrı ölçülmeli.

## Tekrar deneme

- [17 proje doğrulaması](templates.json) için `npm run test:templates -- .tools/yeni-projeler`. İki dilde Hasar Alanı 24 belge içerir. [Güncel 28 belgenin özetleri](scenes.json) Hasar Alanı, Regent ve Sürüş Pisti için iki dilde aynı çıktı. Eski R03 ve R07 paketleri karşılaştırılırken o tarihte bulunmayan boş `mechanics` alanı çıkarılır ve özgün dosya özeti aranır.
- `npm run test:playground`, `cargo test --locked --release --lib vehicle:: -- --test-threads=1 --nocapture` ve `cargo test --locked --release --lib fracture_gpu -- --ignored --nocapture --test-threads=1` çalıştırın.
- Editör için `LUMA_VEHICLE_TEST_PROJECT` değişkenini yeni Hasar Alanı projesine, `LUMA_VEHICLE_CAPTURE` değişkenini her denemede boş bir çıktı yoluna ayarlayın. `cargo test --locked --release --features editor,diagnostics,audio-check --bin luma-engine playground_mechanics -- --ignored --nocapture --test-threads=1` kullanın. Aynı komutta `playground_multi`, `playground_walls`, `playground_with_metal` ve `playground_draw_cost` seçilebilir.
- İşlemci deneyi için `cargo build --locked --release --features physics-check,diagnostics,audio-check --example mechanics_check` çalıştırın. Yeni Hasar Alanı proje dizininden `MOTOR/target/release/examples/mechanics_check --cost YENİ_DİZİN` kullanın.
- [Metal oyun deneyi](../../../examples/mechanics_check.rs) için tek kullanımlık bir TS Hasar Alanı oluşturun. Yalnız bu kopyada `scenes/mechanics.luma.scene.json` içeriğini `scenes/main.luma.scene.json` olarak kopyalayıp `node luma.mjs package --platform metal` çalıştırın. Motor kökünde `cargo build --locked --release --features editor,diagnostics,audio-check --example mechanics_check` ile derleyin. Paketin `Contents/Resources` dizininden `MOTOR/target/release/examples/mechanics_check ts YENİ_DİZİN` ve ikinci bir çıktı yolu ile `rust` çalıştırın.
- Her dilde proje içinde `node luma.mjs package --platform web` çalıştırın. Motor kökünde `node scripts/vehicles/playground-web.mjs PROJE YENİ_DİZİN --mechanics` ve ayrı çıktı yoluyla `--folds` kullanın. Kayıtları `node scripts/vehicles/systems-report.mjs --check` ile sınayın. Yeni kayıtları incelemeden özetleri yenilemeyin.

Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) çalışmasından uyarlandı. © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Uyarlama, parçalar ve lisanslar](../../../assets/vehicles/LICENSE.md).
