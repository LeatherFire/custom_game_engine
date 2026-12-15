# S01 · Turna Göleti’nde konuma bağlı ses

**15 Aralık 2026 · Kullanıcı B, Kira + CPAL ve tek `scene.sound()` çağrısını onayladı.** [Örnek oyun](../game/flight.ts) · [Sesli uçuş](../output/sound/flight.mp4) · [Ölçümler](../output/sound/README.md)

İki turna farklı hızlarda kanat çırpar. Öndeki süzülmeye geçerken arka turnanın ritmi ile su ve rüzgâr devam eder. Kıyıdan dinlerken kuşun yaklaşmasını, kameranın önünden geçmesini ve uzaklaşmasını duyabilmeliyiz.

| Yol | Ne duyarız? | Sınır |
|---|---|---|
| A · Stereo | Ortam ve efektler, elle ayarlanan yön ve ses düzeyi | Hareketi oyun kodu takip eder |
| **B · Konuma bağlı ses** | Hareketli kaynağın sağ ve sol dengesi ile düzeyi kameraya göre değişir. Ortam ayrı çalar. | Bu yöntem tek başına başın arkasını veya yüksekliği ayırt ettirmez |
| C · Çevre akustiği | Duvar ve kayaların sesi boğması, yankı ve kapalı mekânlar | Ayrı bir tasarım ve ses işleme bütçesi gerekir |

## Altyapı kararı

| Seçenek | Ne kazanırız? | Ne üstleniriz? |
|---|---|---|
| **[Kira](https://docs.rs/kira/0.12.6/kira/) + [CPAL](https://github.com/RustAudio/cpal)** | Kira’nın ses karıştırıcısı, döngüler, oynatım hızı ve yumuşak ayarlar iki hedefte ortak. CPAL, Mac’te CoreAudio ve tarayıcıda Web Audio çıkışını sağlar. | Tarayıcıda ilk girişten sonra aygıtı açmak ve yük altında tamponları kontrol etmek gerekir. |
| Mac’te Kira, web’de doğrudan [Web Audio](https://developer.mozilla.org/en-US/docs/Web/API/AudioBufferSourceNode) | Tarayıcı zamanlamasına ve [kulaklık filtrelerine](https://developer.mozilla.org/en-US/docs/Web/API/PannerNode/panningModel) doğrudan ulaşırız. | İki ayrı oynatıcıda karışımları ve kesintileri eşlemek gerekir. |
| [Rodio](https://docs.rs/rodio/latest/rodio/source/struct.Spatial.html) | Hareketli bir kaynağı iki kulağa uzaklığına göre duyurabilir. | Animasyonla senkronizasyonu ve yumuşak ayar değişimlerini oyun tarafında daha fazla yönetiriz. |
| Doğrudan CPAL üzerinde kendi karıştırıcımız | Örnek işlemede tam denetim | Tamponlar, ses hızını dönüştürme, döngüler ve eşzamanlı çalma için daha fazla uygulama ve test gerekir. |

Kira’nın [mekânsal kanalları](https://docs.rs/kira/0.12.6/kira/track/struct.SpatialTrackBuilder.html) kullanılabilirdi. S01’de mevcut Luma kamera ve nesne konumlarını kullanarak yön ve mesafeyi hesapladık. Böylece 100 km’de önce hassas konum farkını alabiliyor, aynı kazanca klip ağırlığını katabiliyoruz. Kira sesleri karıştırıyor ve ayarları yumuşatıyor. Kendi kısa PCM16 okuyucumuz kullanılıyor. İlk aşamada başka kod çözücüler açılmadı.

[Kira 0.12.6](https://docs.rs/crate/kira/0.12.6/source/Cargo.toml) için Apache-2.0 seçildi. [CPAL 0.18.2](https://docs.rs/crate/cpal/0.18.2/source/Cargo.toml) Apache-2.0 lisanslı. [Bağımlılık bildirimleri](../licenses/audio/THIRD-PARTY.txt) iki Mac paketinde ve web dağıtımında bulunur. Sesler [Luma için üretildi](../assets/audio/README.md).

## Oyun arayüzü

Tek çağrı seçildi. Ortam ve nesne için ayrı `scene.sound()` ile `bird.sound()` yöntemleri eklemek ikinci seçenekti.

```ts
scene.sound('water.wav', { loop: true })
scene.sound('wind.wav', { loop: true })
scene.sound('wings.wav', { follow: bird, clip: 'Flight' })
```

Oyun bu bağlantıları oluştururken bir kez bildirir. [N02](ANIMATION.md) geçişi sırasında `bird.play('Glide')` sesin de azalması için yeterlidir. 2 saniyelik kanat kaydı Flight döngüsüne uyar. Bu aşamada klip için hazırlanan kaydın uzunluğu ve vuruş anı ses tasarımcısına aittir. Herhangi bir WAV’dan otomatik vuruş çıkarılmaz.

## S02 · Ses ve yaşam döngüsü

S01 temel duraklatmayı, tek seferlik oynatmayı ve sahne değişimini sınar. Sonraki karar için iki yol var.

- **A · Önerim.** Önce aynı sahneyi peş peşe yükleyelim. Ses dosyası geç geldiğinde, oyun kodu hatalı kaydedildiğinde, ses çıkışı değiştiğinde ve sekme uzun süre gizlendiğinde çift oynatma, takılma ve kaynak birikimini ölçelim. İhtiyaç çıkarsa yaşam döngüsünü düzeltelim. Mevcut oyun çağrısı korunsun.
- **B · Kontrolleri de ekle.** Aynı sınamalara oyun içinden tek ses durdurma, kısma ve yeniden başlatma ekleyelim. Genişleyen TS API’si önce ayrıca seçilmeli.

C çevre akustiği, kulaklıkta başa göre yön filtreleri, uzun müzik akışı ve klip içi olaylar ayrı konular. Uygulama kararı alınmadı.
