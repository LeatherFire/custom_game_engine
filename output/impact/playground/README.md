# R12 · Hasar Alanı

**Proje Merkezi → Hazır sahneler → Hasar Alanı** ile aç. **⌘O → side → Oynat** yolunu izle ve aracı yerinde bırak. Rampadan inen küre sol ön kapıya çarpar. **Gövde izleri** altında darbe noktasına tıkla. **Hareketli yükleri gizle** yalnız görünümü değiştirir, temas sürer. **Durdur → Oynat** yükü de başlangıca alır. **Aracı sıfırla** aracı onarır.

| Regent LX · darbe öncesi | Aynı açıdan yan darbe sonrası |
| --- | --- |
| ![Sağlam sol ön kapı ve cam](metal-side-before.png) | ![Kapıda içe göçme, boya aşınması ve yan camda açıklık](metal-side-after.png) |

## Düzenlenebilir deneyler

Her belge tek araçla açılır. Rayı, rampayı, yükün boyutunu veya bırakma yüksekliğini düzenleyip tekrar dene. **Yeni proje → Hasar Alanı** ile ayrı TypeScript veya Rust kopyası oluşturabilirsin. **Çalıştır** bağımsız oyunun `main` belgesini yükler. Seçili belgeyi denemek için **Oynat** kullan.

| Regent LX | Vela GT | Kora 4×4 | Ne yapılır? |
| --- | --- | --- | --- |
| `main` | `vela` | `kora` | W ile ön duvar, S ile arka duvar. A/D ile dış şeritlere veya mavi direğe yönel. |
| `left` | `vela-left` | `kora-left` | W’yi basılı tut, sol raya sürtün. |
| `right` | `vela-right` | `kora-right` | W’yi basılı tut, sağ raya sürtün. |
| `side` | `vela-side` | `kora-side` | Bekle. 1,5 m çapındaki küre soldan gelir. |
| `roof` | `vela-roof` | `kora-roof` | Bekle. Merkezi 4,7 m yüksekteki blok tavana düşer. |
| `glass` | `vela-glass` | `kora-glass` | Bekle. 1,25 m çapındaki küre ön camın üst kenarını hedefler. |

[17 şablon ve dil birleşimi](templates.json) yeni dizinlerde oluşturuldu. Hasar Alanı iki dilde de 18 belge ve bunlar dahil toplam 95 kaynak kullanıyor. Eski örnek proje dosyaları değiştirilmedi.

### Editörde inceleme

![Editörde sol kapı ve gövde izinin sağda seçilmesi](inspection-tr.png)

Yerel [panel deneyi](../../../src/editor/level/tests/playground.rs) 2560 × 1708 pencerede Türkçe ve İngilizce açıldı. Darbe sonrasında araç gövdesi seçili. Sağdaki Ayrıntılar paneli 0 mekanik hasar ve sol yanda %99 görsel göçük şiddeti gösteriyor. Alttaki FPS sayacı bu çevrimdışı karede hız ölçümü için kullanılamaz.

## Metal · Apple M3 Pro · 1280 × 720

[Editör deneyi](../../../src/editor/level/tests/playground.rs), üç araçta beşer ayrı temas koşulunu çalıştırdı. Her ray geçişinde araç 41 metreyi aştığında, diğer deneylerde araç yerinde beklerken [şasi konumu ve gövde izleri](metal.json) kaydedildi. 15 koşulun tamamında Durdur sonrasında izler temizlendi ve sahne dosyası başlangıçtaki baytlarıyla aynı kaldı.

<!-- metal -->
| Araç | Sol / sağ rayda iz uzunluğu | Sol / sağ raydan sonra şasi X | Yan darbe | Tavan | Ön cam bölgesi |
| --- | ---: | ---: | ---: | ---: | ---: |
| Regent LX | 4,84 / 4,84 m | +1,318 / −1,318 m | 0,990 | 0,926 | 0,923 |
| Vela GT | 4,46 / 4,46 m | +1,306 / −1,303 m | 1,000 | 1,000 | 1,000 |
| Kora 4×4 | 4,08 / 4,08 m | +1,306 / −1,306 m | 0,900 | 0,852 | 0,840 |
<!-- /metal -->

