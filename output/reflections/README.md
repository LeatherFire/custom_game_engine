# H06 · Çam Geçidi’nde yerel yansımalar

15 Aralık 2026 · Apple M3 Pro · macOS 26.6 · Chrome 159.0.8154.59 · 1920 × 1080 Quality

[Önce ve sonra, yüzlerin zaman çizelgesi](index.html) · [12 canlı tur](timings.tsv) · [Evreler](phases.tsv) · [Yüzler](faces.tsv) · [Üçgenler](geometry.tsv) · [Kayıtlar](records.json.gz)

**Sabit yüzeyleri yeniden çizmeden aynı altı yönde ışık hesaplayabiliyoruz.** Yürüyüşte yüzey geçişlerinin %42,8’i, kamera turunda %83,8’i yeniden kullanıldı. Yansıma çözünürlüğü yüz başına 512 × 512 kaldı. Kadraj dışı içerik, pürüzlülük filtresi, hareketli karakter, güneş, gölgeler ve ışık açık. Kullanıcı ayarı gerekmiyor.

## Canlı sonuç

Önceki sürüm `95786c9`. Her satır aynı oturumda yapılan üç turun aritmetik ortalamasını gösterir. Yüzdelikler her turda ayrı hesaplandı. [H01’de](../live/README.md) başka bir oturumda kaydedilen rakamlar ve yalnız ekran yansıması açık tanı koşuları bu kıyasa dahil edilmedi.

| Platform | FPS önce → sonra | Ort. ms | p95 ms | p99 ms | FPS farkı |
|---|---:|---:|---:|---:|---:|
| Metal | 39,21 → 41,57 | 25,50 → 24,06 | 33,33 → 30,56 | 33,33 → 33,33 | +%6,0 |
| WebGPU | 38,44 → 40,92 | 26,02 → 24,44 | 33,25 → 33,07 | 33,34 → 33,34 | +%6,5 |

Altı çiftin altısında ortalama kare süresi kısaldı. Metal’de 1,45 ms, Chrome’da 1,58 ms kazandık. 60 FPS için yaklaşık 7,39 ve 7,77 ms daha gerekiyor. Metal’de yalnız bir turda p95 25 ms’ye indi. Yeni sürümde 50 ms üstü aralık görmedik. Eski Metal’de bir adet 58,33 ms aralık vardı. Kısa turlar seyrek takılmaların çözüldüğünü kanıtlamıyor. Özellikle p99 yaklaşık iki kare bütçesinde kalıyor.

[Ölçüm aracı](../../scripts/live/paired.mjs) oyuncuları sırayla çalıştırdı. Metal’e eski, Chrome’a yeni sürümle başlandı. İkinci çiftte sıra tersine çevrildi. Üçüncü çift ilk sırayı tekrarladı. Her turda aynı 13,2 saniyelik [giriş planı](../../scripts/live/route.tsv), oyun paketi ve modeller kullanıldı. Kare süreleri serbest olduğu için fizik ve kamera örnekleri zaman içinde biraz ayrılabilir. Panel, ekran kopyalama ve GPU zaman sorguları kapalı. En az iki saniye ısınmadan sonra [ortak ölçüm penceresinde](../../scripts/live/window.mjs) Metal drawable sunumu ve Chrome sunum geri bildirimi ayrı incelendi. Chrome fiziksel ekran taramasını bağımsız doğrulamıyor.

Adaptör bağlıyken pil canlı karşılaştırma boyunca %67’den %63’e indi. Güç sınırı, sıcaklık ve arka plan yükü sabitlenmedi. Bu iki sürüm arasındaki sonuç Çam Geçidi’ne özgü. Diğer sahneler, M1 veya UE5 hakkında performans çıkarımı yapmıyoruz.

## Yüzeyleri ne zaman yeniliyoruz?

