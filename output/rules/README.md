# UI15 · Kurala göre seçim

30 Aralık 2026 · M3 Pro · Metal · 2560 × 1708 · Türkçe ve İngilizce native editör

**Sahne ağacı → yer imi → Kurallar → Yeni kural** yolunu açın. [Kılavuz](../../GUIDE.tr.md#kurala-göre-seçim) filtrelerin nasıl çalıştığını anlatıyor. Kayıtlı kuralı her çağırdığınızda editör güncel belgeyi tarar. Önizlemeye bakarken önceki seçim korunur.

## Regent LX · TypeScript

Hasar sahnesinde **Tür → Küp**, **Çarpışma → Sabit** seçildi. Araç seçiliyken önizleme üç bariyeri buldu. Sabit glTF zemin ve çarpışması kapalı şeritler sonuçlara girmedi. **Seç** komutu `run-stop`, `short-stop` ve `offset-stop` nesnelerini belge sırasıyla seçti.

![Üç bariyer önizlemede, otomobil hâlâ seçili](barriers.png)

Kural **Sabit bariyerler** adıyla kaydedildi. `main` sahnesi kendi boş kural listesiyle açıldı. `impact` yeniden açılınca kaydedilen kural üç engeli buldu. Dar engelin kopyası henüz sahneye kaydedilmeden kuralı tekrar çağırdık. Sonuç dörde çıktı. Çoğaltmayı geri alıp kuralı çağırınca ilk üç kimlik geri geldi.

![Kural değişmeden eklenen dördüncü nesne ve seçili bariyerler](updated.png)

## Sahne Atölyesi · Rust

**Parent → Oturma alanı** seçildi. Menü kapatılıp yeniden açıldığında taslakta **Reading corner** adı ve seçilen üst grup korundu. İki koltuk da dosyada üst gruptan önce geliyordu. Önizleme ikisini buldu ve fincanı seçili bıraktı. **Select** ikisini seçti. Kural kaydedildi.

![İki alt nesnenin önizlemesi](branch.png)

Doğu koltuğu kilitliyken **Add to selection** yalnız batı koltuğunu fincana ekledi. Batı koltuğu da gizlenince iki engel ayrı gösterildi. İki seçim düğmesi devre dışı kaldı. Fincan seçili kalırken göz ve kilit tercihleri korundu.

![Kilitli ve gizli sonuçlar, seçilebilir nesne yok](blocked.png)

Görünüm sıfırlandıktan sonra **Name / ID** alanına `east` yazılıp kural güncellendi. Yeniden açılınca yalnız doğu koltuğu seçildi. Kural onayla silindi. Sonraki açılışta oda kuralı yoktu ve Regent kuralı kendi sahnesindeydi.

## Doğrulama

Son turda seçim listeleri, kurallar, yerel kayıt, görünürlük ve sahne ağacı için Metal deneyi dahil 31 test geçti. `npm run check` de başarıyla tamamlandı.

- `npm run test:rules` yeni iki proje oluşturur. [Metal testi](../../src/editor/level/tests/rules.rs) gerçek panelde egui tıklama ve metin olaylarını kullanır. Belgeye nesne çoğaltma, gizleme ve kilitler test düzeninden uygulanır. [Denetim](../../scripts/scenes/rules.mjs) iki Game.json, iki giriş kaynağı ve üç sahne dosyasının özetlerini önce ve sonra karşılaştırır. Yedi dosya değişmedi. Tek yerel kuralda ad ve koşullar vardı, sonuç kimlikleri yoktu.
- `node scripts/scenes/rules.mjs --check` arşivdeki dört PNG’nin boyutlarını ve birbirinden farklılığını denetler. Yeni bir etkileşim testi için üstteki komutu kullanın.
- [Eşleşme](../../src/editor/level/sets/rule/tests.rs), [kişisel kayıt](../../src/editor/level/sets/rules/tests.rs) ve [erişim](../../src/editor/level/sets/tests.rs) testleri aynı ada sahip dalları, 64 katlı ters sıradaki hiyerarşiyi, silinmiş üstü, taşınan ve eklenen nesneleri, bozuk dosyaları, iki pencereyi ve UI14 listelerinin korunmasını kapsar.

## Önceki işlevlerin denetimi

`npm run test:sets` ve `npm run test:visibility` geçti. UI14’ün dört açısını değişiklik öncesinde ve sonrasında açtık. 2560 × 1708 görüntüde menüyü dışarıda bırakan sol bölümde (x 0–1659, y 156–1235) kanal farkı en çok 1/255 oldu. Yer imi menüsü iki sekmeye genişlediği için görüntünün tamamı farklı.

`npm run test:studio` ile 150 editör testi, 12 seçim testi ve bir Metal görüntü karşılaştırması geçti. 1920 × 1080 sahne alanında panel açık ve kapalıyken en büyük kanal farkı 1/255 oldu. Kontrol kümeleri kısmen aynı testleri içerir.

## Uygulamayı yeniden açma

`npm run editor:app` ile hazırlanan uygulamanın yerel imzası doğrulandı. Proje merkezi ile Regent LX ve Sürüş Pisti’nin ana ve hasar sahneleri açıldı. Kural deneyi yapılan aynı `impact` belgesini üç ayrı süreçte açarak `LUMA_EDITOR_LAYOUT` için önce deney klasörünü, sonra boş bir klasörü ve tekrar deney klasörünü kullandık. Yer imi sayacı sırasıyla **1, 0, 1** gösterdi. Sahne ve yerel JSON dosyaları değişmedi. Kullanıcının kişisel ayarlarına örnek kural eklenmedi.

## Sınırlar

Kuralı çağırmak o an bir seçim yapar. Daha sonra nesne eklenirse kuralı tekrar çağırın. Tüm dolu alanlar birlikte eşleşir. Ad veya kimlikte metin araması sözcük kökü çözümlemesi yapmaz. Yeni üst nesneye bağlı kuralı kaydetmeden önce belgeyi kaydedin. Kaybolan üst kimliğiyle çağrı mevcut seçimi korur. Dışarıdan düzenlenen bir belge aynı kimliği farklı bir dala verirse o dal izlenir.

Bu deney yalnız native editörü kapsar. Oyun dosya biçimi, TS ve Rust oyun API’leri ve WebGPU çizimi değişmedi. Görüntüler canlı hız ölçümü değildir. Gerçek M1 ve eşlenmiş UE5 doğrulamaları ertelendi.
