# Afterlight · Piscine des Ormes

14 Aralık 2026 tarihinde incelediğimiz bu sahnede ışık üç ayrı işi iyi yapıyor. Gölgede kalan çinilerin rengini koruyor, pencerelerle karşı duvar arasındaki mesafeyi hissettiriyor ve zeminin nerede ıslak olduğunu gösteriyor.

## Aynı açıdan ne gördük?

[Havuz salonunda](https://afterlight-piscine-des-ormes.openai.chatgpt.site/) yürüdük ve kamerayı havuz kenarında sabitledik. Chrome’da sahne Three.js r185 ve WebGL 2.0 ile çalışıyordu. Kamera panelinde 1440 × 900 çözünürlük, 16 bit sahne, SDR ton eşleme ve vücut kamerası efekti görünüyordu. Pozlamayı 0 EV’de tutup üç ayarı sırayla kapattık.

| Kapatılan ayar | Görüntüdeki değişim |
| --- | --- |
| Dolaylı ışık (*Bounced light*) | Havuzun yeşil çinileri karardı. Karşı duvardaki resim ve tavan kirişleri gölgede neredeyse kayboldu. |
| Işık huzmeleri (*Light shafts*) | Pencerelerden içeri uzanan ışık çizgileri kayboldu. Uzaktaki duvar keskinleşti, salonun derinlik hissi azaldı. |
| Yansımalar (*Reflections*) | Havuz tabanındaki su birikintisinden pencere görüntüsü silindi. Ön plandaki pürüzlü zeminde güneş parıltısı hâlâ görünüyordu. |

## Nasıl yapmış olabilirler?

[Işık verilerinde](https://afterlight-piscine-des-ormes.openai.chatgpt.site/light/charts.json) 4096 × 1140 boyutu, 768 örnek ve 5 ışık sekmesi kayıtlı. Tarayıcı [yüzey aydınlatması](https://afterlight-piscine-des-ormes.openai.chatgpt.site/light/irradiance.webp), [parlama](https://afterlight-piscine-des-ormes.openai.chatgpt.site/light/specular.webp) ve [hacim verisi](https://afterlight-piscine-des-ormes.openai.chatgpt.site/light/volume.bin.gz) dosyalarını yükledi. [Yüzey listesinde](https://afterlight-piscine-des-ormes.openai.chatgpt.site/surfaces.json) 30 pakette 290 kayıt bulunuyor. Kayıt listesi, tek bir ziyaret sırasında hangilerinin indirildiğini göstermiyor.

Sabit bir oda için pahalı bir ışık hesabı bir kez yapılabilir. Canlı sahne, kamera hareket ettikçe bu verileri yeni açıdan okur. Işığı veya binayı değiştirdiğinizde hazır veriler geçerliliğini kaybedebilir.

Bu veriler, salonun aydınlatmasının bir bölümünü önceden hesaplayıp gezinirken kullandıklarına işaret ediyor. 768 örnek ve 5 sekme değerleri tarayıcının her karede yaptığı işi göstermiyor. [Uygulamadaki](https://afterlight-piscine-des-ormes.openai.chatgpt.site/assets/index-PzsUV5HZ.js) `hasBakedField`, `wetPatch`, `waterReflectVP` ve `waterRefractVP` adları da ıslak bölgeleri ayrıca ele aldıklarını, su için düzlemsel yansıma ve ışık kırılması kullandıklarını düşündürüyor.

## Luma’da nasıl sınarız?

Mimari sahnelerde karşılaştırma yaparken kamera ve pozlama aynı kalmalı. Gölgedeki taşın rengi seçiliyor mu? Huzmeler uzaktaki ayrıntıları tamamen örtüyor mu? Kamera hareket ettiğinde parlak yüzeydeki pencere yansıması yerinde kalıyor mu?

[Cam atölyesinde](../game/atelier.ts) bu fikirlerden ikisini denedik. Parlak pencerenin yansımasıyla çini deseninin camdan geçen görüntüsünü ayrı hesaplıyoruz. Atölyenin modelini ve yüzey dokularını bu proje için ürettik. Afterlight’tan görsel, geometri veya kod alınmadı.

Su aşamasında ıslak zemin ve birikintileri, durgun gölet ve gölleri, nehir akışını, deniz ve okyanus dalgalarını ayrı ayrı çalışacağız. Su altı görünümü ve kıyı köpüğü için de ayrı denemeler planlıyoruz. Bunlar ileride yapılacak çalışmalar. Luma’nın gerçek zamanlı dolaylı ışık yöntemini değiştirme kararı almadık.
