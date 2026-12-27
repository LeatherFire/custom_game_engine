# İki Oda

**Oda değiştir** ile gün ışığı alan Bahçe Salonu’ndan sıcak lambalarla aydınlatılan Plak Odası’na geç. **English** ile oyun dilini değiştir.

- Bahçe Salonu’nda **Güneşi çevir** ile koltuğun üzerindeki gölgeyi izle. **Güneşi kıs** güneşin gücünü %17’ye indirir. Pozlamanın yerleşmesi birkaç saniye sürebilir.
- Plak Odası’nda **Gölgeyi kapat** ile aynı lambaların halıya etkisini karşılaştır. **Işıkları kapat** ile kendi ışığını yayan yüzeyleri görebilirsin. Lambalar sönünce gölge düğmesi devre dışı kalır.
- **Yakın plan** ile sehpayı veya pikabı incele. Sürükleyerek etrafa bak. **İlk bakış** ilk kamera konumuna döner. **Esc** ile düğmeleri gizle, tıklayarak geri getir.

## Çalıştır ve değiştir

- `node luma.mjs run` ile Mac’te, `node luma.mjs run --platform web` ile WebGPU’da dene.
<!-- ts -->- `node luma.mjs diagnose --platform both --steps 32` TypeScript oyununun ilk 32 adımını iki hedefte inceler.
<!-- end --><!-- rust -->- `node luma.mjs diagnose --platform both` iki hedefte Rust kodunun derlenebilirliğini denetler.
<!-- end -->
- `node luma.mjs package` Mac uygulamasını ve statik web dağıtımını hazırlar.

<!-- ts -->
`src/rooms.ts` içindeki ilk `moss-chair` satırında son sayı olan `1.19` değerini değiştir. `src/main.ts` oda değiştirirken eski nesneleri ve ışıkları siler. Bir ışıkta `shadow: true` alanını kaldırırsan ışık açık kalır. Sığmayan gölgeler için tanı raporunda `LOCAL_SHADOW_LIMIT` ile ışığın kimliğini ara.
<!-- end -->
<!-- rust -->
`src/rooms.rs` içindeki ilk `moss-chair` çağrısının son sayısı koltuğun ölçeğidir. `src/lib.rs` oda değiştirirken eski nesneleri ve ışıkları siler. Bir lambada `.shadow(false)` ile ışığı koruyarak gölgeyi kapatabilirsin. Derlemek için oyunu tekrar çalıştır.
<!-- end -->

Konumlar metre cinsindendir. Plak Odası’nda 18 ışıktan altısı gölge üretir. Dört spot birer yüz, iki nokta ışığı altışar yüz kullanır. Ortak atlas 16 yüz alır. Bir modeli başka projeye taşırken bağlı `maps/` dosyalarını ve lisans kaydını koru.

Editörde kaydettiğin örnek sahne değişiklikleri bu bağımsız kopyaya otomatik uygulanmaz. Pikap sessiz bir 3B nesnedir.

## Two Rooms

Select **English** and try **Turn sun** in the Garden Room. Choose **Switch room** to visit the Listening Room. Compare the shadow under the chair with **Shadows off**, then turn off the lamps. **Close-up** moves to the coffee table or the record player. Drag to look around. **Esc** hides the controls and a click brings them back.

Run `node luma.mjs run` on Mac or add `--platform web` for WebGPU. Use `node luma.mjs package` to build both. This is an independent copy. Edits to sample scenes in the editor stay separate.

<!-- ts -->Open `src/rooms.ts` to adjust furniture, cameras and lights. Change the last argument (`1.19`) on the first `moss-chair` or remove `shadow: true` from a light. See `src/main.ts` for controls and room changes. Run `node luma.mjs diagnose --platform both --steps 32` to inspect both frames.<!-- end -->
<!-- rust -->Open `src/rooms.rs` to adjust furniture, cameras and lights. Change the last argument of the first `moss-chair` placement or set a light to `.shadow(false)`. See `src/lib.rs` for controls and room changes. Rerun to rebuild. Use `node luma.mjs diagnose --platform both` to check compilation for both targets.<!-- end -->

Positions use meters. Two point lights use six faces each and four spots use one face each, filling the 16-face shadow atlas. Keep the linked `maps/` files and license when moving a model. The record player is a silent prop.
