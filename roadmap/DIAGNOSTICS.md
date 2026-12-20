# AI02 · Hata hangi sürüme ait?

20 Aralık 2026 · Karar bekliyor · [Yol haritası](../ROADMAP.md) · [Model raporları](../output/models/README.md)

Bir doku eksikken oyun kalan nesneleri çizebilir. TypeScript değişikliği hatalıysa ekranda önceki sürüm kalabilir. İnsan ve ajan hangi dosya ile hangi görüntünün birbirine ait olduğunu anlayabilmeli.

| Seçim | Kazanım | Sınır |
|---|---|---|
| A · Günlük | Dosya, satır ve hata kodları terminalden izlenir. | Ekrandaki sahnenin hangi sürüm olduğu belirsiz kalabilir. |
| **B · Yerel durum raporu** | Son deneme, son çalışan sürüm, canlı nesneler, model raporu ve kare kimliği birlikte okunur. Hatalı güncellemede eski görüntü açıkça işaretlenir. | İstendiğinde kaydedilen JSON ve görüntü. Canlı uzaktan sorgu yok. |
| C · Canlı sorgu | Ajan bir araçla gerekli parçayı isteyebilir. | AI03 için erişim sınırları, mimari ve kütüphane kararı gerekir. |

**Önerim B.** [Q03-B](MODEL-CHECK.md) çıktısını aynı kod ve işaretçilerle kullan. Yeni bir hata biçimi veya sürekli açık bir hizmet gerekmiyor. Oyuncuya ve oyun API’sine geliştirme araçları ekleme.

## Önerilen kabul

- TypeScript tiplerinden yetenekleri çıkar. Dosya ve satır biliniyorsa aktar. Rust derleme hatası için Cargo’nun [JSON çıktısını](https://doc.rust-lang.org/cargo/reference/external-tools.html) değerlendir. Derlenemeyen oyuna çalışmış gibi kare numarası verme.
- Aynı sahnede sırasıyla başarılı yükleme, kayıp doku, hatalı TS güncellemesi ve düzeltme yap. Metal ve WebGPU’da, dosya özeti ve model kimliğiyle doğru tanıya git. Eski görüntü ile yeni hatayı ayır. İyileşince eski hata etkin görünmesin.
- Son başarılı kare ile hata arasındaki ilişkiyi ve rapor istemenin maliyetini ölç. Her kareye zorunlu GPU okuması koyma. J01 bu akışı ikinci bağımsız projede sınasın.
