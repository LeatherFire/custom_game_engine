# J01 · Motor klasörüne dokunmadan yeni oyun

20 Aralık 2026 · Karar bekliyor · [J05 ve Kehribar](RUST-GAME.md) · [AI02 sahne raporu](DIAGNOSTICS.md) · [Plan](../ROADMAP.md)

**Hedef** başka birinin boş bir klasörden başlayarak kendi sahnesini Mac ve tarayıcıda açabilmesi. Örnek oyunların kaynaklarını değiştirmesine gerek kalmamalı.

| Seçim | İlk teslimat | Sınır |
|---|---|---|
| A · TypeScript başlangıç projesi | Ayrı klasör, ilk sahne ve sıcak yenileme | Dağıtım ve Rust paketleri ayrı işlemler olarak kalır. |
| **B · Ortak proje araçları** | TypeScript veya Rust seçerek proje oluşturma, çalıştırma, tanı alma ve iki hedef için paketleme | İlk sürüm komut satırından çalışır. |
| C · Native proje yöneticisi | Editörden proje oluşturma, açma ve paketleme | Proje biçimi ve araçlar oturduktan sonra arayüz için ayrı karar gerekir. |

**Önerim B.** [Rust paketleyicisini](../scripts/package-rust.mjs) ve mevcut TypeScript derlemesini genişletelim. İki dilin de kullandığı varlık listesi ve lisans denetimi ortak olsun. Tek bir programlama dili veya oyun döngüsü dayatmayalım. Kullanıcı seçiminden önce proje biçimini, yeni bir ana kütüphaneyi veya oyun API’sini değiştirmeyelim.

## Önerilen kabul

- Kehribar’dan bağımsız ikinci bir oyunu ayrı klasörde oluştur. Motorun örnek sahne listesini değiştirmeden çalıştır. Bir modeli veya dokuyu kaldırıp [AI02](../output/diagnostics/README.md) ile eksik kaynağı doğru projede göster.
- TypeScript sıcak yenilemesini ve Rust derleme tanılarını koru. Proje adı ve dizininde boşluk ve Türkçe karakter dene. Mevcut projenin üzerine yazma.
- Yalnız seçilen varlıkları, yan dosyaları ve gerekli lisansları içeren Mac uygulaması ile web klasörü üret. Editor, MCP, tanı derlemesi ve başka oyunlara ait içerik çıktıya girmesin.
- Üretilen oyunu kaynak klasörü olmadan aç. Temiz Mac kurulumu ve tarayıcı deneyi için ayrı kanıt kaydet. Geliştirme makinesindeki çalıştırmayı temiz cihaz doğrulaması olarak sayma.
