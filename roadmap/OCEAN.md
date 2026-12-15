# Luma · Açık okyanus

**15 Aralık 2026 · [W05](index.html#W05) · Seçim bekleniyor**

**Önerim B.** Kamerayı su hizasından yükselttiğimizde uzun dalgalar ufka doğru devam etsin. Rüzgârla oluşan küçük dalgalar büyüklerin üzerinden farklı açılarla geçsin. Güneşin su üzerindeki izi hareketli kalsın, uzakta pikseller tek tek yanıp sönmesin.

| Seçenek | Görüntüdeki fark | Maliyet ve temel risk |
| --- | --- | --- |
| A · Mevcut dalgaları genişlet | [Bugünkü dört dalgaya](../src/shaders/swell.wgsl) farklı yön ve boylarda dalgalar ekleriz. Kıyıdan iyi görünebilir. Yüksekten bakınca düzenli sıralar seçilebilir. | Küçük bir dalga kümesiyle en hafif başlangıç. Her ek dalga hesap gerektirir. [Gerstner dalgaları](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-1-effective-water-simulation-physical-models) bu yaklaşımın bir örneği. |
| **B · Çok ölçekli okyanus** | Uzun dalgaları ve rüzgârın ürettiği daha kısa dalgaları GPU’da birlikte üretiriz. Tepeler düzensiz aralıklarla köpürür. Açıkta ve yüksek kamerada çeşitlilik artar. | [Farklı boyutlardaki dalga alanlarını FFT ile birleştirmek](https://people.computing.clemson.edu/~jtessen/reports/papers_files/Os2022_tessendorf_reinhardt_gao.pdf) tekrarları azaltabilir. Ek GPU belleği ve hesap gerekir. Tekrarı hareket hâlinde kontrol ederiz. |
| C · B ve yerel etkileşim | Açık denizde büyük kayalar, adalar veya hareketli engeller dalgaların yönünü ve şiddetini yerel olarak etkiler. Fark en çok bu nesnelerin çevresinde görülür. | [Bölgesel dalga hesabını](https://visualcomputing.ist.ac.at/publications/2018/WSW/) açık suyla birleştirmek ek veri ve test gerektirir. Boş ufukta B’ye göre az görsel kazanç bekliyorum. |

## B ile kıyıdan ufka

1. **Kıyı.** [Ege Koyu’ndaki](../output/sea/open.png) 48 × 30 m akış hesabını, kayaları ve ıslak kumu koruruz. Aynı uzun dalganın yüksekliğini ve geliş yönünü aynı zamanda [kıyı sınırına](../src/shaders/surf.wgsl) veririz. İlk aşamada akış açık sudan kıyıya bilgi taşır. Kıyıdaki her çarpışma okyanusa geri yayılmaz.
2. **Ufuk.** [Şu an](../src/shaders/sea.wgsl) dalga yüksekliği sahne merkezinden 68 m sonra azalır ve 255 m’de sıfırlanır. Yakın ağı kamerayla taşırken dalgaların konumunu dünyaya bağlarız. [Ana kameranın 500 m sınırına](../ARCHITECTURE.md#derinlik-hassasiyeti-ve-kamera-hareketi) gelmeden suyu uzak ufuk görünümüne yumuşakça geçiririz. Diğer sahnelerin kamera ayarı korunur.
3. **Işık ve köpük.** Bir pikselden küçük dalgaların etkisini [yansımanın genişliğine](https://onlinelibrary.wiley.com/doi/full/10.1111/j.1467-8659.2009.01618.x) taşırız. [Sıkışan tepelerde köpük](https://liris.cnrs.fr/Documents/Liris-5812.pdf) üretir, uzakta kapladığı alanı süzeriz. Rüzgâr durduğunda kısa dalgalar yatışır, uzunlar sürer.
4. **Genişletme.** Dalga üretimini yüzey çiziminden ayrı tutarız. Böylece C seçilirse yerel etkileri aynı yüzeye aktarabiliriz. [W04’teki C](SEA.md) kıyıda kendi üzerine kıvrılan dalgadır ve ayrı bir karardır.

## Uygulama ve doğrulama önerisi

[Crest’in MIT lisanslı FFT kodu](https://github.com/wave-harmonic/crest/blob/master/crest/Assets/Crest/Crest/Scripts/Shapes/FFT/FFTCompute.cs) Unity’ye bağlı. Luma’nın Rust ve wgpu çizicisini, kıyı hesabını ve su malzemesini genişletmeyi, yalnızca eksik açık deniz hesabını WGSL ile yazmayı öneriyorum. Yeni ana kütüphane veya TypeScript API değişikliği öngörmüyorum. Bu değerlendirmede dış kod alınmadı.

- Su hizasında, yüksekten ve güneşe doğru aynı kamera rotasını Metal ve WebGPU’da karşılaştır. Kıyı birleşimini geçen bir dalgayı izle. Kamera dönerken ufukta boşluk, kayan desen, düzenli tekrar, parıltı titreşimi ve köpük izi ara.
- [Koyun akış ve kuruma testini](../output/sea/solver.txt) tekrarla. [W04 ölçümünde](../output/sea/README.md) M3 Pro, 1080p Quality, panel kapalı kamera turu su açıkken 45,1 FPS, kapalıyken 51,4 FPS verdi. Güç ve arka plan yükü sabitlenmedi. W05 henüz ölçülmedi.
- Aynı koyda eski ve yeni sürümün ortalama ve p95 kare süresini karşılaştır. Açık okyanus rotasını ayrıca ölç. Dalga üretimini, yüzey çizimini ve bellek kullanımını ayrı kaydet. M1 ve UE5 doğrulamaları ertelendi.