**X** sağa doğru artar. İz uzunluğu, gövde üzerinde tanımlanan çizik bölgesinin uzunluğudur. Teker boşluklarında görünen boya miktarı değişir. Son üç sütun en güçlü göçüğün 0–1 arası görsel şiddetini verir. Örneğin Regent’in sol kapı izi şasi merkezine göre yaklaşık (−0,895, +0,123, −0,350) m konumunda. Bu koşullarda sürüşü etkileyen hasar eşiği aşılmadı. `hits` ve `amount` sıfır kalırken kapı göçebiliyor ve cam kırılabiliyor.

| Regent LX · sol ray | Regent LX · ön cam |
| --- | --- |
| ![İki kapı boyunca sol ray izi](metal-left-after.png) | ![Ön camda çatlaklar ve üst çerçevede göçük](metal-glass-after.png) |
| **Tavana düşen blok** | **Aynı yük gizlendiğinde göçük** |
| ![Tavanda duran turuncu blok](metal-roof-live.png) | ![Üstten göçüğe odaklanan kamera](metal-roof-focus.png) |
| **Vela GT · sol ray** | **Kora 4×4 · sol ray** |
| ![Vela kapısındaki uzun çizik](metal-vela-left-focus.png) | ![Kora üzerindeki 27 işaretinden geçen çizik](metal-kora-left-focus.png) |

Yakın çekimler oyun zamanı dururken alındı. Karşılaştırma karelerinde rampa, küre ve blok görüntüden çıkarıldı. Bloklu kare yükü gösteriyor. [Ayrı GPU deneyi](../../../src/renderer/fracture_test.rs) ortak gölgelendirici işlevlerini 32 × 32 örnekte sınadı. [Çıktıda](metal-gpu.txt) çarpılan taraftaki camda 531, karşı camda 0, üstten darbe alan ön camda 31 örnekte açıklık var. Sürtünmede 229 örneğin aşınma değeri 0,35’i geçti. Bunlar hesaplama örnekleri, ekran görüntüsündeki piksel sayısı farklıdır.

## WebGPU · Chrome · Regent LX · 1152 × 720

<!-- browser -->
Sağ ray görüntüleri TypeScript, kabin görüntüleri Rust paketinden alındı. [Rust koşusunda](rust-summary.json) sol ve sağ raylardaki X konumları sırasıyla +1,609 m ve −1,600 m. Yandan, tavandan ve ön cam bölgesinden gelen yüklerde gövdenin boş koşuya göre en yüksek hız farkları sırasıyla 0,00707 / 0,00925 / 0,00430 m/s.
<!-- /browser -->

[Paket deneyi](../../../scripts/vehicles/playground-web.mjs), ayrı bir kopyada aynı kontrolleri ve sabit 1/30 saniyelik zaman adımlarını kullandı. [Boş şeritle](web-control.json) karşılaştırıldığında gazın 162. adımında [sol ray](web-left.json) aracı 1,609 m sağa, [sağ ray](web-right.json) 1,600 m sola itti. Bu anda araç yaklaşık 45,57 m ilerlemişti. Metal kaydı farklı bir mesafede alındı.

| Sağ raya temas | Durduktan sonra sağ kapılar |
| --- | --- |
| ![Sağ raydan geçiş](web-right-contact.png) | ![Sağ kapılarda kalan iz](web-right-detail.png) |
| **Ön cama darbe, sürücü koltuğu** | **R ile araç sıfırlandıktan sonra** |
| ![Ön camda çatlak, yerinde kalan ibreler ve alçalan dikiz aynası](web-glass-detail.png) | ![Cam ve gösterge paneli ilk durumunda](web-glass-reset.png) |

TypeScript koşusunun ilk 96 adımında gaz verilmedi. [Özet](web-summary.json), boş şeridin aynı adımındaki gövde hızına göre en büyük farkı gösterir. [Yandan gelen küre](web-side.json) 62. adımda sağa 0,00707 m/s, [tavan bloğu](web-roof.json) 23. adımda aşağı 0,00925 m/s, [cam küresi](web-glass.json) 26. adımda aşağı 0,00430 m/s hız farkı oluşturdu. Altı koşuda da araç hareket etti, frenle durdu ve sıfırlama sonrasında dört tekeri zemine bastı.

