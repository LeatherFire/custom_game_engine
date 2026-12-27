# Luma Engine · Developer Preview 3.1

[English](#english) · [Türkçe](#türkçe) · [Source and license](#source-and-license)

## Türkçe

**Mac’te hemen oyna.** Arşivin tamamını bir klasöre çıkar. `Mac` içindeki **Kıyı Nöbeti** uygulamasını aç. **Yola çık** ile başla. WASD ile yürü, bakmak için sürükle. Çam, Dalga ve Güneş levhalarına yaklaş ve tıkla. Esc ile mola ver. Son ziyaretin uygulamayı kapatınca korunur.

- **Luma Editor** proje merkezinde açılır. **Hazır sahneler** ile hemen düzenleme yap. Nesne bırak, ⌘D ile çoğalt, ⌘Z ile geri al, ⌘↩ ile oynat. ⌘⇧P ile projelere dön. Sahne kayıtları oyunlarından ayrı kalır.
- **Projeler** ekranında paketteki beş oyunu seçebilir veya bir şablondan kendi oyununu oluşturabilirsin. Önce aşağıdaki denetimi yap. **Ayarlar** üzerinden npm bağımlılıklarını kur ve araçları denetle. Yalnız tanıdığın projelere güven. Mac ve WebGPU için oynat, tanı al ve paketle. Uyumlu Mac’lerde **MetalFX ara kareleri** isteğe bağlı ve başlangıçta kapalıdır.
- **İki Oda TS** ve **İki Oda Rust** ile Bahçe Salonu’nda güneşi çevir. **Oda değiştir** ile Plak Odası’na geç. Gölgeyi kapatıp aç. Esc ile menüyü gizle, tıklayarak geri getir. Kaynaklar `Games` dizininde.
- Editörde ⌘K ile kamera, hizalama ve çizim ayarlarını ara. **MCP** ile açıkça paylaştığın bir editör oturumunu salt okunur inceleyebilirsin. Görüntü ayrıca izin ister. [MCP kılavuzu](../../mcp/README.md)
- **First Light TS** ve **First Light Rust** aynı başlangıç oyunudur. Bakır küreyi WASD ile mavi karenin üzerine götür. Bir sürümü diğerinden bağımsız düzenleyebilirsin.
- Bu paket Apple Silicon içindir. Uygulamalar yerel olarak imzalandı. Apple noter onayı yok. Sistem açılışı engellerse doğrulanmış kaynakları kullanarak yerelde derle. [Apple güvenlik bilgileri](https://support.apple.com/tr-tr/102445)

**WebGPU ile oyna.** Node.js kuruluysa `Play Web.command` dosyasını aç veya bu klasörde `node start.mjs` çalıştır. Yazılan yerel adresi WebGPU destekli bir tarayıcıda aç. Durdurmak için terminalde Ctrl+C kullan. Web ve Mac ayrı kayıt tutar. Kayıtların için aynı tarayıcı profili ve portu kullan.

**Geliştir.** Aşağıdaki denetimi dosyaları düzenlemeden önce çalıştır. Motor ve oyun klasörlerini birlikte taşı. Xcode komut satırı araçları, rustup, Rust 1.90+, Node.js ve npm gereken ek araçlardır. Node 22.x serisinde 22.18 veya üzerini, diğer sürümlerde 24.2 veya üzerini kullan. Web geliştirme için gereken wasm-bindgen sürümünü ilk komutlar gösterir. İlk kurulum internete bağlanır. Web tanısı için ayrıca Chrome gerekir. Tanı komutu Playwright CLI’ı npm üzerinden çağırır.

Hazır sahnede bir nesne ya da ışık seç. **Ayrıntılar** başlığını tıkla veya F2’ye bas. Yeni adı girip Enter ile uygula. Boş ad özgün etiketi geri getirir. ⌘S sahnenin ayrı düzenleme dosyasını kaydeder. **Sahne ağacı → Filtre → Işık → Gölgeli** atlas kullanan lambaları gösterir.

## English

**Play on Mac.** Extract the entire archive. In `Mac`, open **Kıyı Nöbeti** (Shore Watch). Select **English**, then **Start walk**. Walk with WASD, drag to look and click the Pine, Wave and Sun signs in order. Esc pauses. The last sign survives a restart.

- **Luma Editor** opens the project center. Choose **Sample scenes** to start editing immediately. Drop an object, duplicate with ⌘D, undo with ⌘Z and play with ⌘↩. Return to projects with ⌘⇧P. Scene edits stay separate from game sources.
- **Projects** lists the five bundled games and templates for your own projects. Verify the archive first. Use **Settings** to install npm dependencies and check developer tools. Only trust projects you recognize. Run, diagnose and package for Mac or WebGPU. On compatible Macs, **MetalFX frame generation** is opt-in and off by default.
- **İki Oda TS** and **İki Oda Rust** are the two versions of Two Rooms. Choose **English** in the game. Turn the sun, switch rooms and toggle shadows. Press Esc for a clean view and click to restore the controls. Edit the copies in `Games`.
- In the editor, press ⌘K to search camera, snapping and rendering settings. **MCP** offers read-only inspection of one explicitly shared session. Images require separate permission. [MCP guide](../../mcp/README.md)
- **First Light TS** and **First Light Rust** are independent versions of the same starter. Move the copper ball to the blue square with WASD.
- These Apple Silicon apps are ad hoc signed and have no Apple notarization. If macOS blocks launch, build locally from trusted source. [Apple security information](https://support.apple.com/en-us/102445)

**Play on WebGPU.** With Node.js installed, open `Play Web.command` on Mac or run `node start.mjs` here. Open the printed address in a WebGPU browser. Press Ctrl+C to stop. Use the same browser profile, host and port to keep progress. Mac and browser saves are separate.

**Develop.** Verify a fresh copy before editing. Move Engine and Games together. Install Xcode Command Line Tools, Rust 1.90+ via rustup, Node.js and npm. Use Node 22.18 or later in the 22.x line, or 24.2 and later. The first commands report the required wasm-bindgen version. Setup needs an internet connection. Web diagnostics also need Chrome and use Playwright CLI via npm.

To rename an object or light in a sample scene, click its **Details** heading or press F2. Type a name and press Enter. An empty name restores the original label. ⌘S saves the separate editor file. **Outliner → Filter → Lights → Casting** shows lights using the shadow atlas.

### Kurulum / Setup

```sh
node verify.mjs
node Engine/scripts/preview/doctor.mjs
```

Web geliştirme araçları eksikse denetimin önerdiği komutları uygula. / Run the following commands only if the WebAssembly target or CLI is missing.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.114 --locked
```

Paketin kökünden / From the preview folder

```sh
cd Engine
npm ci
cargo fetch --locked --target aarch64-apple-darwin --target wasm32-unknown-unknown
cd "../Games/Kıyı Nöbeti"
node luma.mjs run
```

Oyun dizininde / From any game folder

```sh
node luma.mjs diagnose --platform both
node luma.mjs run --platform web
node luma.mjs package
```

- TypeScript · `src/main.ts` · Sıcak yenileme / Hot reload
- Rust · `src/lib.rs` · Yeniden çalıştır / Rebuild on run

Yeni oyun için Engine klasöründe çalıştır. / Create a new game from the Engine folder.

```sh
npm run luma -- create "../Games/My Game" --lang ts
npm run room:demo -- "../Games/Studio" --lang rust
```

Kendi oyununu oluştururken yeni proje kimliğini koru. Kıyı Nöbeti’nin kaynak sürümü ve Mac uygulaması aynı ilerleme kaydını kullanır. / Keep the new project ID when making your own game. The supplied Shore Watch source and Mac app share one save.

## Source and license

`VERSION.json` records the exact source revision and tools. `Engine` includes the source and sample assets. `Games` contains editable projects. Rebuilds go to each project’s own dist folder. `Web` can be served as a static site over HTTPS with the WebAssembly MIME type `application/wasm`.

See `LICENSE`, `NOTICE`, `Engine/assets/LICENSE.md` and `Engine/CONTRIBUTING.md`. Each game has a `NOTICE.md` and a `licenses` directory. The [public repository](https://github.com/LeatherFire/custom_game_engine) contains the complete history.

The preview omits the full Git LFS evidence gallery. Clone the repository linked in VERSION.json and fetch LFS data for archival checks. SHA-256 checks identify changes relative to the supplied manifest. Obtain the archive and its digest from a trusted source.
