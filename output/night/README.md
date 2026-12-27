# 16 · Gece Vardiyası

[Film · 48 saniye](night.mp4) · [Dört açı, iki hedef](index.html) · [Kontroller](../../scripts/night/PLAY.md) · [Model ve ışık üretimi](../../scripts/night/README.md) · [Kaynaklar](../../assets/night/LICENSE.md)

**[Proje Merkezi → Hazır sahneler → Gece Vardiyası 16](editor-tr.png)**. [İngilizce listede](editor-en.png) **Night Shift 16** ilk karttır. Kartı seçtiğinde oda düzenleme modunda açılır. [Sahne ağacında](check/night-tr.png) bir nesne veya ışık seç. Ayrıntılardan değerlerini değiştir, **⌘Z** ile geri al, **⌘S** ile editör kaydını sakla.

```sh
npm run editor -- --scene night
```

**⌘↩** ile odanın önizlemesine geç. **WASD** ile yürü, sürükleyerek bak. Pencere önünde oturup trafiği seyredebilir, telsizi dinleyebilir, fanı durdurabilir, ekranları beklemeye alabilir veya zırhı kaidesinde çevirebilirsin. Turun ortasında yürümeye başlarsan kontrol sana geçer. [Bağımsız örnek](../../scripts/night/README.md) isteğe bağlıdır.

**İnceleme sürümü.** [Film kaydı](film.json) Luma’nın Metal çıktısıdır. 48 saniyede 2.880 ayrı kare, 3840 × 2160 ve 48 kHz stereo ses. Depodaki 1920 × 1080 kopya saniyede 30 kare içerir. Ayak ucundaki örtü sandığın kenarıyla kesişiyor. Telsiz yakın planının sonunda şişe kadrajı kısmen kapatıyor. Bu iki düzeltme ve canlı kare süreleri bir sonraki değerlendirmeye kaldı.

## Aynı odada dört bakış

[Karşılaştırmayı](index.html) yerel dosyadan aç. `1`–`4` açıları, `M` ve `W` Metal ve WebGPU görüntülerini değiştirir. İki görüntüyü üst üste incelemek için **Karşılaştır** seçeneğini kullanıp sınırı sürükle. Dosyalar Git LFS ile gelir. Film çevrimdışı Metal kaydıdır. Görseller uygulamanın 32. karesinden, ayrı ayrı tam çözünürlükte alınmıştır.

| Giriş · `night` | Yatak yanı · `night-desk` |
|---|---|
| [![Girişten yuvarlak pencere, yatak ve konsol](check/metal-1.png)](check/metal-1.png) | [![Yatağın yanından konsol ve zırh](check/metal-2.png)](check/metal-2.png) |
| [WebGPU](check/web-1.png) | [WebGPU](check/web-2.png) |
| **Pencere · `night-window`** | **Üstten · `night-plan`** |
| [![Mavi kent ve pencerenin önündeki koltuk](check/metal-3.png)](check/metal-3.png) | [![Yukarıdan odanın ve koridorun yerleşimi](check/metal-4.png)](check/metal-4.png) |
| [WebGPU](check/web-3.png) | [WebGPU](check/web-4.png) |

## Netleme ve sabit ışık deneyi

[İkinci oyun](../../scripts/night/lens.mjs) oda varlıklarını kullanmaz. 15 durum için [30 kare ve ölçüm](optics/results.json) vardır. Her kare 768 × 512 piksel ve 32 oyun adımıdır. Ön ve arka plandaki iki sabit bölgede yatay komşu RGB kanal farklarının karelerinin ortalamasının karekökünü ölçtük. Yüksek değer daha keskin kenarı gösterir.

| Metal | WebGPU | Arka plan, Metal / WebGPU | Ön plan, Metal |
|---|---|---:|---:|
| [0,75 m · f/1,5](optics/metal-near.png) | [Ön](optics/web-near.png) | 6,185 / 6,186 | 8,512 |
| [0,75 m · f/16](optics/metal-stopped.png) | [Kısık diyafram](optics/web-stopped.png) | 12,355 / 12,358 | 7,423 |
| [2,60 m · f/1,5](optics/metal-far.png) | [Arka](optics/web-far.png) | 15,121 / 15,131 | 3,748 |
| [Netlik geçişi sonu](optics/metal-pull.png) | [Geçiş](optics/web-pull.png) | 15,121 / 15,131 | 3,748 |

