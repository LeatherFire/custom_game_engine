# UI14 · Kayıtlı seçimler

30 Aralık 2026 · Apple M3 Pro · Metal · 2560 × 1708 · Türkçe ve İngilizce native editör

[Sahne ağacında aramanın yanındaki yer imini açın](../../GUIDE.tr.md#kayıtlı-seçimler). Liste adı seçimi çağırır. **+** başka bir seçimi koruyarak ekler. **…** adı ve üyeleri düzenler. Bir nesne birden fazla listede yer alabilir. Nesnenin üstünü, konumunu ve oyun davranışını bu işlem değiştirmez.

## Regent LX · TypeScript

Kamera ve araç “Sürüş kontrolü” adıyla kaydedildi. Güneş seçiliyken **+** ile üç nesne, liste adına tıklanınca yalnız ilk iki nesne seçildi.

![Kamerayı ve aracı tutan ilk kayıt](saved.png)

Liste adı “Güneş ve araç” olarak değiştirildi. Güneş eklendi ve kamera çıkarıldı. Aynı projenin `impact` sahnesinde bu liste yoktu. `main` yeniden açılınca seçim sırası `regent`, `sun` oldu.

![Üyeler ve ad, yeniden açılan sahnede](recall.png)

## Sahne Atölyesi · Rust

İkinci projenin `main` sahnesi boş bir liste menüsüyle açıldı. Beş üye kaydedildi. Doğu koltuğu gizlendi, batı koltuğu kilitlendi ve fincan silindi. Liste yalnız masayı ve vazoyu seçti. İki görünüm tercihi de korundu.

![Beş üyeden ikisi seçilebiliyor. Üç ayrı engel gösteriliyor](members.png)

Silme geri alındı, göz ve kilitler sıfırlandı. Belge yeniden açılınca beş üye özgün sırayla seçildi. Liste silme onayı iptal edildi, tek bir üye çıkarılıp geri eklendi ve liste onayla silindi. Seçili beş nesne korundu. Tekrar açınca yalnız Regent’in kendi listesi vardı.

![Geri gelen beş üye ve seçili sahne nesneleri](restored.png)

## Paketlenmiş editörde yeniden açılış

`npm run editor:app` sonrasında yerel uygulama imzası doğrulandı. Proje merkezi, Regent LX ve Sürüş Pisti’nin ana ve hasar sahneleri açıldı. Ardından test projesindeki aynı Regent LX belgesini üç ayrı uygulama sürecinde açtık. İlkinde deneyin ayar klasörünü, ikincisinde yeni bir klasörü, üçüncüsünde ilk klasörü tekrar kullandık. **Yer imi sayacı sırasıyla 1, 0 ve 1 gösterdi.** Sahne ile liste dosyaları açılışlarda aynı kaldı. Bu deneyi tekrarlarken proje klasörünü sabit tutun ve yalnız `LUMA_EDITOR_LAYOUT` değerini değiştirin.

## Son kontroller

UI14 ve ilişkili ağaç, yerel kayıt ve görünürlük testleri birlikte 19/19 geçti. İkinci Metal koşusunda dört karenin RGBA kanallarını ilk koşuyla karşılaştırdık. Kanal başına en büyük fark 255 üzerinden 1 oldu. `recall` birebir aynıydı. Diğerlerinde 4.372.480 pikselden `members` için 43, `restored` için 76, `saved` için 729 piksel farklıydı.

`npm run test:selection`, `npm run test:area`, `npm run test:visibility`, `npm run test:studio` ve `npm run check` geçti. Çalışma alanı deneyi 138 editör, 12 seçim ve bir görüntü kontrolü içeriyor. Bu gruplar aynı testlerin bazılarını tekrar çalıştırıyor.

## Tekrarlama ve sınırlar

- `npm run test:sets` yeni bir klasörde iki bağımsız proje oluşturur. [Test](../../src/editor/level/tests/sets.rs) seçimleri hazırlar, gerçek panelde düğmelere ve metin alanlarına egui olayları gönderir. Ekranlar Metal’den alınır. [Denetim](../../scripts/scenes/sets.mjs) iki Game.json, iki giriş kaynağı ve üç sahnenin önceki ve sonraki özetlerini karşılaştırır. Yedi dosya da aynı kaldı. Yerel listede kalan ad, üyeler ve sıra ayrıca doğrulandı.
- `node scripts/scenes/sets.mjs --check` saklanan dört PNG’nin boyutlarını ve birbirinden farklılığını denetler. Yeni bir etkileşim testi için üstteki komutu kullanın. [Birim testleri](../../src/editor/level/sets/tests.rs) bozuk kayıt, eşzamanlı düzenleme, tekrar deneme, geçici kimlikler ve erişilemeyen seçimleri de kapsar.
- Kişisel listeler bu Mac’te proje klasörü, proje kimliği ve sahneye bağlıdır. Yeni nesneler sahne kaydedilene kadar geçicidir. Dışarıdan aynı kimliği yeniden kullanan bir belge o nesnenin üyeliğini devralır. Liste değişiklikleri sahnenin geri alma geçmişine girmez. Dosya çakışmaları otomatik birleştirilmez.
- Bu deney editör işlemlerini ölçer. Kareler canlı FPS ölçümü değildir. WebGPU oyuncusu değişmedi. Eşlenmiş UE5 ve gerçek M1 karşılaştırmaları ertelendi.
