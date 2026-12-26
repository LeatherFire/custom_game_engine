# Luma Editor · İlk sahne paneli

Güncel editör için [UI04 çalışma alanına](workspace/README.md) bakın.

14 Aralık 2026 · UI01 · Apple M3 Pro · Metal · Quality

[Editörü açma ve tuşlar](../GUIDE.tr.md#luma-editor) · [Orman](editor-forest.png) · [Kare süreleri](editor-frames.tsv) · [Kütüphane seçimi](../roadmap/UI.md)

![Luma Editor, küp ve küre sahnesi](editor.png)

## Panelin maliyeti

Oyuncunun sahne alanı ile editörün sahne alanı her deneyde **1920 × 1080**. Panel açıkken sağa 512 × 1080 fiziksel piksel eklendi. Toplam 2432 × 1080. Bu karşılaştırmada 3B çözünürlüğü sabit tuttuk. Canlı uygulamada U ile panel gizlenirse boşalan alan 3B görünüme katılır ve çizilen piksel sayısı artar.

| Sahne | Sürüm | Ortalama kare | p95 | FPS |
|---|---|---:|---:|---:|
| Küp ve küre | Oyun paketi | 10,79 ms | 15,67 ms | 92,67 |
| Küp ve küre | Editör, panel çizilmeden | 9,93 ms | 11,94 ms | 100,73 |
| Küp ve küre | Editör, panel açık | 10,52 ms | 14,20 ms | 95,06 |
| Orman | Oyun paketi | 20,08 ms | 23,83 ms | 49,81 |
| Orman | Editör, panel çizilmeden | 19,91 ms | 23,89 ms | 50,21 |
| Orman | Editör, panel açık | 19,93 ms | 23,05 ms | 50,18 |

İki turda aynı editör ikilisi içinde panel açılınca ortalama fark küp ve kürede +0,59 ms, ormanda +0,014 ms oldu. Ormandaki fark turdan tura değişimden küçük. İlk küp ve küre oynatıcı turu diğerinden yavaştı (11,59 ve 9,99 ms). Bu veriden editörün oyundan hızlı olduğu sonucu çıkarılamaz. **Ormanda 60 FPS hedefine ulaşılmadı.**

Her sahnede sırasıyla oyun, panelsiz editör, açık panel ve bunların tersi çalıştı. Her tur ayrı süreçte 32 ısınma karesinden sonra 180 karelik sabit adımlı kamera hareketini ölçtü. Tabloda satır başına 360 kare var. CPU her kare sonunda GPU’yu bekledi. Pencere sunumu, ilk yükleme ve profil sayaçları bu sürelere dahil değil. FPS toplam kare sayısının toplam süreye bölümü. p95 üst sıraya yuvarlandı. Adaptör bağlıydı, pil yaklaşık %64’tü. Arka plan yükü sabitlenmedi.

## Ayrı panel ölçümü

| Sahne | CPU ortalama | CPU p95 | GPU ortalama | GPU p95 |
|---|---:|---:|---:|---:|
| Küp ve küre | 0,1977 ms | 0,4771 ms | 0,0350 ms | 0,0409 ms |
| Orman | 0,1828 ms | 0,4203 ms | 0,0373 ms | 0,0630 ms |

Her satır fazladan bir 180 karelik tur. Her iki bileşen de ortalama 0,5 ms hedefinin altında kaldı. [Sayaçlar](../src/editor/timing.rs) için 3B işin bitmesi beklenir. Metal’de önceki geçişin işini de içerebilen zaman aralığını bu şekilde ayırıyoruz. CPU süresi, panelin hazırlanmasından komutların kuyruğa verilmesine kadardır. GPU süresi yalnızca panel çizim geçişini kapsar. Bu sayılar üstteki farkla toplanmaz. Ek beklemeler canlı çizimde çalışmaz. Ölçüm sırasında panel gösterildi, etkileşimli liste kaydırması ve sahne değiştirme bu örneklere dahil edilmedi.

## Doğrulama ve sınırlar

- [Görüntü testi](../tests/editor.rs) küp ve kürede 32. karede paneli açıp kapatarak soldaki 2.073.600 pikselin tüm RGBA kanallarını karşılaştırdı. İlk çalıştırmada fark sıfırdı. Paketlerden alınan ayrı bir tekrarda panelsiz ve panelli editör arasında 4, oyun ve panelli editör arasında 1 pikselde en çok 1/255 fark ölçüldü. Bu test diğer sahnelerin her pikselinin aynı kalacağını garanti etmez.
- Paketlenmiş uygulamada Retina penceresi açıldı. Listeyi kaydırınca kamera sabit kaldı. Fareyle ormana geçildi. U paneli kapatıp açtı. [Girdi testleri](../src/editor/tests.rs) 1× ve 2× ölçeği, 380 birim yüksekliği, geçiş düğmelerini, üç anahtarı, kamera komutunu ve Tab ile Enter kullanımını deniyor. Kamera başlangıç pozu [ayrıca sınanıyor](../src/scene.rs). VoiceOver entegrasyonu henüz yok.
- Ayrı çalışma kopyasında panel açıkken TypeScript dosyası değişti. İzleyici paketi yeniden oluşturdu ve çalışan JavaScriptCore oturumu yeni paketi yükledi. Finder paketi kendi oyun kodunu taşır. Kaynak geliştirmede `npm run editor` kullanın.
- `npm run test:platform` dört sahnede 148 eşlenmiş [Metal ve WebGPU karesi](editor-platform.tsv) üretti. Oyuncu sürümünde ortalama mutlak RGB farkı sahneye göre 255 üzerinden 0,0175–0,0756 arasında değişti. Hareket ve ince kenarlarda yerel farklar sürüyor.
- İlk orman yüklemesinde bir duraklama gözlendi. Görsellerin altındaki canlı sayaç son 32 karenin hızını gösterir ve açılış maliyetini içerebilir. Uzun süreli hız için tablodaki ısınma sonrası değerlere bakın.
- İki uygulamanın yerel imza doğrulaması geçti. Apple noter onayı yoktur. Bu derlemede çalıştırılabilir dosya boyutları oyuncuda 14.403.184 bayt ve editörde 17.753.088 bayttı. Editör lisansları kendi paketine giriyor. Varsayılan macOS ve WASM bağımlılık ağaçlarında egui yok. Bu sonuçlar M1 ölçümü veya UE5 görsel doğrulaması yerine geçmez.

## Tekrarlama

```sh
npm run app
npm run editor:app
cargo test --release --locked --features editor --lib --bin luma-engine
cargo test --release --locked --features editor --test editor -- --ignored --nocapture
editor="output/Luma Editor.app/Contents/MacOS/Luma Editor"
player="output/Luma.app/Contents/MacOS/Luma"
"$editor" --panel --scene nature --capture /tmp/luma-editor-forest.png
for scene in main nature; do
  "$player" --bench-frames --scene "$scene"
  "$editor" --bench-frames --scene "$scene"
  "$editor" --bench-frames --scene "$scene" --panel
  "$editor" --bench-frames --scene "$scene" --panel
  "$editor" --bench-frames --scene "$scene"
  "$player" --bench-frames --scene "$scene"
  "$editor" --bench-frames --scene "$scene" --panel --profile
done
```