- Aynı ağın iki örneği yer değiştirince kayıtlı ışık [sol konumda kaldı](optics/metal-moved.png). [100 km](optics/web-distant.png) ve ilk konuma dönüşte aynı davranış izlendi. Kayıtlı aydınlatma modelin konumu, yönü ve ölçeği uyuşunca kullanılır. Taşınan eşyanın diğer yüzeylere bıraktığı gölge ve renk yeniden hesaplanmalıdır.
- [Alfa bölenli](optics/metal-hdr.png) ve [sabit ölçekli](optics/metal-linear.png) ışık haritası eşit enerjiyle aynı renk ortalamalarını verdi. Pozlama telafisi +1 EV olduğunda sağdaki gri işaretin Metal yeşil kanalı 146,26’dan 177,29’a çıktı. Standart kameraya dönüş, ilk görünümü ve yörüngeyi geri getirdi.
- Arka duvardaki 16 renk geçişi [açıkta](optics/web-uncovered.png) ve [eğik cam arkasında](optics/web-window.png) sayıldı. İki hedefte de çizgiler 1–5 piksel kaydı. Bu deney tek cam tabakası ve opak arka planla sınırlı.

## Karanlık yüzeylerde titreşim

Doğal görünümde, parlak bir yansıma tek örneğe düştüğünde TAA, komşuların ve önceki karenin desteklemediği fazlalığı yumuşatır. Herhangi bir sahne adına veya eşyaya bağlı değildir. Standart kamera aynı birikim yolunu korur. Aşağıdaki iki şerit son ışık düzeninde aynı Metal paketini kullanır. Değişen tek dosya `src/screen/temporal.wgsl`. Karşılaştırma tarafında `0fce310` sürümündeki gölgelendirici var.

[Önce](stability/before.png) · [Sonra](stability/after.png) · [Ham ölçüm](stability/results.json)

Her satır 1920 × 1080 giriş kamerasının 33–48. karelerinden birini gösterir. Dört kesit özgün piksel boyutunda yan yanadır. Tepeler, sekiz komşunun her birinden sekiz ton biriminden fazla parlak olan örneklerin toplamıdır. Arka arkaya iki karede aynı pikselin parlaklık farkının kareli ortalamasının karekökü titreşim sütunundadır. Ölçek 0–255, ölçüm çıktı RGB’sinde Rec.709 katsayılarıyla yapıldı.

| Bölge | Önceki tepe sayısı | Sonraki tepe sayısı | Titreşim önce → sonra |
|---|---:|---:|---:|
| Metal sehpa | 878 | 63 | 4,13 → 2,09 |
| Turkuaz duvar | 734 | 0 | 1,75 → 0,66 |
| Zırh | 1.847 | 1.281 | 3,47 → 2,97 |
| Duvardaki çizim | 376 | 309 | 1,17 → 1,02 |

İnce ayrıntılar da tepe üretebilir. Yatay komşu farkının kareli ortalamasının karekökü duvar çiziminde 12,28 → 12,25, zırhta 17,11 → 16,34 oldu. Süzgeç tek piksellik parlak ayrıntıyı da yumuşatabilir. Kamera kesmesinden sonraki ilk kare birikimsizdir. İki şeritten ölçümü yinelemek için `node scripts/night/stability.mjs --pixels` çalıştır.

## Model ve ışık

Duvar, döşeme, tezgâh, yatak ve zırh aynı ölçekte kuruldu. Yuvarlak pencerenin ardında farklı uzaklıklarda üç boyutlu binalar, raylar ve hareketli araçlar bulunuyor. Gövdeler, farlar, yağmur ve camdaki akıntılar zamanla hareket eder. Görüşü değiştirince uzak katmanların kayması da değişir. Cam ekran uzayında kırılır. Ekranın dışındaki ayrıntıların kırılmasını bu yöntem garanti etmez.