[Uygulama ve sınırlar](../../ARCHITECTURE.md#h06--yüzeyleri-yeniden-kullanma) · [Yüz kayıtları](../../src/renderer/reflection_cache.rs)

| Sabit 1/60 adım | Yüzey isteği | Yeniden çizildi | Korundu | Altı yüzün de korunduğu kare |
|---|---:|---:|---:|---:|
| Yürüyüş, 547 kare | 3.282 | 1.877 | 1.405 | 80 |
| Kamera turu, 265 kare | 1.590 | 258 | 1.332 | 222 |

Bu sayımlar, Metal’de sabit adımla çalışan görüntü testinden gelir. Canlı FPS turlarından ayrıdır. Yürüyüşte 226, kamera turunda 42 karede yansıma merkezi değişti ve altı yüz yeniden çizildi. Eski ve yeni pozun gördüğü yönler ayrı izlenir. Bir yüz birden fazla nedenle yenilenebilir. Anlık ışık bu iki rotada 4.872 yüzün tamamında hesaplandı. Ağaçların dört yükseklik dilimi aynı yan düzlemin dışındaysa ağaç o yönde elenir. Mevcut küp kaydı rüzgâr bükülmesini uygulamıyor. Rüzgâr gölge haritalarında çalışmayı sürdürüyor.

İlk denemede ağaçların indeks aralıklarını da daralttık. Tek kontrollü Metal yürüyüşü 27,62 ms, kamera turu 26,37 ms sürdü. Eski oyuncuda 26,27 ve 26,21 ms, eski sürümün ikinci çalıştırmasında 27,9 ve 26,6 ms civarı gördük. Daraltmayı kaldırdık. Son sürümde gereksiz önceki köşe dönüşümü atlandı ve yüzey yazmaları aydınlatma öncesinde gruplandı. Son kontrollü çekim 24,72 ve 24,38 ms verdi. Bu çekimler GPU’yu bekler. Değişikliklerin tek tek katkısını belirlemek için yeterli değiller. Üstteki hız sonucu yalnız canlı çiftlere dayanıyor.

## Görüntü doğrulaması

Her platformda 547 yürüyüş ve 265 kamera adımı, sabit zaman ve aynı paketlerle oynatıldı. Her birinde 15 yürüyüş ve 13 kamera karesi seçildi. Önceki sürümü ikinci kez çalıştırarak 56 ek kontrol çifti oluşturduk. [Karşılaştırıcı](../../scripts/live/compare-images.mjs) PNG yerine çözülen RGBA değerlerini karşılaştırır. Ortalama hata 0–255 arası RGB kanal birimidir. Son sütun ardışık seçilmiş karelerin değişimi arasındaki ortalama mutlak farktır. Görüntü çiftleri birebir aynı çıkmadı.

| Çift | Ort. hata | En büyük fark | 3 seviyeyi aşan piksel | 10 seviyeyi aşan piksel | Hareket farkı |
|---|---:|---:|---:|---:|---:|
| [Metal yürüyüş](diff/metal-walk-new.tsv) ve [kamera](diff/metal-orbit-new.tsv) | 0,001224 | 19 | 74 | 3 | 0,002408 |
| [Metal tekrar](diff/metal-walk-repeat.tsv) ve [kamera](diff/metal-orbit-repeat.tsv) | 0,000958 | 12 | 60 | 1 | 0,001989 |
| [Chrome yürüyüş](diff/web-walk-new.tsv) ve [kamera](diff/web-orbit-new.tsv) | 0,000662 | 10 | 24 | 0 | 0,001247 |
| [Chrome tekrar](diff/web-walk-repeat.tsv) ve [kamera](diff/web-orbit-repeat.tsv) | 0,000798 | 10 | 14 | 0 | 0,001515 |

Metal’de 10 seviyeyi aşan üç tekil fark, sol üst başlangıçla yürüyüş 284 (1807, 428), 464 (1722, 898) ve kamera 140 (43, 483) konumlarında. [Eski](before.png) ve [yeni](after.png) 284. karede pirinç küre içindeki (818,407) merkezli 88 piksel yarıçaplı dairede 24.313 pikselin 77’si değişti. En büyük kanal farkı 1. Bu karede yalnız −Y ve +Z yüzlerinin geometrisi yenilendi. Karşılaştırmalarda belirgin bir siluet izi, dikiş veya hareket donması saptanmadı. Kontrolü aşan küçük farkların kaynağını tek tek ayıramıyoruz. Seçili örnekler bütün olası kareleri kapsamıyor.

[Kamera arkası panel deneyi](../../examples/reflection_check.rs) paneli +Z yönünden +X’e taşıyıp geri getirir. Her değişimde yalnız bu iki yönün yeniden çizildiğini, altı yönün de ışık aldığını ve kürenin renk yanıtının geri geldiğini [doğruladık](panel.txt).

## Tekrar çalıştırma

`node scripts/live/reflections.mjs --check` arşivden zaman, yüz ve üçgen tablolarını ve çevrimdışı grafik verisini denetler. Yeni koşu için [H01 derleme adımlarını](../live/README.md#yöntem-ve-yeniden-üretim) iki sürümde de kullanın. Aşağıdaki komutlar depo kökünden çalışır. Her sürümün üç dosyasını kendi dizinine alın. Etkin oyunun dosyalarına dokunmadan bu iki dizin karşılaştırılır.

```sh
# Önce eski sürümde base, sonra yeni sürümde new için tekrarlayın.
variant=base
dir=.tools/h06/$variant
mkdir -p "$dir"
cp .tools/h01/luma-live dist/luma.js dist/luma_bg.wasm "$dir/"
cargo build --release --locked --example distance_check
LUMA_REFLECTION_STATS=1 node scripts/walk-motion.mjs "$dir/walk" --preview
LUMA_REFLECTION_STATS=1 node scripts/walk-motion.mjs "$dir/orbit" --preview --orbit
# compare-images.mjs aracını yeni sürümden kullanın. dist hâlâ ilgili sürüm olmalı.
node scripts/live/compare-images.mjs --capture "$dir/walk" "$dir/orbit"

# İki sürüm de hazır olduğunda yeni sürümden çalıştırın.
node scripts/live/paired.mjs .tools/h06/base .tools/h06/new .tools/h06/series
node scripts/live/reflections.mjs .tools/h06 .tools/h06/report
node scripts/live/compare-images.mjs --report metal .tools/h06/base/walk .tools/h06/new/walk
node scripts/live/compare-images.mjs --report web .tools/h06/base/orbit .tools/h06/new/orbit
cargo run --release --locked --example reflection_check
```

Yalnızca boş kayıt dizinleri kullanın. Karşılaştırmayı iki rota ve iki platformun bütün birleşimlerinde tekrarlayın. Kontrol için aynı eski sürümü ayrı dizinde tekrar çekin. `--compare` WebGPU’da tek piksel farkında bile hata döndürür. `--report` bütün farkları raporlayıp değerlendirmeyi açık bırakır.
