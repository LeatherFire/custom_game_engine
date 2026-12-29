# Proje sahneleri

[Luma Editor](../../GUIDE.tr.md) → **Proje Merkezi → Yeni proje → Sahne Atölyesi**. Bir dil seç, yeni bir klasör oluştur ve **Sahneyi düzenle / main** ile aç. **Sürüş Pisti** ve [Regent LX](../vehicles/sedan/README.md) de aynı biçimi kullanır. [Araçların kılavuzu](../vehicles/README.md) ve [editör deneyi](../../output/scenes/README.md) ayrı ayrı izlenebilir.

Komut satırından iki bağımsız örnek oluşturabilirsin.

```sh
npm run scene:demo -- "../Odam"
npm run scene:demo -- "../Rust Odam" --lang rust
npm run editor -- --document "../Odam/scenes/main.luma.scene.json"
```

Editörde sahne ağacından veya görünümden bir koltuk seç. Adını, üst nesnesini ya da yerel dönüşümünü değiştir. Üst nesne değiştiğinde editör dünya konumunu korur. Grubu taşıdığında altındaki nesneler birlikte hareket eder. İçerik panelinden model, şekil, ışık veya araç ekleyebilirsin. **Değişiklikleri göster** ile değişecek kayıtları incele, ardından kaydet. Dosya dışarıda değişmişse editör kaydı durdurur. Kopyayı ayrı bir yerde koruyup iki sürümün farklarını incele.

Seçimi kaldır veya **Güneş** öğesini seç. **Ayrıntılar → Sahne sisi** ile tüm sahnenin ayarını değiştir. `fog` belgenin kökünde yer alır. `false` sisi kapatır. `true` etkin çizim ayarındaki sis yöntemini kullanır. **Devral** alanı kayıttan çıkarır. Oyun birden çok sahne yüklerse en son açıkça belirtilen seçim geçerli olur. Seçim yoksa önceki motor varsayılanı kullanılır.

Editörün **Oynat** düğmesi belgeyi motor içinde simüle eder. **Durdur** düzenleme konumlarına ve kameraya döner. Oyun kodunun tıklama gibi davranışlarını görmek için Proje Merkezi'nde oyunu çalıştır. Örnekte tıklayınca doğudaki koltuk döner. Terminalde oyun dizininden `node luma.mjs run`, `node luma.mjs run --platform web`, `node luma.mjs diagnose --platform both` ve `node luma.mjs package` kullanılır.

## D1 dosyası

`Game.json` içinde `"scenes": ["main"]` kaydı `scenes/main.luma.scene.json` yolunu seçer. Editörde yeni bir sahne oluşturmak bu listeye ekler. Eski bir oyuna otomatik olarak yükleme çağrısı eklenmez. Birden çok sahne varsa oyun hangi sahneyi veya sahneleri yükleyeceğini seçer.

```json
{
  "schema": 1,
  "nodes": [
    {"id": "desk", "name": "Çalışma masası"},
    {
      "id": "desk-top",
      "parent": "desk",
      "transform": {"position": [0, 0.74, 0], "scale": [1.6, 0.06, 0.75]},
      "mesh": "box",
      "material": {"color": "#725340", "roughness": 0.52},
      "body": {}
    },
    {
      "id": "lamp",
      "parent": "desk",
      "transform": {"position": [0.4, 1.5, 0]},
      "light": {"kind": "point", "intensity": 4, "range": 3, "shadow": true}
    }
  ]
}
```

- `id` kalıcıdır. En fazla 80 ASCII karakter, başlangıçta harf veya rakam, devamında bunlara ek olarak `_` ve `-` geçerli. `name` kullanıcıya görünen addır. `parent` aynı belgedeki bir kimliği seçer. Düğümlerin sırası bağlantıları değiştirmez.
- Yerel konum metre, dönüş `[x, y, z]` radyan ve YXZ sırasıyla uygulanır. Editör derece gösterir. Yukarı +Y, ileri −Z. Varsayılan konum ve dönüş sıfır, ölçek bir. Negatif ölçek, döngü ve eksen kayması geçersizdir. Araç veya hareketli gövde başka düğümlerin üstü olamaz.
- Editörde yerleştirilen **yeni** küpler ve küreler `"body":{"dynamic":false,"grip":1}` ile başlar. Belgeyi elle yazarken `body` olmadan eklenen geometri yalnız görünür. Yüklemek ve çoğaltmak bu seçimi değiştirmez. [Ayrıntılar ve çarpışma](../../output/assembly/README.md).
- `mesh` bir şekil veya `{"model":"assets/desk.glb"}` olabilir. `material`, `body`, `sound` geometriye, `animation` modele bağlanır. `body.boxSize` modelin çarpışma kutusudur. `body.grip` tekerleklerin tutuşuna etki eder. `vehicle` kendi şasi ve tekerlerini kurar. İsteğe bağlı `audio` ve `lamps` ses ve emisyonu, `panels` ve `instruments` ise gövde ve gösterge modellerini bağlar. Yüklenen sahnenin `vehicle(id)` nesnesi tek aracın `drive`, `panel` ve `reset` isteklerini alır. Belge başına en çok bir kamera ve bir güneş kullanılabilir.
- Model ve ses yollarını `Game.json` içindeki `assets` listesine kendi lisanslarıyla kaydet. Yan dosyaları koru. Projede en çok 128 sahne, toplam 16 MiB sahne verisi, belge başına 4 MiB, 8192 düğüm, 64 düzey sınırı var. [Şema ve doğrulama](../../src/document.rs), [varlık denetimi](../projects/resources.mjs).

## P1 oyun bağlantısı

[TypeScript](game.ts) kurulumunda `const room = scene.load('main')` ile başla. `room.node('chair-east')` bir nesneyi bulur. `node.components` dosyadaki bileşenleri, `node.transform` yerel dönüşümü verir. `node.set({rotation: [0, 0.4, 0]})` belirtilen alanları değiştirir. `room.vehicle('kora')` bir araç denetleyicisi verir. `room.unload()` yalnız o yüklemeye ait nesne ve bileşenleri kaldırır. Yeni yüklemede eski bağlar geçersizdir.

[Rust](game.rs) için `Game::start` içinde `let room = commands.load("main")?;` kullan. `room.node("chair-east")?` kurulum verisini okur. `room.set(commands, "chair-east", pose)?;` tam yerel dönüşümü iletir. Geçerli bileşenler için `room.object`, `room.light` ve `room.vehicle` ile çalışma zamanı kimliklerini al. `room.unload(commands)` bağı tüketir.

Her iki dilde oyun içindeki hareketler dosyayı değiştirmez. Çalışma zamanı kimliklerini kayıtlara yazma. Bir sahne iki kez yüklendiğinde her kopyanın kendi bağı vardır. AI02 tanısından [salt okunur MCP](../mcp/README.md) ile düğümler ve araçlar okunabilir. Rust proje tanısı derleme düzeyindedir.

`npm run test:scenes` yeni bir geçici dizinde iki proje kurar. Düzenlemeyi, kaydetmeyi, yeniden açmayı, TS sıcak yenilemeyi, iki platformda tanı ve paket içeriklerini denetler.
