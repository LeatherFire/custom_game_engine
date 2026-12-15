# U01 · Luma’nın 3B yeteneklerini nasıl karşılaştıralım?

**Karar bekliyor.** Uzun vadeli hedef, Three.js ile yapılabilen 3B işleri Luma’da da kolayca kurabilmek. [Yol haritasındaki](../ROADMAP.md) tamamlanan iş sayısı bu kapsamı tek başına ölçmez.

| Seçenek | İlk çıktı | Sınır |
|---|---|---|
| **A · Kullanım örnekleriyle başla** | Üç gerçek kullanımda hangi adımların iki platformda çalıştığını, hangilerinde yeni kod gerektiğini gösteren tablo | Örneklerin dışında kalan özellikler için daha sonra tarama gerekir |
| B · Özellik listesiyle başla | Model, malzeme, animasyon, kameralar, etkileşim ve efektleri başlık başlık karşılaştıran katalog | Özelliklerin birlikte ne kadar kolay kullanılabildiği sonradan sınanır |

**Önerim A.** Önce hâlihazırda sahip olduğumuz sahnelerden yararlanabiliriz.

1. **Ürün görüntüleyici** — Bir glTF modeli aç, fareyle döndür, bir parçayı seç ve malzemesini değiştir.
2. **Oynanabilir karakter** — Klavyeyle hareket et, bir engelde dur ve duruştan yürüyüşe geç. Yürüme sesini animasyonla eşleştir.
3. **Doğa gezintisi** — Gölet ile orman arasında kamera gezdir. Su, sis, bitki hareketi, uzak dünya, çevre sesleri ve efektlerin birlikte çalışmasını denetle.

Mac ve tarayıcı sonuçlarını ayrı yazalım. Her adımda kısa TS kullanımını, mevcut kanıtı, eksik kısmı ve en küçük doğrulama deneyini gösterelim. Karşılaştırma yapılırken Three.js sürümünü ve resmi örnek kaynaklarını kaydedelim. Bu aşamada yeni oyun API’si, kütüphane veya özellik ekleme kararı alınmaz.

[Deniz C](SEA.md), [okyanus C](OCEAN.md), [animasyon C](ANIMATION.md) ve [ses kontrolü B](SOUND.md) ileride görüşülebilir. UE5 ve M1 doğrulamaları ertelenmiş durumda.
