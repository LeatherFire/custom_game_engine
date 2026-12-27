# AI03 · Tek oturumda salt okunur MCP

27 Aralık 2026 · M3 Pro, macOS 26.6, Node 25.9.0 · [Kullanım](../../scripts/mcp/README.md) · [Ölçümler](review.json) · [Tekrarlama](../../scripts/mcp/verify.mjs)

**Canlı editör.** Gerçek winit penceresinde Metal yüzeyinden panel çizilmeden önce görüntü alındı. İlk oturumda görüntü izni kapalıydı ve okuma reddedildi. İkinci oturumda seçilen 2 numaralı küp, 3 numaralı küreyle değişti. Önceki kayıt küpü döndürdü. Hatalı JS paketi eski görüntünün kaynak kimliğini değiştirmedi. Paket düzelince hata temizlendi. Paylaşım kapandığında ve otomobile geçildiğinde eski anahtarla kayıtlı görüntü tekrar alınamadı. Pencere açma, seçim ve kapatma için yalnız doğrulama ikilisine derlenen [denetim girişi](../../src/editor/sharing/live_check.rs) kullanıldı. MCP istemcisi denetim komutu gönderemez.

[![3B görünüm](viewport.png)](viewport.png)

1920×972 gerçek 3B alandan gelen yanıt 1440×729. Ekran okuma ve PNG isteyen örnekte 30,401 ms, istemeyen farklı bir örnekte 7,822 ms. İlkinde işlemcinin yüzeyi aldıktan sonra gerçek sahne komutlarını göndermesi 0,426 ms, 3B güncelleme aralığı 8,268 ms. Bu iki değer fiziksel ekran süresini ölçmez. Tek örnekler alındı. Aynı bilgisayarda Blender da çalışıyordu. Kare üretimi açıkken ayrı zamanlama doğrulaması [H14](../metalfx/README.md) kapsamındadır.

**Bağımsız oyunlar.** Resmî istemci ve sunucu ayrı işlemlerde standart giriş ve çıkışla haberleşti. İki hedefte aynı beş denemenin kaynak anahtarları eşleşti. İlk ve son denemede iki fener, eksik dokuda yalnız küre ve zemin göründü. TS tip ve betik hatalarında 2. görüntü eskimiş, 1. görüntü son eksiksiz kare olarak kaldı. Rust oyununda iki Cargo raporu okundu, görüntü istekleri reddedildi.

| Hedef | İlk | Doku eksik | Düzeltme |
|---|---|---|---|
| Metal | [1](metal-first.png) | [2](metal-missing.png) | [5](metal-fixed.png) |
| Chrome WebGPU | [1](web-first.png) | [2](web-missing.png) | [5](web-fixed.png) |

AI02 son çizimin CPU ve GPU beklemesini `frameMs` alanında ölçer. Chrome’da son komut paketi sahneye aktarıldıktan sonra, Metal’de paketle çizim çağrısına girerken sayaç başlar. Eski karenin süresi sonraki denemenin istek süresinin yerine geçmez. Bu deney bir hız karşılaştırması değildir.

`npm run test:mcp` ile [sınır denetimleri](../../scripts/mcp/scope.test.mjs), canlı pencere ve bağımsız oyunlar birlikte çalışır. `node scripts/mcp/verify.mjs --check` kaydı ve yedi PNG özetini karşılaştırır. Paylaşım anahtarı, yerel dosya yolu ve özel proje yayımlanmaz. İstemci sohbeti, oyun denetimi ve AI04 düzenleme izni verilmedi.
