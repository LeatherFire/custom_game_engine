# K06 · Rıhtım 07

![Rıhtım 07, TypeScript WebGPU, çizgi görünümü](ts/line-street.png)

29 Aralık 2026 · Native editör → **Hazır sahneler → Rıhtım 07**. Bir kamera seç ve **Ayrıntılar → Görsel stil** bölümünü aç. **Standart**, **Çizgi** ve **Baskı** aynı 3B sahne üzerinde çalışır. Editörde **Oynat** ile gez. Oyunda **WASD** ile sür, **C** ile kamera değiştir, **R** ile sıfırla.

Kullanıcının [kısa video referansındaki](https://www.instagram.com/reels/DfXAPKkhvSB/) koyu ince çizgiler, sıcak gökyüzü, soğuk gölgeler ve katmanlı sokak silueti çıkış noktasıydı. Cadde, tramvay durağı, tabelalar, bitkiler, iskele ve üst hatlar [bu örnek için üretildi](../../assets/pier/LICENSE.md). Klipten kare, model veya ses alınmadı. Sahne 65 düğümden oluşur. Sokak on ortak GLB kullanır. Çarpışmalar kaldırım, bina sınırları, yol ve uç bariyerleri için basit hacimlerle tanımlıdır.

## Aynı kamera, üç görünüm

| Çekim | Standart | Çizgi | Baskı |
| --- | --- | --- | --- |
| M3 Pro · Metal editör | [Sokak](metal/standard.png) | [Kayıtlı kamera](metal/authored.png) | [Hazır ayar](metal/print.png) |
| TypeScript · Chrome WebGPU | [Sokak](ts/standard-street.png) | [Sokak](ts/line-street.png) | [Sokak](ts/print-street.png) |
| TypeScript · Araca bağlı | [Takip](ts/standard-car.png) | [Takip](ts/line-car.png) | [Takip](ts/print-car.png) |
| Rust · Chrome WebGPU | [Sokak](rust/standard-street.png) | [Sokak](rust/line-street.png) | [Sokak](rust/print-street.png) |
| Rust · Araca bağlı | [Takip](rust/standard-car.png) | [Takip](rust/line-car.png) | [Takip](rust/print-car.png) |

[Editör ayarı](metal/inspector.png) · [TS hareket](ts/line-go.png) · [Rust hareket](rust/line-go.png)

[TS](ts/check.json) ve [Rust](rust/check.json) denemelerinde her stilde dört tekerin yerde olduğu doğrulandı. Araca bağlı kameraya geçildikten sonra hız 4 m/s üstüne çıktı. Durağan dış çekimde standart görüntüye göre kanal başına ortalama mutlak fark 8 bitlik ölçekte TS’de 30,894 ve 25,883, Rust’ta 30,751 ve 25,946 oldu. Bu ölçüm stilin etkisini saptar. Kalite puanı veya performans karşılaştırması vermez. Web baskısında özel palet ve beş ton, Metal’de hazır baskı ayarı kullanıldı. [Metal testi](../../src/editor/level/tests/style.rs) standart ayara dönüşü ve bekleme sırasında son karenin her modda aynı piksellerle sunulmasını da sınar.

## Kendi oyununa ekle

```ts
scene.camera({
  position: [3.16, 1.43, 8.74], target: [-0.58, 2.22, -2.01], fov: 43,
  look: 'natural',
  style: { preset: 'line', contour: 93, tones: 7 }
})
```

`style` alanı yoksa standart görüntü kullanılır. `preset` için `line` veya `print` seç. `contour` 0–100 arası tam sayı, varsayılan 80. `tones` 2–12 arası tam sayı, varsayılan 6. İsteğe bağlı `palette` mürekkep, gölge, açık ton ve gökyüzü sırasıyla dört `#rrggbb` rengi alır. D1 kamera bileşeni aynı sözlüğü saklar. [Rust örneği](../../scripts/pier/game.rs) sahneden okuduğu stili `CameraSettings::with_style` ile uygular. Kodda `Some(CameraStyle::print())` veya `Some(CameraStyle::line())` da kullanılabilir. [TS örneği](../../scripts/pier/game.ts) yeni kamera komutlarında kayıtlı stili korur.

[Son görüntü geçişi](../../src/screen/display.wgsl) var olan renk ve derinlik örneklerinden siluetleri çıkarır. Renk işlemi ışık ve pozlamadan sonra, oyun arayüzünden önce yapılır. Baskı noktaları ekran koordinatlarındadır. Kontur bir ekran etkisidir. Saydam katmanlarda ve bir pikselden ince uzak detaylarda kalınlık değişebilir.

## Yeniden üretme

```sh
node scripts/pier/make.mjs --check
npm run pier:demo -- ../PierTS
npm run pier:demo -- ../PierRust --lang rust
node ../PierTS/luma.mjs package --platform web
node ../PierRust/luma.mjs package --platform web
node scripts/pier/verify.mjs ../PierTS ../PierShotsTS
node scripts/pier/verify.mjs ../PierRust ../PierShotsRust
LUMA_STYLE_PROJECT="$PWD/../PierTS" LUMA_STYLE_CAPTURE="$PWD/../PierMetal" \
  cargo test --release --locked --features editor,diagnostics,audio-check --bin luma-engine style_and_standby -- --ignored --test-threads=1
node scripts/pier/report.mjs --pixels
```

Son komut kayıtlı sekiz karşılaştırmayı FFmpeg ile pikselden yeniden ölçer. Yeni çekimler için boş klasör adları seç. Kayıtlı görüntüleri incelemeden değiştirme.

Buradaki Vela GT gövdesi Eric Chadwick’in [Car Concept](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/e124e8d8d7330a5372bc2b4d00d39a4a9d7997ea/Models/CarConcept) modelinden uyarlandı. © 2024 Darmstadt Graphics Group GmbH · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma logoları kaldırdı, boyayı, malzemeleri ve çamurlukları değiştirdi, hareketli yürüyen aksamı, lambaları ve aerodinamik parçaları ekledi. [Değişiklikler ve atıf](../../assets/vehicles/LICENSE.md).
