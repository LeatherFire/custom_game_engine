# Kehribar · Luma ile bir Rust oyunu

Kırmızı topu **WASD** ile sürüp beş altın taşı topla. Her taşta kısa bir ses duyulur. Beşini de alınca bir saniye sonra yeni tur başlar. Sürükleyerek kamerayı döndür, tekerlekle yaklaş. Mac’te Escape pencereyi kapatır.

![Kehribar, ilk kare](../../output/rust-game/0-rust-0.png)

## Mac’te çalıştırma

Rust ve macOS geliştirme araçları kuruluysa depo kökünden başla. Geliştirme sırasında çalışma dizini oyun klasörü olmalı.

```sh
cd games/amber
cargo run --release --locked
```

Mac oyuncusu Metal kullanır. Node, tarayıcı ve editör çalıştırmak gerekmez. Oyunun kodunu değiştirince yeniden derle. Anında yenileme için [TypeScript girişini](../../ARCHITECTURE.md#typescript-sözleşmesi) kullanabilirsin.

## Dağıtım

Depo kökünden çalıştır. Web için Rust’ın `wasm32-unknown-unknown` hedefi ile depodaki `.tools/wasm-bindgen` aracının Cargo.lock ile eşleşen sürümü gerekir. Yalnız Mac uygulaması için komutun sonuna `--app`, yalnız web için `--web` eklenebilir.

```sh
node scripts/package-rust.mjs games/amber
open games/amber/dist/Kehribar.app
python3 -m http.server 8080 --bind 127.0.0.1 --directory games/amber/dist/web
```

[localhost:8080](http://localhost:8080) adresini WebGPU destekli tarayıcıda aç. İlk tuş veya tıklama sesi etkinleştirir. Uzak sunucu için HTTPS gerekir. Mac uygulaması yerel, geçici imzalıdır. Apple noter onayı alınmadı.

## Yeni oyun yazma

1. Bu klasörün kaynaklarını kopyala. `dist` ve `target` derleme çıktılarıdır. [Cargo.toml](Cargo.toml) içinde paket adı ve motor yolunu ayarla. [main.rs](src/main.rs) içindeki paket adını ve başlığı güncelle.
2. [lib.rs](src/lib.rs) içinde oyun durumunu tut. `Game::start` sahneyi kurar. `Game::update` zamanı, girdiyi, önceki kareyi ve komut tamponunu alır. İlk çağrıda dünya boştur. Bir nesnenin kimliğini oluşturduğun karede komutlarda kullanabilirsin.
3. Gerekli dosyaları [Game.json](Game.json) içine tek tek ekle, kaynak ve lisansları [NOTICE.md](NOTICE.md) içinde belirt. Paketleyici listeyi izler. İç içe modelleri veya dokuları kendiliğinden keşfetmez. Yalnız güvendiğin Cargo projelerini derle.
4. Rust için [tipli işlemler](../../src/game.rs) ve [ortak oyun döngüsü](../../src/play.rs) kullanılır. [TS karşılığı](verify/reference.ts) doğrulama içindir. Dağıtım oyunu yalnız Rust kodunu çalıştırır. [İki hedefte yeniden üretme](../../output/rust-game/README.md) adımlarına bak.
