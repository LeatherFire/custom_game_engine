# S01 · İlk ses sahnesi

**Karar bekliyor.** Önerim B. Turna Göleti’nde gözlerimizi kapattığımızda öndeki kuşun hangi taraftan geçtiğini ve uzaklaştığını duyabilmeliyiz. Kanat çırpmadan süzülmeye geçince vuruş sesi de kesilmeli. Su ve rüzgâr devam etmeli.

| Yol | Ne duyarız? | Sınır |
|---|---|---|
| A · Stereo | Ortam ve efektler, elle ayarlanan yön ve ses düzeyi | Hareketi oyun kodu takip eder |
| **B · Konuma bağlı ses** | Hareketli kaynakların yönü ve uzaklığı kameraya göre değişir. Ortam ayrı çalar. | Duvar arkasından gelen sesin boğuklaşması ve oda yankısı ayrıca çalışılır |
| C · Çevre akustiği | Engeller, yansıyan ses ve kapalı mekânlar da hesaba katılır | Daha fazla sahne verisi ve ses işleme bütçesi gerektirir |

## Karardan sonra

1. Mevcut Rust ve tarayıcı altyapısını genişletmeyi ortak bir ses kütüphanesiyle karşılaştır. Lisansları, gecikmeyi ve donanım gereksinimini incele. Ana kütüphane ve TS arayüzü için koddan önce kullanıcı onayını al.
2. Oyuna ait veya izinli örnek sesler kullan. Metal ve WebGPU oyunlarında aynı kamera rotasıyla sağ ve sol kanalı, mesafeyle azalmayı, duraklatmayı ve sıcak yenilemeyi sına. Kullanıcının ses ve sessiz ayarlarını koru.
3. N02 klip geçişiyle ses arasındaki eşlemeyi sınayalım. Klip içi olay API’si henüz kararlaştırılmadı. Tekrar oynatma ve kaynakların bırakılması S02’de ayrıca doğrulanacak.
