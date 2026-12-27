# UI06 · Native çalışma alanı

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Metal · [Karar ve kısayollar](../../roadmap/UI.md#ui06--gelişmiş-native-çalışma-alanı) · [Deneyi çalıştır](../../scripts/studio.mjs)

![Sahne ağacı, görünüm, tutamaç, malzeme ve içerik tarayıcısı](scene.png)

[Sahne ağacında F2 ile ad ver ve gölgeli ışıkları bul](outliner/README.md) · [İki Oda’yı oyun olarak aç](../preview-3/rooms/README.md)

**Bir odanın köşesini kurmak için** içerikten iki kutu ekle. Ayrıntılar panelinden boyutlarını ayarla. Taşınacak kutuyu seç, ardından Shift ile diğerine tıkla. ⌘Z bu hareketi tek adımda geri alır. ⇧F kamerayı seçime getirir. ⇧⌘1 ile bakışı kaydet, ⌘1 ile geri çağır. ⌘K ayarları arar. `ışık`, `isik` ve `light` aynı ayarları bulur.

| Çalışma alanı | Ne kontrol edildi? |
| --- | --- |
| [Kamera](camera.png) · [Kılavuzlar](grid.png) | Kaynak kamera, dört kişisel bakış, dikey görüş açısı, eksenler, ölçülü ızgara, kadraj, üçler çizgisi, güvenli alan |
| [Hizalama](snap.png) · [Arama](find.png) | Taşıma, döndürme ve ölçek adımları birbirinden bağımsız. Klavyeyle hassas taşıma, ızgaraya oturtma ve yakın iki sınır köşesini birleştirme |
| [Renk](palette.png) · [İngilizce ışık araçları](light.png) | İki yana yerleştirilmiş paneller, ada ve türe göre filtre, tek nesneye renk ve yüzey ayarı, spotun açısı, menzili ve yumuşak kenarı |
| [Dar düzen](compact.png) · [Dar ayarlar](compact-settings.png) | 1280×760 pikselde iki kat ölçek, kısalan başlıklar, kaydırılabilir alanlar. Geniş düzen 2560×1708 |

## Neyi ölçtük?

- 49 editör ve uygulama testi, 5 seçim testi ve ayrı panel testi geçti. Deney hem olağan hem de Metal isteyen işaretli testleri içerir. Gerçek proje işlemleri `npm run test:hub` ile ayrı çalışır. [Birim ve Metal senaryoları](../../src/editor/workspace/tests.rs) kayıt, yeniden açma, hatalı tercihleri koruma, seçim odağı, kaçışla iptal, çoğaltma, silme ve malzeme yalıtımını kapsıyor.
- 100 km uzaktaki iki duvarın en yakın kutu köşeleri arasında başlangıçta 0,249870 m, ikinci denemede döndürülmüş halde 0,297931 m fark vardı. İki sonuç da bir mikrometrenin altında kaldı. İlk çiftte düz yüzlerin aralığı ayrıca denetlendi. Bu yöntem modelin tek tek köşelerini seçmez. Eğri veya pahlı yüzeylerde boşluk kalabilir.
- Aynı kamerada panel kapalı 1920×1080 kare ile geniş pencerenin 1920×1080 sahne bölgesi karşılaştırıldı. En büyük RGBA farkı 255 üzerinden 1 oldu. Alt çubukta görülen hızlar tekil test çizimlerine ait. Süre kıyası için aşağıdaki ayrı deney geçerli.
- Kayıt biçimi sürüm 1. Kullanıcının düzen ve bakışları ayrı bir tercihler dosyasında, sahnedeki nesne değişiklikleri kaynak imzasına bağlı kendi kaydında. Projeye ya da çalışan oyuna aktarım yapılmıyor. Eski kayıt imzaları uyuşmazsa saklanıyor. Işık kılavuzları editör katmanında, derinlik testi yapmıyor. [AI03](../mcp/README.md) sahne görüntüsünde editör arayüzü yok.

## Metal ile WebGPU

[148 eşlenmiş kare](platform.tsv) dört sahnede aynı hareketi izliyor. Chrome ve Metal 1920×1080. RGB hatası 0–255 aralığında kanal başına mutlak fark ortalaması. Son sütun 37 karenin tamamında herhangi bir kanalda 32’yi aşan piksel sayısı. Yüksek fark bulunan kırpmalar da incelendi.

| Sahne | Kare çifti | RGB | 32 üstü |
| --- | ---: | ---: | ---: |
| Küp ve küre | 37 | 0,021065 | 0 |
| Fener | 37 | 0,017503 | 0 |
| Orman | 37 | 0,075740 | 62 |
| Cam Atölyesi | 37 | 0,041448 | 7 |

## Süreler

İki ayrı kayıtta eski ve yeni sürüm aynı `main` sahnesinde, 1920×1080 Metal, DDGI + SSGI ve yerel yansıma + SSR açıkken çalıştırıldı. Panel açıkken 2560×1708 pencere boyutu kullanıldı. Her kare sonunda GPU beklendi. Bu sayılar döngü gecikmesidir. Canlı ekran hızı, M1 veya UE5 karşılaştırması çıkarılamaz. [İlk ölçüm](frames.tsv) ile [tekrar](repeat.tsv) her biri iki ters sırada dört durumdan 180’er kare içerir. İki deneyde toplam 2.880 örnek var.

| Durum | İlk ortalama / ortanca / p95 (ms) | Tekrar ortalama / ortanca / p95 (ms) |
| --- | ---: | ---: |
| 7c969f6 · panel kapalı | 9,334 / 9,368 / 10,961 | 25,486 / 10,587 / 74,629 |
| UI06 · panel kapalı | 16,296 / 9,327 / 66,397 | 15,872 / 9,794 / 66,137 |
| 7c969f6 · panel açık | 10,375 / 9,617 / 14,886 | 11,353 / 10,093 / 18,123 |
| UI06 · panel açık | 11,435 / 9,894 / 18,510 | 22,937 / 9,781 / 76,759 |

Adaptör takılı, pil %80. Arka planda Blender ve sistem işlemleri çalışıyordu. İlk kaydın ilk turunda her iki sürümün panel kapalı ortalaması 9,1 ms civarındaydı. İkinci turda yeni sürüm panel kapalıyken 47 kare 25 ms’yi aştı. Tekrarda eski sürüm panel kapalıyken de p95 74,63 ms oldu. Yük kontrol altında olmadığı için bu farklardan editörün maliyetini güvenle ayıramıyoruz.

**Proje ve ajan deneyi** · [J06](../project-center/README.md) denetimi iki dilde Mac ve WebGPU paketlerini baştan üretti. Dört paket komut satırı karşılıklarıyla eşleşti. Oyun kaynakları korundu. MetalFX kapalıyken 24, açıkken 24 gerçek kareye ek 21 ara kare sunuldu. CLI tekrarında üretilen ara kare sayısı 21–22 oldu. [AI03](../mcp/README.md) denetimi canlı paylaşımı, 10 TS denemesini ve iki Cargo raporunu tekrar doğruladı.

## Tekrarlama

```sh
npm run test:studio
npm run test:platform
npm run test:hub
npm run test:mcp
node scripts/studio.mjs --check
```

Süre kıyası için önce `7c969f6` kodunda `cargo build --release --locked --features editor --bin luma-engine` çalıştırıldı. O çalıştırılabilir dosyayı farklı bir dizinde sakla. İki sürüm aynı TS paketini kullanırken `npm run test:studio -- --before /tam/yol/eski-luma-engine` komutuyla her iki ölçümü yeniden üret. Yalnız güvendiğin bir yerel program ver. Tekrarlar ayrı `.tools/ui06/work-*` klasörlerine yazılır. Kanıt denetimi dokuz PNG’nin [özetini](images.json), çözünürlükleri, her turun kare numaralarını ve platform tablosunu doğrular.

Görüntülerde yalnız hazır örnekler var. [Örnek kaynakları](../../assets/LICENSE.md) arasında içerik küçük resmindeki [Car Concept](../../assets/car/LICENSE.md) de bulunuyor. Otomobil Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), Luma malzeme, doku, UV ve logo düzenlemeleriyle. Kişisel yollar, çalışma alanı, proje geçmişi ve bağlantı bilgileri eklenmedi.
