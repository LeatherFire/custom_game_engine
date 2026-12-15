# Luma · Açık okyanus

**15 Aralık 2026 · [W05](index.html#W05) · B onaylandı ve uygulandı**

**A** ile [Açık Okyanus](../game/ocean.ts) açılır. [13 saniyelik kayıt](../output/ocean/ocean.mp4) · [Ölçüm ve sınırlar](../output/ocean/README.md) · [Mimari](../ARCHITECTURE.md#açık-okyanus)

**B seçildi.** Kamerayı su hizasından yükselttiğimizde uzun dalgalar ufka doğru devam etsin. Rüzgârla oluşan küçük dalgalar büyüklerin üzerinden farklı açılarla geçsin. Güneşin su üzerindeki izi hareketli kalsın, uzakta pikseller tek tek yanıp sönmesin.

| Seçenek | Görüntüdeki fark | Maliyet ve temel risk |
| --- | --- | --- |
| A · Mevcut dalgaları genişlet | [Koyun dört dalgasına](../src/shaders/swell.wgsl) farklı yön ve boylarda dalgalar ekleriz. Kıyıdan iyi görünebilir. Yüksekten bakınca düzenli sıralar seçilebilir. | Küçük bir dalga kümesiyle en hafif başlangıç. Her ek dalga hesap gerektirir. [Gerstner dalgaları](https://developer.nvidia.com/gpugems/gpugems/part-i-natural-effects/chapter-1-effective-water-simulation-physical-models) bu yaklaşımın bir örneği. |
| **B · Çok ölçekli okyanus** | Uzun dalgaları ve rüzgârın ürettiği daha kısa dalgaları GPU’da birlikte üretiriz. Tepeler düzensiz aralıklarla köpürür. Açıkta ve yüksek kamerada çeşitlilik artar. | [Farklı boyutlardaki dalga alanlarını FFT ile birleştirmek](https://people.computing.clemson.edu/~jtessen/reports/papers_files/Os2022_tessendorf_reinhardt_gao.pdf) tekrarları azaltabilir. Ek GPU belleği ve hesap gerekir. Tekrarı hareket hâlinde kontrol ederiz. |
| C · B ve yerel etkileşim | Açık denizde büyük kayalar, adalar veya hareketli engeller dalgaların yönünü ve şiddetini yerel olarak etkiler. Fark en çok bu nesnelerin çevresinde görülür. | [Bölgesel dalga hesabını](https://visualcomputing.ist.ac.at/publications/2018/WSW/) açık suyla birleştirmek ek veri ve test gerektirir. Boş ufukta B’ye göre az görsel kazanç bekliyorum. |

## B ile kıyıdan ufka

1. **Kıyı.** [Ege Koyu’ndaki](../output/sea/open.png) 48 × 30 m akış hesabını, kayaları ve ıslak kumu koruruz. Aynı uzun dalganın yüksekliğini ve geliş yönünü aynı zamanda [kıyı sınırına](../src/shaders/surf.wgsl) veririz. İlk aşamada akış açık sudan kıyıya bilgi taşır. Kıyıdaki her çarpışma okyanusa geri yayılmaz.
2. **Ufuk.** W04 sürümünde dalga yüksekliği sahne merkezinden 68 m sonra azalıp 255 m’de sıfırlanıyordu. Yakın ağı kamerayla taşırken dalgaların konumunu dünyaya bağlarız. [Ana kameranın 500 m sınırına](../ARCHITECTURE.md#derinlik-hassasiyeti-ve-kamera-hareketi) gelmeden suyu uzak ufuk görünümüne yumuşakça geçiririz. Diğer sahnelerin kamera ayarı korunur.
3. **Işık ve köpük.** Bir pikselden küçük dalgaların etkisini [yansımanın genişliğine](https://onlinelibrary.wiley.com/doi/full/10.1111/j.1467-8659.2009.01618.x) taşırız. [Sıkışan tepelerde köpük](https://liris.cnrs.fr/Documents/Liris-5812.pdf) üretir, uzakta kapladığı alanı süzeriz. Rüzgâr durduğunda kısa dalgalar yatışır, uzunlar sürer.
4. **Genişletme.** Dalga üretimini yüzey çiziminden ayrı tutarız. Böylece C seçilirse yerel etkileri aynı yüzeye aktarabiliriz. [W04’teki C](SEA.md) kıyıda kendi üzerine kıvrılan dalgadır ve ayrı bir karardır.

## Uygulama ve doğrulama

[Crest’in MIT lisanslı FFT kodu](https://github.com/wave-harmonic/crest/blob/master/crest/Assets/Crest/Crest/Scripts/Shapes/FFT/FFTCompute.cs) Unity’ye bağlı. Luma’nın Rust ve wgpu çizicisini, kıyı hesabını ve su malzemesini genişlettik. [Dalga üretimini](../src/renderer/ocean.rs), [GPU dönüşümünü](../src/shaders/fft.wgsl) ve [bazalt kemeri](../scripts/ocean-land.mjs) bu proje için yazdık. Dış kod veya yeni ana kütüphane eklenmedi. TypeScript oyun API’si korundu.

- [Dalga hesabı](../output/ocean/fft.txt) doğrudan toplamla karşılaştırıldı. [Kıyıdaki 10.422 örnekte](../output/ocean/solver.txt) en büyük giriş yüksekliği farkı 0,0521 mm çıktı. Koyun kum ve kaya testleri geçti.
- [37 okyanus](../output/ocean/parity.tsv) ve [37 koy](../output/ocean/cove-parity.tsv) kare çifti Metal ve WebGPU üzerinde karşılaştırıldı. [Yanal kamera hareketi](../output/ocean/glints.tsv) uzak yüzeyde iki şeritte test edildi.
- [M3 Pro 1080p Quality kamera turu](../output/ocean/tour.tsv) açık okyanusta 124,3 FPS, Ege Koyu’nda 45,0 FPS verdi. Koyun önceki sürümü aynı turda 46,1 FPS verdi. M1 ve UE5 doğrulamaları ertelendi.

## W06 · Su sahnelerinin bütçesi

**Öneri, onay bekliyor.** Göl, nehir, koy ve okyanusu tek bir sürümde aynı çözünürlük ve kamera kurallarıyla karşılaştıralım. Önce her sahnede Metal ve WebGPU için aynı rotayı, su açık ve kapalı görüntüleri, ortalama süreyi ve p95’i kaydedelim. Sonra kara, yansıma, su yüzeyi ve dalga hesabı maliyetlerini ayırıp en yüksek maliyetli bölümü belirleyelim. Ölçüm aşamasında çözünürlük veya görüntü ayrıntısı değişmesin. C seçenekleri, ana kütüphane veya mimari değişikliği bu ölçümün kapsamında yok.