Kumaşların son şekli [Blender’da hesaplandı](../../scripts/night/drape.py). Oyun sırasında yatak kumaşı sabit kalır. [Zırh](../../scripts/night/sentinel.mjs) ve işlemeleri parçalı ağlar, kâğıtlar ve ekran çizimleri [özgün baskılar](../../scripts/night/graphics.mjs). [Kaynak listesi](../../assets/night/LICENSE.md) taranmış beş nesneyi ve sekiz malzemeyi ayrı gösteriyor. Kılavuzdaki dört kamera, Blender’daki düzenlenebilir tur ve oyun görüntüsü aynı koordinatları paylaşır. Aşağıdaki veriler Luma’nın yüklediği yüzey ışığını tarif eder.

| Işık haritası | Boyut | Hesap süresi | Süzme öncesi en yüksek kanal | Süzmeden sonra aralığı 4’ü aşan piksel |
|---|---:|---:|---:|---:|
| [Oda kabuğu](../../assets/night/maps/unit-light.png) | 4096² | 1.204,04 sn | 30,85 | 114.178 |
| [Kumaş ve eşyalar](../../assets/night/maps/soft-light.png) | 3072² | 1.167,60 sn | 3,63 | 0 |
| [Sabit donanım](../../assets/night/maps/fixtures-light.png) | 3072² | 1.077,42 sn | 16,71 | 917 |
| [Taranmış nesneler](../../assets/night/maps/props-light.png) | 1536² | 225,88 sn | 3,03 | 0 |

[Üretim günlüğü](bake.txt) · [Girdiler, UV adaları ve dosya özetleri](../../scripts/night/receipt.json) · [Işık düzeni](../../scripts/night/practicals.json)

Blender 5.2.2 LTS, dört CPU iş parçacığı ve texel başına 192 örnek kullanıldı. Doğrudan ve seken yayınık ışık birlikte hesaplandı. İlk hesaplamanın doğrusal değerleri saklandı. Bunları OIDN 2.5.1 RTLightmap ile süzüp PNG’ye kodladık. Sabit aralığa sığmayan 115.095 pikseli kırpmak yerine alfa kanalıyla ölçekledik. Bu piksellerde saklama hatasının pikseldeki en güçlü kanala oranı en fazla %0,485. Bu, sıkıştırma ölçümüdür. Fiziksel doğruluk ya da başka bir motorla eşleşme ölçümü vermez.

Pencerenin dışındaki yönlü ışık çerçevenin içinden geçer ve yerdeki gölgeler oyun sırasında hesaplanır. Anahtarlar doğrudan ışığı ve görünen yüzeyi değiştirir. Sabit haritanın içine alınan ışığın yansıdığı bütün yüzeyler çalışma sırasında tekrar hesaplanmaz. Canlı saat, havalandırma, ışıklı kapı, telsiz, ekranlar ve zırh oyun saatini kullanır.

## Oyun ve editör

[Mac uygulama kaydı](mac.tsv) · [Paket ve MCP denetimi](project/test.json) · [Seçimlerin sırası](check/hits.tsv) · [Kamera konumları](check/results.json)

| [Türkçe kılavuz](project/guide.png) | [English controls](project/english.png) |
|---|---|
| [![Türkçe kılavuz ve dört bakış](project/guide.png)](project/guide.png) | [![The same guide in English](project/english.png)](project/english.png) |
| [Konsol beklemede](project/standby.png) · [Gece aydınlatması](project/night.png) · [Geçiş kartı](project/pass.png) | [Tur](project/tour.png) · [Yürüyüşe dönüş](project/free.png) · [Arayüzü gizle](project/hidden.png) · [Geri çağır](project/controls.png) |

