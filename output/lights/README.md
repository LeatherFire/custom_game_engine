# L08 · Hareketli nokta ve spot ışıklar

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome WebGPU · [Ölçümler](pixels.json) · [Deney](../../scripts/diagnostics/verify-lights.mjs) · [Oyun kodu](../../GUIDE.tr.md#nokta-ve-spot-ışıklar)

Kırmızı lamba soldaki kutuyu, mavi spot sağdakini aydınlatıyor. Dördüncü güncellemede ikisini karşı tarafa taşıyınca renkler de taraf değiştirdi. Aynı sahnenin ışıkları kaldırılmış hâlinde iki ölçüm alanı da siyah.

| Durum | Metal | WebGPU |
| --- | --- | --- |
| Nokta ve spot | ![Yerel ışıklar](metal-lit.png) | ![WebGPU yerel ışıklar](web-lit.png) |
| Konum değişti | ![Yer değiştirme](metal-swapped.png) | ![WebGPU yer değiştirme](web-swapped.png) |
| İki bağımsız nokta ışığı | ![Duvardaki iki lamba](metal-points.png) | ![WebGPU duvardaki iki lamba](web-points.png) |
| Dar spot | ![15 derece](metal-narrow.png) | ![WebGPU 15 derece](web-narrow.png) |
| Geniş spot | ![35 derece](metal-wide.png) | ![WebGPU 35 derece](web-wide.png) |

## Nasıl ölçtük?

AI02 her hedefte aynı TypeScript kaynağını 32 adım çalıştırdı. Güneş sıfırda. 768 × 512 PNG üzerinde solda, ortada ve sağda 62 × 58 piksellik alanların 8 bit sRGB kanal ortalamaları alındı. [Ham dosya](pixels.json) her karenin SHA-256 özetini, ışık türlerini, dünya konumlarını, kullanılan kimlikleri ve uyarıları içerir.

| Deney | Metal gözlemi | WebGPU karşılığı |
| --- | --- | --- |
| [Başlangıç](metal-dark.png) ve [silme](metal-removed.png) | İki kutu da (0, 0, 0). | [Başlangıç](web-dark.png) ve [silme](web-removed.png) aynı sonucu verdi. |
| [100 km](metal-far.png) | X yönünde 100.000,0005 m ötede kırmızı kutu (255, 132, 101,9). Mavi kutunun kırmızı kanalı 8,5’ten 8,4’e indi. | [Uzak sahnede](web-far.png) ışık konumu ve renk baskınlığı korundu. |
| Spot yarı açısı ve yumuşak kenar | 15° ve 0,15’ten 35° ve 0,45’e geçerken merkezde kırmızı 245,7 → 245,8. Kenarda 0 → 215,1. | [Dar](web-narrow.png) ve [geniş](web-wide.png) örneklerin merkezi aydınlık kaldı. |
| [67 ışık](metal-limit.png) | Ortak çizim listesine 1–64 girdi. | [Aynı küme](web-limit.png) seçildi. Her iki AI02 raporunda `LOCAL_LIGHT_LIMIT` ile 65, 66 ve 67 kimlikleri bildirildi. |

## Bağımsız Rust oyunu

[Aynı oyun kodunu](../../scripts/diagnostics/lights.rs) 100 km ötede [Metal oyuncusuyla](../../tests/lights.rs) ekran dışı hedefe çizdik. Web’de bağımsız oyun paketini Chrome’da açtık. Metal’de hareket girdisini oyuncuya verdik. Tarayıcıda D ve A tuşlarını kullandık. [Altı örnekteki kanal ortalamalarını](rust.json) karşılaştıran [test](../../scripts/diagnostics/rust-lights.mjs) sol ve sağ ölçüm alanlarında hedefler arası 8 birimden küçük fark, renkli durumda baskın kanalda 40 birimden büyük ayrım arar. Silme sonrasında her kanalda ortalama 18’in altında kalmalıdır. Ölçülen en büyük fark 2,1 oldu. Silme sonrasında her iki kutudaki tüm kanal ortalamaları sıfırdı.

| 100 km | İlk konum | D ile taşıma | A ile silme |
| --- | --- | --- | --- |
| Metal | ![Rust başlangıç](rust-metal-far.png) | ![Rust taşıma](rust-metal-swapped.png) | ![Rust silme](rust-metal-removed.png) |
| WebGPU | ![Web başlangıç](rust-web-far.png) | ![Web taşıma](rust-web-swapped.png) | ![Web silme](rust-web-removed.png) |

## Kapsam

Öncelik kamera odağına uzaklık, eşitlikte ışık kimliği. En çok 64 ışık kullanılır. Kaynaklar dünya koordinatlarında tutulur. Yerel ışıkların gölge haritası yok. L09 için yöntem seçilmedi. Bu deney fiziksel ışık birimlerini, dolaylı sekmenin doğruluğunu veya 64 yoğun ışık altındaki kare süresini ölçmüyor. Görseller Luma temel şekilleriyle üretildi.

[M06-C malzeme deneyini](../scattering/README.md) `npm run test:scattering` ile yeniledik. Eski referanslarla birlikte 28 Metal ve WebGPU çifti denetimden geçti. Kontrol levhasında [16 × 16 pikselin yeşil kanal ortalaması](../../scripts/scattering/shadow.mjs) yaklaşık 207 idi. Arka ışığı engelleyince her iki hedefte de 129,62’ye düştü. `KHR_lights_punctual` uyarısı bitki modelinde korunuyor. L08 oyun veya editör tarafından oluşturulan ışıkları çizer. glTF dosyasına gömülü ışıklar henüz otomatik aktarılmıyor.

## Tekrarlama

`npm run test:lights` iki tanı oyuncusunu kurar. Bunun için Apple Silicon, WebGPU destekli Chrome, Playwright CLI, wasm-bindgen ve piksel okuma için ffmpeg gerekir. Yeni sonuçlar `.tools/ai02/lights-*/review` ve `.tools/ai02/rust-lights-*/review` altında kalır. Görüntüleri karşılaştırdıktan sonra arşive taşı. `node scripts/diagnostics/verify-lights.mjs --check` mevcut 24 görüntünün özetlerini, sayımları ve ölçüm koşullarını denetler.