### Serbest alanda ön ve arka duvarlar

Metal'de ayrıca üç serbest sürüş belgesinde W ve S ile altı çarpma denendi. Her araçta ön duvar ön bölgede, arka duvar arka bölgede göçük bıraktı. Regent, Vela ve Kora için ön / arka görsel şiddet sırasıyla 0,986 / 0,700, 1,000 / 0,910 ve 0,988 / 0,758 oldu. Altı görüntü incelendi. Vela'nın önden darbe karesinde yangın efektinin bir bölümü gövdeyi örtüyor.

## Sınırlar

- Düşen şekillerin hacmi ve temas hızı görsel şiddeti etkiler. Rapier kütlesi değişmez. Şiddet değeri gerçek sacın ne kadar ezildiğini veya yükün ağırlığını ölçmez.
- Gövde başına en fazla iki iz raporlanır. Cam ve kaporta sonucu model geometrisine bağlıdır. Üç modelin her birinde aynı boyutta cam açıklığı beklenmez.
- Şiddetli ön cam darbesinde güneşlik ve dikiz aynası aşağı iner. İlk denemede torpido da eziliyordu. Yeni kayıtta ibreler yuvalarında kalıyor. Sabit çarpışma şekli her kıvrımı izlemediği için yükle tavan kısmen kesişebilir. Cam parçaları için bağımsız fizik yok.
- Bu sette WebGPU ölçümü Regent LX ile sınırlı. Sabit adımlı görüntülerden canlı FPS çıkarılamaz. M1 ve UE5 karşılaştırması yapılmadı.

## Tekrarlama

Depo kökünden, yeni bir çalışma diziniyle sırayla çalıştır.

```sh
work="$(mktemp -d)"
npm run test:playground
node scripts/vehicles/playground-report.mjs --check
npm run test:templates -- "$work/variants"
npm run vehicle:playground -- "$work/lab" --lang ts
LUMA_VEHICLE_TEST_PROJECT="$work/lab" LUMA_VEHICLE_CAPTURE="$work/metal" \
  cargo test --locked --release --features editor,diagnostics,audio-check \
  --bin luma-engine playground_with_metal -- --ignored --nocapture --test-threads=1
LUMA_VEHICLE_TEST_PROJECT="$work/lab" LUMA_VEHICLE_CAPTURE="$work/walls" \
  cargo test --locked --release --features editor,diagnostics,audio-check \
  --bin luma-engine playground_walls -- --ignored --nocapture --test-threads=1
cargo test --locked --release --lib fracture_gpu -- --ignored --nocapture --test-threads=1
(cd "$work/lab" && node luma.mjs package --platform web)
node scripts/vehicles/playground-web.mjs "$work/lab" "$work/web"
(cd output/impact/playground && shasum -a 256 -c SHA256SUMS)
```

Paneli tekrar görmek için Metal komutunda `playground_with_metal` yerine `inspect_playground_dashboard` ve yeni bir çıktı dizini kullan. Rust karşılaştırması için ayrı bir dizinde `--lang rust` ile aynı paketleme ve WebGPU adımlarını yinele. İncelediğin kayıtları yayımlamak için `node scripts/vehicles/playground-report.mjs METAL TS_WEB RUST_WEB` kullan. Kabin görüntüleri Rust koşusundan seçilir. `templates.json` ve `inspection-tr.png` kayıtlarını kendi deneylerinden al. Yayımlamadan önce metindeki gözlemleri ve ayrı GPU deneyi çıktısını güncelle.

`shasum` depodaki seçili kayıtların bütünlüğünü denetler. Yeni koşunun konum ve izleri `$work/metal/records.json`, WebGPU özeti `$work/web/summary.json` içinde bulunur.

Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma logoları kaldırdı, boya ve malzemeleri, çamurlukları ve yürüyen aksamı değiştirdi. Ayrı gövde parçaları, lambalar ve aerodinamik elemanlar ekledi. [Atıf ve değişiklikler](../../../assets/vehicles/LICENSE.md) birlikte korunmalı.