- **İki hedefte seçim.** 1.053 oyun güncellemesi, başlangıç dahil 19 kontrol anı. Gerçek kameradan aynı piksele ışın gönderildi. [Metal](../../examples/night_check.rs) ve [WebGPU](../../scripts/night/browser.mjs) aynı nesne, düğüm ve parça adını döndürdü. [Oyun kodu](../../scripts/night/replay.mjs) sonuçları ayrı oynattı. Koltuğa oturma, fanın durması, ışıkların değişmesi, kartın alınması, asansöre girme ve kapalı kapının önünde durma denetlendi. Süreler için aşağıdaki ayrı koşuyu kullandık.
- **Bağımsız oyun.** 54 ana varlık, kaynaklarla birlikte 126 dosya. Yerel imzalı arm64 uygulama M3 Pro üzerinde 24 Metal karesinden sonra başarıyla çıktı. Chrome 159 yerel sunucudaki WebGPU paketini 4,22 sn içinde hazır bildirdi. Tarayıcıda gerçek fare ve klavye olaylarıyla ekranları, lambayı, kartı, turu ve rehberi denedik. Bekleme, sönen lambalar ve izinli kart okuyucu için modeller ilk kez etkileşim sırasında istendi. Açılış süresi tek örnektir. Başka ağları veya ikinci bir bilgisayarı temsil etmez.
- **Tanı.** [Metal](project/metal.png) ve [WebGPU](project/web.png) üzerinde aynı oyunun 32. adımı. Salt okunur MCP üzerinden her iki raporda 56 nesne, 42 yüklenmiş model, 34 ışık, 3 ses, 5 görünür arayüz düğümü ve 0 sorun. Çalışma zamanında ses ve nesne sayıları değişir.
- **Native çalışma alanı.** [Türkçe](check/night-tr.png) ve [İngilizce](check/night-en.png) düzenleme görünümünde zırh seçildi. Gösterim adı, dosya yolu ve kimlik ayrı. Katalogda 32 yeni Metal küçük resmi var. Tek başına gösterilmesi anlamlı olmayan 13 hareketli parça veya durum ve 9 ses için iki dilde ad ve arama eklendi. Paylaşılan bir modelin farklı örnekleri ayrı seçilir.

## Tamamlanan kare süreleri

Apple M3 Pro, macOS 26.6, AC bağlı, pil %80. Chrome 159, WebGPU `metal-3`. Kalite profili, 1920 × 1080, kamera başına ilk 32 kareden sonra art arda 120 tam kare, toplam 960. Ölçüm paneli, GPU zaman damgaları ve MetalFX kare üretimi kapalı. [Metal](check/metal.tsv) çizimden sonra aygıtı, [Chrome](check/web.tsv) `onSubmittedWorkDone` ile komut kuyruğunu bekler. Tarayıcı süresi `requestAnimationFrame` çağrısının içinden başlar. Dikey eşitleme, kareler arası kullanıcı beklemesi ve video kodlama bu ölçümde yoktur.

| Kamera | Metal ortanca / p95, ms | WebGPU ortanca / p95, ms | Ortalama mutlak kanal farkı, 0–255 |
|---|---:|---:|---:|
| Giriş | 47,60 / 100,43 | 47,85 / 97,50 | 0,0705 |
| Konsol | 24,48 / 82,87 | 28,40 / 95,00 | 0,0695 |
| Pencere | 26,66 / 32,41 | 24,70 / 28,40 | 0,0602 |
| Üstten | 48,38 / 105,69 | 45,30 / 98,40 | 0,0593 |

[Ham sayımlar ve görüntü özetleri](check/results.json) · [Modeller, doğrulama notları ve yükleme](check/inventory.json)

Farklar 32. karedeki dört eş için RGB üzerinden hesaplandı. Her eşte 32 birimi aşan piksel oranı dört ondalıkta sıfır. Yük değişkendi. En uzun kare Metal’de 118,84 ms, Chrome’da 222,4 ms. **Bu koşuda 16,67 ms hedefi tutmadı.** Süreler tek bir M3 Pro’ya ait. M1 MacBook, ikinci Mac ve eşlenmiş Unreal karşılaştırması bekliyor.

Girişteki ayrı Metal etkileşim koşusunda kurulum 260 ms, ilk çizim 1.458 ms. 45 GLB dosyasının tamamı yerel model denetiminden ve Khronos doğrulamasından hata veya uyarı almadan geçti. Özel uzantının tanınmaması, dış dosya ve doku boyutları gibi bilgi düzeyindeki mesajlar kayıtlıdır. Girişte yüklenen 42 modelde toplam 558.211 üçgen, 31.852.980 bayt geometri ve 911.684 bayt ikinci UV verisi sayıldı. Aynı ağı kullanan sandıkları veya saat tamburlarını model başına bir kez sayıyoruz. Bu sayılar ekrana düşen üçgen sayısını vermez.
