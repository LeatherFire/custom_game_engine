# İki Oda

Gün ışığındaki Bahçe Salonu ile lambalarla aydınlatılan Plak Odası arasında geç. **Yakın plan** aynı mekânda sehpayı veya pikabı gösterir. Plak Odası’nda **Işıkları kapat** yüzeyden yayılan ışık ile lambanın nesnelere etkisini ayırır. **Esc** düğmeleri gizler. Görünüme tıklayarak geri getir. Fareyle sürükleyerek etrafa bak. **İlk bakış** odayı açtığın açıya geri döner. **Güneşi kıs** güneşi özgün şiddetinin %17’sine getirir. Pozlama geçişi birkaç saniye sürebilir.

- `node luma.mjs run` ile Mac’te, `node luma.mjs run --platform web` ile WebGPU’da dene.
- `node luma.mjs diagnose --platform both --steps 32` iki hedefte ilk açılışı denetler.
- `node luma.mjs package` Mac uygulamasını ve statik web dağıtımını hazırlar.

Plak Odası’nda 18 ışık kaynağının altısı gölge üretiyor. `src/rooms.ts` içinde `shadow: true` alanını kaldırırsan ışık yanmaya devam eder. Bir spot bir, bir nokta ışığı altı yüz kullanır. Ortak atlasta 16 yüz vardır. Bir gölge sığmazsa tanı raporunda `LOCAL_SHADOW_LIMIT` ve ışığın kimliğini bulabilirsin.

`src/rooms.ts` sahneleri, ışıkları, metre cinsinden konumları ve dört kamera açısını içerir. İlk odadaki `moss-chair` satırının son sayısı koltuğun ölçeğidir. `src/main.ts` geçişte eski nesneleri ve ışıkları kaldırır. Malzeme haritaları GLB dosyaları arasında paylaşılır. Bir parçayı başka projeye taşırken bağlı `maps/` dosyalarını ve lisans kaydını koru.

Editörde kaydettiğin değişiklikler bu bağımsız kopyaya otomatik uygulanmaz. Bu örneğin pikabı sessiz bir 3B nesnedir.
