# UI06 · Sahne ağacında ad ve ışık filtresi

27 Aralık 2026 · Apple M3 Pro · macOS 26.6 · [Çalışma alanı](../README.md) · [L09 gölge karşılaştırması](../../local-shadows/README.md) · [Kısayollar](../../../roadmap/UI.md#ui06--gelişmiş-native-çalışma-alanı)

[![Altı gölgeli ışık. Lambaderin yanında altı yüz, iki kitaplık spotunun yanında birer yüz var.](casting.png)](casting.png)

1. `npm run editor -- --scene listening` ile Plak Odası’nı aç. Sahne ağacında **#L14** satırını seç. **F2** ya da Ayrıntılar’daki kalemle [Lambader · Koltuk](rename.png) adını yazıp **Enter** ile uygula.
2. Filtreyi açıp **Işık → Gölgeli** seç. Altı satırın ikisi nokta, dördü spot ışığı. **6** ve **1** bu karede kullandıkları gölge yüzü sayısı. Yeşil işaret önceki yüzlerin korunduğunu, mavi işaret en az bir yüzün yenilendiğini gösterir.
3. Dili İngilizceye geçir. [`koltuk point #l14`](search.png) ile verdiğin adı, ışığın türünü ve kimliğini birlikte ara. **⌘S** bu adı editörün sahne kaydına ekler. Boş adla onaylamak özgün etiketi geri getirir. **Esc** değişikliği iptal eder.
4. Aynı sahneye bir nokta ışığı ekle ve **Gölge üret** seç. Atlas doluyken bu ışık gölgesiz aydınlatır. Lambaderin gölgesini kapattığında yeni ışığa altı yüz açılır.

| Yeni ışık için yer yok | Aynı ışık altı yüz aldı |
|---|---|
| [![Waiting listesinde Reading lamp yanında ünlem var](waiting.png)](waiting.png) | [![Liste boşaldı, Ayrıntılar hâlâ #L19’u gösteriyor](admitted.png)](admitted.png) |

## Neyin değiştiğini nasıl sınadık?

[Metal deneyi](../../../src/editor/workspace/tests/outliner.rs) gerçek Plak Odası üzerinde uygulamanın çizdiği paneli ve egui giriş olaylarını kullandı. Deneyde 18 ışık varken altı satır bulundu. On dokuzuncu ışık için ad, konum ve şiddet kodla verildi. Seçimi değiştirmeden #L14’ün gölgesini kapattık. #L19 bekleyenler listesinden çıktı. Ayrıntılar panelinin aynı kimliği tuttuğunu ve motorun altı yüz verdiğini denetledik. Ekran görüntüleri 2560 × 1708 piksel. Bu, fiziksel klavyede yapılan bir ölçüm değildir.

- **Güvenli kayıt** · Aynı sayılı nesne ve ışık ayrı ad aldı. Adlar kayıttan sonra geri geldi. Geri alma, yineleme, silme, eski kaydı açma, kayıp kimlik ve hatalı kaynak denendi. Görünen ad oyun veya [MCP](../../mcp/README.md) verisini değiştirmez. Hiç yazmadan **Enter** ile kapatmak çeviriyi kalıcı yapmaz.
- **Dar düzen** · [Kısa panel deneyi](../../../src/editor/inspect.rs) ilk çalıştırmada 50 punto yükseklikte 12 ışığı buldu, son satırı tıklayamadı. Başlığı iki kez sayan yükseklik düzeltildi. 50, 84 ve 139 puntoda filtreyi kaydırdıktan sonra son ışık seçildi.
- **Model kartları** · [Kırk Metal görünümü](../../../src/editor/previews/models.jpg) için 27 mobilya ve iç mekân parçası, iki boş oda ve 11 eski model kullanıldı. Odalar için görünüm, örnek oyundaki kamera verisinden gelir. Bu seçim önizleme kartıyla sınırlı. [Kart denetimi](../../../scripts/editor-cards.mjs) kaynak GLB, doku ve resim özetlerini de kontrol eder.

## Aynı kamerada kare süresi

Önceki sürüm [Önizleme 3](../../preview-3/README.md) içindeki `66a2583` editörü. Yeni sürümde adlandırma, süzgeçler ve kartlar var. İki çalıştırmada da **Küp ve Küre** sahnesi, 1920 × 1080, Quality, DDGI + SSGI, yerel yansımalar ve SSR kullanıldı. Her hücrede iki sıra ile 2 × 180 kare var. İkinci sırada komutlar ters sırada çalıştı. Süreler milisaniye, CPU ve GPU birlikte.

| Deney | Sürüm | Panel | Ortalama | Ortanca | p95 |
|---|---|---|---:|---:|---:|
| 1 | Önceki | Kapalı | 23,398 | 20,332 | 39,717 |
| 1 | Yeni | Kapalı | 23,316 | 20,644 | 41,018 |
| 1 | Önceki | Açık | 23,740 | 20,720 | 40,759 |
| 1 | Yeni | Açık | 20,263 | 18,112 | 33,683 |
| 2 | Önceki | Kapalı | 22,582 | 20,645 | 41,855 |
| 2 | Yeni | Kapalı | 18,612 | 18,180 | 30,136 |
| 2 | Önceki | Açık | 22,572 | 21,169 | 37,415 |
| 2 | Yeni | Açık | 23,356 | 20,994 | 39,947 |

[Birinci ölçüm](frames.tsv) · [Tekrar](repeat.tsv) · [Beş görüntünün özetleri](images.json)

Her iki çalıştırmada 61 editör, 5 seçim ve 1 panel testi geçti. Panel açıldığında sahnenin boyutu korundu. RGBA farkında en yüksek değer 1/255. Arka planda başka bir editör, Blender ve sistem işlemleri çalışıyordu. Yük değiştiği için bu tablodan hız kazanımı veya oyun FPS’i çıkarmıyoruz. Proje oluşturma ve paketler [ayrı deneyde](../../project-center/README.md) sınandı.

```sh
npm run test:studio -- --before "/yerel/Önizleme 3/Mac/Luma Editor.app/Contents/MacOS/Luma Editor"
node scripts/studio.mjs --check
node scripts/editor-cards.mjs --check
```

Yalnız güvendiğin, kendin derlediğin önceki uygulamanın tam yolunu ver. Karşılaştırma olmadan çalıştırmak için `npm run test:studio` yeterlidir. [Özgün oda varlıkları](../../../assets/interiors/LICENSE.md) · [Ortam ve örnekler](../../../assets/LICENSE.md) · [Kartlardaki Car Concept](../../../assets/car/LICENSE.md), Eric Chadwick, © 2024 Darmstadt Graphics Group GmbH, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Luma’da renk, UV, malzeme ve doku değişiklikleri yapıldı, logolar kaldırıldı.
