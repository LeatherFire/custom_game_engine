# UI07 · Projeye ait sahne

29 Aralık 2026 · Apple M3 Pro · [D1 ve P1](../../roadmap/UI.md#ui07--bağımsız-oyunun-sahnesini-düzenleme) · [Kullanım](../../scripts/scenes/README.md) · [İkinci sahne ve araçlar](../vehicles/README.md)

**Proje Merkezi → Yeni proje → Sahne Atölyesi** bir oda ve bir oyun oluşturur. **Sahneyi düzenle / main** ile aç. Editörün kaydettiği `scenes/main.luma.scene.json` dosyasını oyun da yükler. Kaynak örnekler [TS](../../scripts/scenes/game.ts) ve [Rust](../../scripts/scenes/game.rs).

![Aynı sahnede kendi kimliğini taşıyan iki koltuk](ts-web-turn.png)

## Ne değişti?

Sahne, proje içindeki diğer belgelerle birlikte **⌘O** ile aranabilir. [Güncel çalışma alanı](../workbench/README.md) hazır projeleri, sahne seçimini ve kaynak düzenlemeyi gösteriyor.

[Metal deneyi](../../src/editor/level/tests.rs) aynı modeli paylaşan iki koltuktan sağdakini 22 cm taşıdı. Düzenlemeyi geri aldı, yeniden uyguladı, nokta ve spot ışığının gölge seçimini kaldırdı. Kaydedip yeniden açınca soldaki koltuk yerindeydi. Her dilde tam üç satır değişti. İki oyunun ürettiği son sahnenin SHA-256 değeri eşit. [Değişiklikler ve kaynak özetleri](editing.json).

| Deney | TypeScript | Rust |
|---|---|---|
| Proje verisi | [46 düğüm, 16 varlık, paket başına 47 dosya karşılaştırması](ts-package.json) | [Aynı içerik](rust-package.json) |
| Mac paketi | Yerel imza kontrolü ve 24 kare | Yerel imza kontrolü ve 24 kare |
| Chrome WebGPU | [İlk görünüm](ts-web-start.png) ve [tıklamadan sonra](ts-web-turn.png) | [İlk görünüm](rust-web-start.png) ve [tıklamadan sonra](rust-web-turn.png) |
| AI02 | [Metal](ai02-metal.png) ve [WebGPU](ai02-web.png) | İki hedefte derleme denetimi |

Her web paketinde iki tıklama denendi. Oyun yalnız doğudaki koltuğu döndürüp eski konumuna getirdi. Paket içerikleri, seçilen belge, modeller, yan dosyalar ve lisanslar kaynakla karşılaştırıldı. Listede olmayan taslak, editör, MCP ve tanı araçları dışarıda kaldı. Yerel imza, Developer ID veya noter doğrulaması sağlamıyor.

## Hata ve yenileme

- Altı girdi reddedildi. Dizin dışına çıkan ad, yalnız büyük harfi farklı iki ad, sembolik bağlantı, uyumsuz sürüm, üst-alt döngüsü ve listelenmemiş model. Ayrı birim testi aynı dosyayı iki editör açtığında ikinci kaydın ilkini ezmesini engeller.
- TS geliştirme oturumunda sürüm 77 reddedilince [çalışan paket](../../scripts/scenes/reload.mjs) değişmedi. Ardından soldaki koltuğun 37 cm taşınması ve ilk yerleşime dönüş iki ayrı yenileme üretti. [Ara görüntü](hot-web.png).
- Salt okunur [MCP sorgusu](mcp.json) her hedefte aynı 46 düğümü, üst kimliklerini ve güncel AI02 görüntü özetini buldu. Kullanıcının editör adlarını paylaşmıyor. Her iki TS tanısında ağaç rüzgârının dosya adına bağlı olduğunu bildiren mevcut `WIND_NAME_DEPENDENT` uyarısı var.

## Tekrar

`npm run test:scenes` ayrı bir geçici dizinde iki oyun oluşturur. [Yedi PNG'yi](record.json) ve dört JSON raporunu incele. Kayıtları doğrulamak için `node scripts/scenes/report.mjs` çalıştır. Yeni gözden geçirilmiş kanıtların özetlerini yalnız yenileme sırasında `--reviewed` ile yaz.

Bu deney eski kod tabanlı oyunları veya UI03 kişisel düzenlemelerini otomatik olarak dönüştürmez. Çalışma alanındaki **Oynat** belge fiziğini ve bileşenleri sınar. Bağımsız oyunun kendi kodu proje merkezindeki **Çalıştır** ile açılır. Kamera, kullanıcı arayüzü ve davranış kodu oyuna aittir.

[Sahne varlıkları](../../assets/interiors/LICENSE.md) · [Doğa kaynakları ve izinleri](../../assets/nature/LICENSE.md)
