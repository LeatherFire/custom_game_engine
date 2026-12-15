# Turna · N01

[Turna](crane.glb) Luma için hazırlanan özgün bir kinetik heykel. [Üretici](../../scripts/crane.mjs) gövdeyi, katmanlı tüyleri, iskeleti ve hareketleri matematiksel olarak oluşturur. Dış model, doku veya hareket kaydı kullanılmadı. Üretim ve denetimde [depodaki](../../package.json) MIT lisanslı Three.js geliştirme bağımlılığı kullanılır. GLB dosyası tek başına açılır.

Gövde merkezi yerel orijinde. +Y yukarı, +Z gaga yönü, X kanat ekseni. Başlangıç pozunda kanat açıklığı 3,99 m ve gagadan ayak parmaklarına uzunluk 3,03 m. Fildişi ve sedef tüyler, mavi siyah uçlar, yaldız ve kızıl başlık için beş opak PBR malzemesi var.

Tek bir ağ düğümünün dönüşümü birim matris. Beş indeksli üçgen grubu toplam 23.912 köşe ve 46.832 üçgen içeriyor. Tek iskelet 14 eklemden oluşuyor. Her köşede dört ağırlık alanından bir veya ikisi etkili. Kanatlarda omuz, dirsek, bilek ve uçlar farklı zamanlarda hareket eder. Her iki klipte de gövdenin dikey hareketi ve eklemlerin dönüşleri 49 anahtarla kaydedilir. Tüm kanallar `LINEAR` kullanır.

| Klip | Süre | X (m) | Y (m) | Z (m) |
|---|---:|---:|---:|---:|
| Flight · kanat çırpma | 2 sn | −1,959 … 1,952 | −0,509 … 1,330 | −1,557 … 1,478 |
| Glide · süzülme | 4 sn | −1,965 … 1,962 | −0,213 … 0,604 | −1,553 … 1,478 |

Tablo klip başına 97 örnekten elde edilen yaklaşık yerel sınırları gösterir. Kadrajdan çıkarma hesabı için ara zamanları da kapsayan güvenli pay gerekir.

## Yeniden üretme ve doğrulama

Depo kökünde `node scripts/crane.mjs` ile GLB dosyasını yenile. `node scripts/crane.mjs --check` hiçbir dosya yazmadan aynı baytları ürettiğini doğrular ve GLB'yi Three.js GLTFLoader ile açar. Denetim, başlangıç pozundaki köşe konumlarını, birim normalleri, ağırlık alanlarını, klip sürelerini ve döngünün iki ucundaki anahtarlarla eklem matrislerini karşılaştırır. Her anahtarın ve iki anahtar arasındaki orta anın sınırlarını hesaba katar. Bu ölçümler model düzeyindedir. Luma'nın Metal ve WebGPU çıktıları ayrıca doğrulanır.
