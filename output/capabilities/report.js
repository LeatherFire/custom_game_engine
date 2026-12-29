// npm run parity ile üretilir.
globalThis.lumaParity = {
  "cases": [
    {
      "key": "product",
      "title": "Ürün görüntüleyici",
      "scene": "car",
      "note": "Otomobilde bir parçayı seçip boyayabiliyoruz. Adıyla parça bulma ve otomatik kadraj henüz yok.",
      "ids": [
        "P01",
        "P02",
        "P03",
        "P04",
        "P05",
        "P06",
        "P07",
        "P08"
      ]
    },
    {
      "key": "character",
      "title": "Oynanabilir karakter",
      "scene": "flight",
      "note": "scene.character() sahneye tek bir yerleşik karakter ve takip kamerası ekler. Sabit engeller için fizik gövdesi gerekir. Koşma, adım sesi ve özel iskeletlerde otomatik klip seçimi eksik.",
      "ids": [
        "K01",
        "K02",
        "K03",
        "K04",
        "K05",
        "K06",
        "K07",
        "K08",
        "K09"
      ]
    },
    {
      "key": "nature",
      "title": "Doğa gezintisi",
      "scene": "lake",
      "note": "Su, rüzgâr ve sis birlikte çalışıyor. Serbest yürüyüş ve aynı sahnede gölle nehri birleştirme eksik.",
      "ids": [
        "G01",
        "G02",
        "G03",
        "G04",
        "G05",
        "G06",
        "G07",
        "G08",
        "G09",
        "G10"
      ]
    },
    {
      "key": "all",
      "title": "Özellik kataloğu",
      "scene": "main",
      "note": "Yedi başlıkta üç senaryonun adımları ve ek özellikler var. Her satır bir kez sayılıyor.",
      "ids": [
        "F01",
        "F02",
        "F03",
        "F04",
        "F05",
        "F06",
        "F07",
        "P01",
        "P02",
        "P05",
        "P06",
        "P08",
        "F08",
        "F09",
        "F10",
        "F11",
        "F12",
        "P03",
        "P04",
        "P07",
        "G01",
        "G02",
        "K01",
        "K08",
        "F13",
        "F14",
        "F15",
        "G07",
        "F16",
        "F17",
        "F18",
        "F19",
        "F20",
        "F21",
        "F22",
        "F23",
        "G03",
        "G04",
        "G05",
        "G06",
        "G08",
        "G09",
        "F24",
        "F25",
        "K02",
        "K03",
        "K04",
        "K05",
        "K06",
        "K07",
        "F26",
        "F27",
        "K09",
        "G10",
        "F28",
        "F29",
        "F30",
        "F31"
      ]
    }
  ],
  "groups": [
    {
      "name": "Sahne ve geometri",
      "ids": [
        "F01",
        "F02",
        "F03",
        "F04",
        "F05",
        "F06",
        "F07"
      ]
    },
    {
      "name": "Dosya ve malzeme",
      "ids": [
        "P01",
        "P02",
        "P05",
        "P06",
        "P08",
        "F08",
        "F09",
        "F10",
        "F11",
        "F12"
      ]
    },
    {
      "name": "Kamera ve etkileşim",
      "ids": [
        "P03",
        "P04",
        "P07",
        "G01",
        "G02",
        "K01",
        "K08",
        "F13",
        "F14",
        "F15"
      ]
    },
    {
      "name": "Işık ve görüntü",
      "ids": [
        "G07",
        "F16",
        "F17",
        "F18",
        "F19",
        "F20",
        "F21",
        "F22",
        "F23"
      ]
    },
    {
      "name": "Doğa ve büyük dünya",
      "ids": [
        "G03",
        "G04",
        "G05",
        "G06",
        "G08",
        "G09",
        "F24",
        "F25"
      ]
    },
    {
      "name": "Hareket ve fizik",
      "ids": [
        "K02",
        "K03",
        "K04",
        "K05",
        "K06",
        "K07",
        "F26",
        "F27"
      ]
    },
    {
      "name": "Ses ve dağıtım",
      "ids": [
        "K09",
        "G10",
        "F28",
        "F29",
        "F30",
        "F31"
      ]
    }
  ],
  "rows": [
    {
      "id": "P01",
      "title": "Statik bir GLB ürünü açmak",
      "scope": "ready",
      "ts": "scene.model('assets/car/concept.glb')",
      "mac": [
        "Otomobil sahnesi Metal’de 1920 × 1080 çizildi.",
        "output/capabilities/car-metal.png"
      ],
      "web": [
        "Aynı sahnede Metal ile ortalama RGB farkı 0,037/255.",
        "output/capabilities/car-web.png"
      ],
      "three": [
        "GLTFLoader eklentisi glTF ve GLB dosyalarını açar.",
        "https://threejs.org/docs/pages/GLTFLoader.html"
      ],
      "test": "Otomobili aynı kamerayla GLB ve harici dokulu glTF olarak aç. İki biçimde de parça ve doku kaybını denetle."
    },
    {
      "id": "P02",
      "title": "Yükleme durumunu izlemek",
      "scope": "limited",
      "ts": "",
      "mac": [
        "Yükleme süreleri ölçüm komutuyla alınır. Oyuna ilerleme bilgisi dönmez.",
        "src/load.rs"
      ],
      "web": [
        "Sayfa yüklemeyi izler. Oyun koduna model başına sonuç iletilmez.",
        "web/app.js"
      ],
      "three": [
        "LoadingManager yüklenen öğe sayısını ve hataları bildirir.",
        "https://threejs.org/docs/pages/LoadingManager.html"
      ],
      "test": "İki üründen birini geciktir, diğerinin dokusunu eksik bırak. Oyun her ürünün sonucunu ayrı alabilmeli."
    },
    {
      "id": "P03",
      "title": "Ürünü kadraja sığdırmak",
      "scope": "limited",
      "ts": "scene.camera({ position: [4.7, 1.65, 4.9], target: [0, .76, .16], fov: 29 })",
      "mac": [
        "Otomobil için kamera konumu ve hedefi elle girilmiş.",
        "game/car.ts"
      ],
      "web": [
        "Ortak TS arayüzü kamerayı ayarlar. Modelin sınırlarını okuyamaz.",
        "ts/engine.ts"
      ],
      "three": [
        "Box3.setFromObject ürünün sınırlarını verir. Kamera mesafesini uygulama hesaplar.",
        "https://threejs.org/docs/pages/Box3.html"
      ],
      "test": "Ölçeği on kat farklı iki ürünü yatay ve dikey ekranda elle ayar yapmadan ortala. Hiçbir kenar kesilmemeli."
    },
    {
      "id": "P04",
      "title": "Ürünün etrafında dönmek ve yaklaşmak",
      "scope": "ready",
      "ts": "scene.camera({ position: [4.7, 1.65, 4.9], target: [0, .76, .16], fov: 29 })",
      "mac": [
        "Kamera hedefi çevresinde dönüş ve yaklaşma fener sahnesinde sınandı.",
        "output/platform/report.txt"
      ],
      "web": [
        "Fenerin aynı hareket rotası Metal ile 37 karede karşılaştırıldı.",
        "output/platform/camera.tsv"
      ],
      "three": [
        "OrbitControls eklentisi hedef etrafında dönüş ve yakınlaştırma sağlar.",
        "https://threejs.org/docs/pages/OrbitControls.html"
      ],
      "test": "Aynı sürükleme ve tekerlek hareketini otomobilde uygula. İki platformda son kadrajı karşılaştır."
    },
    {
      "id": "P05",
      "title": "Renkli camın ışık geçirgenliğini göstermek",
      "scope": "ready",
      "ts": "scene.model('assets/atelier/still-life.glb')",
      "mac": [
        "Atölyede üç camın renk soğurması ve arka plan kontrastı ölçüldü.",
        "output/glass-check.txt"
      ],
      "web": [
        "Aynı üç camın renk payları Metal ile üç ondalık basamakta eşleşti.",
        "output/glass-check.txt"
      ],
      "three": [
        "MeshPhysicalMaterial geçirgenlik, kalınlık ve soğurma ayarları sunar.",
        "https://threejs.org/docs/pages/MeshPhysicalMaterial.html"
      ],
      "test": "Tek şişeyi farklı kalınlıklarla aynı ışıkta çiz. Kalınlık arttıkça arka plandaki renk değişimini ölç."
    },
    {
      "id": "P06",
      "title": "Model içindeki parçaya adıyla erişmek",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Tıklanan düğümün adı korunuyor. Bir parçayı adıyla arama ve tek başına döndürme henüz yok.",
        "src/mesh.rs"
      ],
      "web": [
        "Seçilen parçanın adı ve numarası okunabilir. Doğrudan adla sorgu yok.",
        "ts/engine.ts"
      ],
      "three": [
        "Object3D.getObjectByName alt düğümleri adla arar.",
        "https://threejs.org/docs/pages/Object3D.html"
      ],
      "test": "Otomobilde WheelFrontL ve WheelFrontR düğümlerini bul. Yalnız sol ön tekerleği döndür."
    },
    {
      "id": "P07",
      "title": "Tıklanan parçayı seçmek",
      "scope": "ready",
      "ts": "scene.model('assets/car/concept.glb')\nscene.onUpdate(() => {\n  const hit = scene.pick()\n  if (hit) scene.state.part = hit.part\n})",
      "mac": [
        "Statik GLB üzerinde ilk görünen üçgenin model ve düğüm kimliği alındı. Kaput, cam ve iki otomobil ayırt edildi.",
        "output/picking/clicks.tsv"
      ],
      "web": [
        "Chrome’da kaput, cam, kapı, boşluk ve sürükleme gerçek fare olaylarıyla sınandı.",
        "output/picking/browser.json"
      ],
      "three": [
        "Raycaster kamera ışınının kestiği nesneleri uzaklığa göre sıralar.",
        "https://threejs.org/docs/pages/Raycaster.html"
      ],
      "test": "Kaputa, ön cama ve boşluğa tıkla. İlk iki tıklama doğru parçayı bulmalı, sonuncusu ve sürükleme seçim yapmamalı."
    },
    {
      "id": "P08",
      "title": "Seçilen parçanın boyasını değiştirmek",
      "scope": "ready",
      "ts": "const car = scene.model('assets/car/concept.glb')\nscene.onUpdate(() => {\n  const hit = scene.pick()\n  if (hit?.model === car && hit.part === 'BodyHood') hit.setColor('#005fb8')\n})",
      "mac": [
        "Seçili örneğin kaputu boyandı. Kapı ve ikinci otomobil kırmızı kaldı. Boya geri alınabilir.",
        "output/picking/pair.png"
      ],
      "web": [
        "WebGPU’da iki örneğin kaputları ve kapı üzerinde önce, sonra ve geri almada RGB ölçüldü.",
        "output/picking/colors.tsv"
      ],
      "three": [
        "MeshStandardMaterial renk ve pürüzlülük sunar. Paylaşılan malzemeyi önce kopyalamak gerekir.",
        "https://threejs.org/docs/pages/MeshStandardMaterial.html"
      ],
      "test": "Aynı boyayı kullanan BodyHood ve BodyDoorLColor1 parçalarından yalnız kaputu mavi yap. Kapı ve ikinci otomobil değişmemeli."
    },
    {
      "id": "K01",
      "title": "Klavyeyle dört yöne hareket etmek",
      "scope": "ready",
      "ts": "const ball = scene.sphere()\nlet x = 0, z = 0\nscene.onUpdate(({ input, dt }) => {\n  x += input.move.x * dt\n  z += input.move.y * dt\n  ball.set({ position: [x, 0, z] })\n})",
      "mac": [
        "Giriş Deneyi’nde küre WASD ile hareket ediyor. Çapraz yönlerin uzunluğu bir. JavaScriptCore deneyi ve Metal kaydı var.",
        "output/input/README.md"
      ],
      "web": [
        "Chrome’da W+D ve kısa basışlar korundu. U06 ile Game.json tuşları değiştiğinde ayrı TS ve Rust oyunları aynı eylemi okur.",
        "output/workbench/README.md"
      ],
      "three": [
        "FirstPersonControls eklentisi WASD ile kamera hareketi sağlar.",
        "https://threejs.org/docs/pages/FirstPersonControls.html"
      ],
      "test": "W ve D ile çapraz ilerle. Sahne değişmeden ve düz yürüyüşten hızlanmadan köşeye ulaş."
    },
    {
      "id": "K02",
      "title": "Yürüme ve koşma hızını yönetmek",
      "scope": "limited",
      "ts": "const bird = scene.model('assets/animation/crane.glb')\nlet x = 0\nscene.onUpdate(({ dt, time }) => {\n  x += dt * (time < 2 ? 1 : 3)\n  bird.set({ position: [x, 1, 0] })\n})",
      "mac": [
        "Çam Geçidi’nde hızlanma ve frenleme var. Üst hız 1,65 m/sn. Koşma seçeneği yok.",
        "src/physics/character.rs"
      ],
      "web": [
        "Konum ve yön yazılabiliyor. Dinamik gövdede set hızı sıfırlıyor.",
        "ts/engine.ts"
      ],
      "three": [
        "Object3D.translateZ yerel yönde taşır. Hız ve süreyi oyun belirler.",
        "https://threejs.org/docs/pages/Object3D.html"
      ],
      "test": "Aynı rotayı 30 ve 60 kare/sn hızlarında yürü, koş ve dur. Geçen süreyi ve son konumu karşılaştır."
    },
    {
      "id": "K03",
      "title": "Dinamik cismi sabit bir engelle çarpıştırmak",
      "scope": "ready",
      "ts": "scene.box({ position: [0, 1, 2], size: [4, 2, 1], body: 'fixed' })\nscene.sphere({ position: [0, 3, 0], body: 'dynamic' })",
      "mac": [
        "Fizik Atölyesi’nde 19 hareketli gövde, sabit zemin ve basamak sınandı.",
        "output/physics/workshop/README.md"
      ],
      "web": [
        "WebGPU’da aynı fizik sahnesi merkezde ve 100 km ötede karşılaştırıldı.",
        "output/physics/workshop/summary.tsv"
      ],
      "three": [
        "RapierPhysics eklentisi harici Rapier motorunu kullanır.",
        "https://threejs.org/docs/pages/RapierPhysics.html"
      ],
      "test": "Bir küreyi sabit kutuya düşür. İki platformda ilk teması ve durduğu yüksekliği karşılaştır."
    },
    {
      "id": "K04",
      "title": "Yerleşik karakteri duvarda durdurmak",
      "scope": "ready",
      "ts": "scene.ground({ body: 'fixed' })\nscene.box({ position: [0, 1, -3], size: [4, 2, 0.5], body: 'fixed' })\nscene.character({ position: [0, 0, 0] })",
      "mac": [
        "Çam Geçidi’nde karakter sabit kaidede duruyor ve kenarı boyunca kayıyor. Merkezde ve 100 km ötede temas payı 2 mm ölçüldü.",
        "output/character/README.md"
      ],
      "web": [
        "Aynı yürüyüş kaydında basamakları çıkma, kaidede durma ve yanından geçme için 15 kare çifti karşılaştırıldı.",
        "output/character/motion.tsv"
      ],
      "three": [
        "Octree ve Capsule eklentileri teması bulur. Hareketi oyun düzeltir.",
        "https://threejs.org/docs/pages/Octree.html"
      ],
      "test": "Duvara önce dik, sonra çapraz yürü. Karakter duvarı geçmeden durmalı ve yan yönde kayabilmeli."
    },
    {
      "id": "K05",
      "title": "İskeletli glTF klibini oynatmak",
      "scope": "ready",
      "ts": "const lead = scene.model('assets/animation/crane.glb', { animation: { clip: 'Flight' } })",
      "mac": [
        "İki turna aynı GLB’yi farklı hızlarda oynattı. Metal’de 23.912 köşe denetlendi.",
        "output/animation/README.md"
      ],
      "web": [
        "Oynayan ve duraklatılmış klipler WebGPU’da merkezde ve 100 km ötede ölçüldü.",
        "output/animation/summary.tsv"
      ],
      "three": [
        "GLTFLoader eklentisi iskeletli modeli yükler. AnimationMixer klibi oynatır.",
        "https://threejs.org/docs/pages/AnimationMixer.html"
      ],
      "test": "İki bacaklı bir modelde döngü başı, ortası ve sonunda diz ve ayak pozlarını karşılaştır."
    },
    {
      "id": "K06",
      "title": "Klipler arasında yumuşak geçiş yapmak",
      "scope": "ready",
      "ts": "const lead = scene.model('assets/animation/crane.glb', { animation: { clip: 'Flight' } })\nlead.play('Glide', { fade: 0.35 })",
      "mac": [
        "Kanat çırpma ile süzülme arasında geçiş yarıda tersine çevrildi.",
        "output/transitions/README.md"
      ],
      "web": [
        "Yumuşak ve anlık geçişler iki uzaklıkta yöntem başına 27 karede karşılaştırıldı.",
        "output/transitions/summary.tsv"
      ],
      "three": [
        "AnimationAction.crossFadeTo iki klibin ağırlıklarını değiştirir.",
        "https://threejs.org/docs/pages/AnimationAction.html"
      ],
      "test": "Duruştan yürüyüşe geçerken geri dön. Ayak konumunun tek karede sıçramadığını denetle."
    },
    {
      "id": "K07",
      "title": "Hıza göre otomatik klip seçmek",
      "scope": "limited",
      "ts": "scene.ground({ body: 'fixed' })\nscene.character()",
      "mac": [
        "Yerleşik karakter gerçek hızına göre yürüyüş ve duruş kliplerini karıştırıyor. Özel iskeletlerde bu geçişi oyun kodu yönetiyor.",
        "src/skin/playback.rs"
      ],
      "web": [
        "Kaidede duruş ve ardından yeniden yürüyüş iki platformda aynı kayıtla sınandı.",
        "output/character/motion.tsv"
      ],
      "three": [
        "AnimationMixer klipleri yönetir. Durum koşullarını oyun kurar.",
        "https://threejs.org/docs/pages/AnimationMixer.html"
      ],
      "test": "İleri tuşu basılıyken duvara dayan. Gerçek hız sıfırlandığında duruşa geç, engel kalkınca yürümeye dön."
    },
    {
      "id": "K08",
      "title": "Yerleşik karakteri takip kamerasıyla izlemek",
      "scope": "ready",
      "ts": "scene.ground({ body: 'fixed' })\nscene.box({ position: [2.5, 1.75, -1.25], size: [0.5, 3.5, 0.5], body: 'fixed' })\nscene.character()",
      "mac": [
        "Çam Geçidi’nde sütun görüşe girerken kamera karaktere yaklaşıyor. Sütunu geçince eski mesafesine yumuşakça dönüyor.",
        "output/character/orbit.mp4"
      ],
      "web": [
        "Sütun çevresindeki dönüşte WebGPU ve Metal görüntüleri 13 kare çiftinde karşılaştırıldı.",
        "output/character/orbit.tsv"
      ],
      "three": [
        "Kamera Object3D.lookAt ile hedefe yönelir. Takip mesafesini oyun hesaplar.",
        "https://threejs.org/docs/pages/Object3D.html"
      ],
      "test": "Sol okla kamerayı sütunun arkasından geçir. Kamera sütuna girmeden yaklaşmalı ve engeli geçince eski mesafesine dönmeli."
    },
    {
      "id": "K09",
      "title": "Ayak yere bastığında ses çalmak",
      "scope": "limited",
      "ts": "const hero = scene.character()\nlet last = 0\nscene.onUpdate(() => {\n  const step = Math.floor(hero.distance / 0.8)\n  if (hero.grounded && step > last) scene.sound('step.wav')\n  last = step\n})",
      "mac": [
        "Kıyı Nöbeti fizik mesafesini ve zemin temasını kullanıyor. İki ortam sesiyle bir adım birlikte çaldı. Klipten ayak olayı gelmiyor.",
        "output/trail/README.md"
      ],
      "web": [
        "Korkuluğa dayanırken adım ve mesafe sabit. Koşu ve ayrı ayak temasları ölçülmedi.",
        "scripts/trail/browser.mjs"
      ],
      "three": [
        "PositionalAudio nesneyi izler. Ayak temasının zamanını oyun belirler.",
        "https://threejs.org/docs/pages/PositionalAudio.html"
      ],
      "test": "Yürüyüşten koşuya geç. Her ayak temasında tek ses geldiğini ve durunca adımların kesildiğini doğrula."
    },
    {
      "id": "G01",
      "title": "Kamerayı belirli bir rotada gezdirmek",
      "scope": "ready",
      "ts": "scene.onUpdate(({ time }) => scene.camera({ position: [0, 2, 29 - Math.min(time, 10)], target: [0, 1, -20] }))",
      "mac": [
        "Turna Göleti’nde kamera iki kuşla birlikte döner. Sürükleme takibi bırakır.",
        "game/flight.ts"
      ],
      "web": [
        "Takip rotasında 100 km ötedeki 10 görüntünün Metal ile ortalama farkı 0,03338/255.",
        "output/animation/README.md"
      ],
      "three": [
        "PerspectiveCamera konumunu ve bakış yönünü her karede oyun günceller.",
        "https://threejs.org/docs/pages/PerspectiveCamera.html"
      ],
      "test": "Kıyıdan ormana 10 saniyede ilerle. Beşinci saniyede sürükleyip otomatik takibin durduğunu kontrol et."
    },
    {
      "id": "G02",
      "title": "Hazır birinci şahıs denetimiyle yürümek",
      "scope": "missing",
      "ts": "",
      "mac": [
        "WASD yönü oyun koduna ulaşır. Göz hizasında yürüyüş ve zemin takibi hazır değil.",
        "game/input.ts"
      ],
      "web": [
        "Fare ve iki eksen var. Hazır birinci şahıs denetimi yok.",
        "ts/engine.ts"
      ],
      "three": [
        "FirstPersonControls eklentisi yön ve hareketi yönetir. Zemini izleme oyun koduna kalır.",
        "https://threejs.org/docs/pages/FirstPersonControls.html"
      ],
      "test": "W ve D ile çapraz ilerlerken fareyle sola bak. Oyun hareket ederken editör ayarlarının ve açık sahnenin değişmediğini doğrula."
    },
    {
      "id": "G03",
      "title": "Tohumdan arazi üretmek",
      "scope": "limited",
      "ts": "scene.model('assets/nature/valley.glb')",
      "mac": [
        "Vadi oyun açılmadan üretiliyor. 256 parça arasındaki ortak köşelerde yükseklik farkı sıfır.",
        "output/valley/README.md"
      ],
      "web": [
        "Aynı hazır arazi 37 karede Metal ile karşılaştırıldı. Yeni tohum için GLB yeniden üretilir.",
        "output/valley/tiles.tsv"
      ],
      "three": [
        "ImprovedNoise eklentisi gürültü sağlar. Yükseklikleri ve yüzey ağını uygulama üretir.",
        "https://threejs.org/docs/pages/ImprovedNoise.html"
      ],
      "test": "Oyun açıkken iki farklı tohum dene. İlkine dönünce aynı kıyı çizgisini ve bitki konumlarını karşılaştır."
    },
    {
      "id": "G04",
      "title": "Kıyıda yansımalı bir göl göstermek",
      "scope": "ready",
      "ts": "scene.model('assets/nature/lakebed.glb')",
      "mac": [
        "LumaLake işaretli Orman Gölü’nde kıyı, su altındaki taşlar ve ağaç yansımaları çizildi.",
        "output/lake/README.md"
      ],
      "web": [
        "Su hizasına inen rotada 37 kare çifti karşılaştırıldı. Ortalama RGB farkı 0,0313/255.",
        "output/lake/parity.tsv"
      ],
      "three": [
        "WaterMesh eklentisi WebGPURenderer ile düz, yansıtıcı su sağlar.",
        "https://threejs.org/docs/pages/WaterMesh.html"
      ],
      "test": "Su hizasına yaklaşırken tek bir kıyı taşını izle. Taşın kuru kısmında kırılma veya uzama olmamalı."
    },
    {
      "id": "G05",
      "title": "Gölde ve nehirde aynı anda su çizmek",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Çizici ikinci su yüzeyini reddeder. Göl ve nehir ayrı sahnelerde çalışır.",
        "src/renderer.rs"
      ],
      "web": [
        "WebGPU ölçümlerinde göl ve nehir ayrı turlarda açıldı. Tek yüzey sınırı burada da geçerli.",
        "output/water/summary.tsv"
      ],
      "three": [
        "Ayrı WaterMesh nesneleri kurulabilir. Nehrin göle bağlanmasını uygulama tasarlar.",
        "https://threejs.org/docs/pages/WaterMesh.html"
      ],
      "test": "Tek sahnede nehir ağzı ile gölü aynı kadraja al. Birleşim çizgisinde yüzey yüksekliğini ve yansımayı izle."
    },
    {
      "id": "G06",
      "title": "Bitki ve gölgeyi rüzgârla oynatmak",
      "scope": "ready",
      "ts": "scene.model('assets/nature/pine.glb')",
      "mac": [
        "Tanınan çam, ot ve eğrelti modellerinin uçlarında ve gölgelerinde hareket ölçüldü.",
        "output/wind-check.txt"
      ],
      "web": [
        "Sabit gökte iki orman karesinin RGB farkı rüzgâr kapalıyken 0,00035, açıkken 10,36/255.",
        "output/wind-check.txt"
      ],
      "three": [
        "NodeMaterial.positionNode ile köşeler hareket ettirilebilir. Rüzgâr hesabını uygulama yazar.",
        "https://threejs.org/docs/pages/NodeMaterial.html"
      ],
      "test": "Aynı çamın dosya adını değiştir. Tanınmayan modelde dal ve gölge hareketinin sürüp sürmediğine bak."
    },
    {
      "id": "G07",
      "title": "Su, hacimsel sis ve kamera efektlerini birleştirmek",
      "scope": "ready",
      "ts": "scene.model('assets/nature/lakebed.glb')",
      "mac": [
        "Orman Gölü’nde su, sis, TAA, bloom ve otomatik pozlama 180 ölçüm karesinin tamamında etkindi.",
        "output/water/stages.tsv"
      ],
      "web": [
        "Aynı beş işlem 180 karede çalıştı. Sis aşamasının ortalama GPU süresi 0,855 ms.",
        "output/water/stages.tsv"
      ],
      "three": [
        "WebGPURenderer ile RenderPipeline efektleri birleştirir. Efekt seçimini uygulama yapar.",
        "https://threejs.org/docs/pages/RenderPipeline.html"
      ],
      "test": "Güneşli kıyıdan koyu ağaç gölgesine gir. Pozlamanın oturma süresini ve su kenarındaki izleri ölç."
    },
    {
      "id": "G08",
      "title": "Yakındaki dünya ayrıntılarını yüklemek",
      "scope": "limited",
      "ts": "scene.model('assets/nature/valley.glb')",
      "mac": [
        "Vadide yalnız yüzey ayrıntıları bölgesel yüklenir. Yükseklikler ve yerleşim baştan hazırdır.",
        "output/streaming/README.md"
      ],
      "web": [
        "İki turdaki 708 karede yakın bölgeler hazırdı. 92 yükleme ve 76 boşaltma kaydedildi.",
        "output/streaming/summary.tsv"
      ],
      "three": [
        "FileLoader dosya getirir. Yakınlık, öncelik ve bellekten çıkarma kurallarını uygulama kurar.",
        "https://threejs.org/docs/pages/FileLoader.html"
      ],
      "test": "İki bölge arasında gidip gel. Bitki, taş ve arazi yüksekliklerinin de sınır geçişinde yüklenip bırakıldığını say."
    },
    {
      "id": "G09",
      "title": "100 km ötede küçük kamera hareketlerini korumak",
      "scope": "ready",
      "ts": "scene.model('assets/nature/valley.glb', { position: [60000, 0, -80000] })\nscene.camera({ position: [60000, 9.5, -79970], target: [60000, 8.65, -79992], fov: 52 })",
      "mac": [
        "Vadi ve kamera birlikte taşındı. Merkezden ortalama RGB farkı 15 karede 0,0041/255.",
        "output/distance/README.md"
      ],
      "web": [
        "Aynı 100 km deneyinde ortalama fark 0,0013/255. Tek kanalda 118’e varan yerel farklar kaldı.",
        "output/distance/valley.tsv"
      ],
      "three": [
        "Object3D yerel konumu saklar. Kamera çevresinde koordinatları yeniden merkezlemeyi uygulama yönetir.",
        "https://threejs.org/docs/pages/Object3D.html"
      ],
      "test": "Kamerayla birlikte araziyi de taşı. Kıyıda 0,5 mm adımlarla ilerlerken aynı kenarı merkez görüntüsüyle karşılaştır."
    },
    {
      "id": "G10",
      "title": "Yol boyunca su ve rüzgâr sesi çalmak",
      "scope": "ready",
      "ts": "scene.sound('water.wav', { loop: true })\nscene.sound('wind.wav', { loop: true })",
      "mac": [
        "Turna Göleti’nde su ve rüzgâr ayrı döngüler. Çıkış yeniden açılınca ikisi de kaldığı yerden sürdü.",
        "output/sound/lifecycle/README.md"
      ],
      "web": [
        "Gölette 5 saniyede 117 ses tamponu zamanında geldi. Bölgesel vadi turuyla birlikte ölçülmedi.",
        "output/sound/lifecycle/live.json"
      ],
      "three": [
        "Audio ve setLoop ile konumdan bağımsız ortam sesleri yinelenir.",
        "https://threejs.org/docs/pages/Audio.html"
      ],
      "test": "Dağ Vadisi turuna iki döngüyü ekle. Kıyıdan ormana geçerken bölge indirmeleri, kare süresi ve ses boşluklarını aynı anda kaydet."
    },
    {
      "id": "F01",
      "title": "Kutu, küre ve zemin oluşturmak",
      "scope": "ready",
      "ts": "scene.ground()\nscene.box({ position: [-1, .5, 0] })\nscene.sphere({ position: [1, .5, 0] })",
      "mac": [
        "Üç temel şekil aynı karede çizildi.",
        "output/capabilities/main-metal.png"
      ],
      "web": [
        "Aynı sahne 1080p WebGPU’da açıldı.",
        "output/capabilities/main-web.png"
      ],
      "three": [
        "Three.js, BoxGeometry gibi geometrileri Mesh ile birleştirir.",
        "https://threejs.org/docs/pages/BoxGeometry.html"
      ],
      "test": "Her şekli ayrı taşı. Yalnız taşınan şeklin ve ona bağlı gölgenin konumunu kontrol et."
    },
    {
      "id": "F02",
      "title": "Nesneyi oluşturmak, taşımak ve silmek",
      "scope": "ready",
      "ts": "const item = scene.box()\nitem.set({ position: [0, 1, 2] })\nitem.remove()",
      "mac": [
        "Sahne kimliğiyle dönüşüm ve silme komutları okunur.",
        "src/scene.rs"
      ],
      "web": [
        "Aynı paket WASM üzerinden sahneye gider.",
        "src/web.rs"
      ],
      "three": [
        "Object3D dönüşüm, ekleme ve çıkarma işlemlerini sunar.",
        "https://threejs.org/docs/pages/Object3D.html"
      ],
      "test": "Aynı karede bir nesneyi silip yenisini üret. Eski kimlikle yenisinin değiştirilemediğini doğrula."
    },
    {
      "id": "F03",
      "title": "Nesneleri bir üst nesneye bağlamak",
      "scope": "limited",
      "ts": "const room = scene.load('main')\nroom.node('seating').set({ position: [1, 0, 0] })",
      "mac": [
        "UI07’de üst nesneyi değiştirirken dünya dönüşümü korunur.",
        "src/scene/documents/tests.rs"
      ],
      "web": [
        "Sahne Atölyesi’nde koltukların üstü seating. Oyun içinde üst değiştirme çağrısı yok.",
        "output/scenes/README.md"
      ],
      "three": [
        "Group ve Object3D bir alt ağaç oluşturur.",
        "https://threejs.org/docs/pages/Group.html"
      ],
      "test": "Dönen platformun üstüne iki kutu bağla. Birini ayırıp dünya konumunu kontrol et."
    },
    {
      "id": "F04",
      "title": "Üç eksende serbest dönüş",
      "scope": "limited",
      "ts": "scene.load('main').node('chair-east').set({ rotation: [.2, .5, .1] })",
      "mac": [
        "D1 yerel dönüşü [x, y, z] radyan olarak saklar.",
        "src/document.rs"
      ],
      "web": [
        "Yüklenmiş nesnenin üç açısı değişir. Doğrudan scene.box yalnız yaw alır.",
        "scripts/scenes/game.ts"
      ],
      "three": [
        "Object3D yönelimi quaternion ile ifade edilebilir.",
        "https://threejs.org/docs/pages/Quaternion.html"
      ],
      "test": "Uçağı aynı anda yatır, döndür ve burnunu kaldır. İki platformdaki dünya matrislerini karşılaştır."
    },
    {
      "id": "F05",
      "title": "Çalışırken özel üçgen ağı üretmek",
      "scope": "missing",
      "ts": "",
      "mac": [
        "TS tarafında köşe ve indis dizisi alan geometri çağrısı yok.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "BufferGeometry özel öznitelik ve indis alır.",
        "https://threejs.org/docs/pages/BufferGeometry.html"
      ],
      "test": "Dört köşeli bir yüzeyin yüksekliğini her kare değiştir. Normal ve gölgeyi doğrula."
    },
    {
      "id": "F06",
      "title": "Çizgi ve yol çizmek",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Oyuna açık bir çizgi nesnesi bulunmuyor.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "Line, geometri üzerindeki noktaları bağlar.",
        "https://threejs.org/docs/pages/Line.html"
      ],
      "test": "Aynı rotayı 500 noktalı açık ve kapalı çizgiyle göster."
    },
    {
      "id": "F07",
      "title": "Nokta bulutu veya parçacık çizmek",
      "scope": "missing",
      "ts": "",
      "mac": [
        "TS nokta bulutu ve parçacık çizim komutu sunmuyor.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "Points bir geometriyi noktalar halinde çizer.",
        "https://threejs.org/docs/pages/Points.html"
      ],
      "test": "On bin noktayı taşı ve derinlik örtmesini denetle."
    },
    {
      "id": "F08",
      "title": "Metalik yüzey ve pürüzlülük belirlemek",
      "scope": "ready",
      "ts": "scene.sphere({ color: '#c09145', metallic: .9, roughness: .28 })",
      "mac": [
        "Küre ve kutu oluşturulurken yüzey parametreleri alınır.",
        "game/physics.ts"
      ],
      "web": [
        "Pirinç ve mat yüzeylerin aynı sahnesi çizildi.",
        "output/capabilities/physics-web.png"
      ],
      "three": [
        "MeshStandardMaterial metalness ve roughness parametrelerini sunar.",
        "https://threejs.org/docs/pages/MeshStandardMaterial.html"
      ],
      "test": "Bir küre dizisinde pürüzlülüğü sıfırdan bire artır. Yansıma genişliğini ölç."
    },
    {
      "id": "F09",
      "title": "Doku ve normal haritasını seçmek",
      "scope": "limited",
      "ts": "scene.model('assets/car/concept.glb')",
      "mac": [
        "glTF malzemesinin haritaları okunur. Her malzemede tek UV kümesi sınırı var.",
        "src/mesh.rs"
      ],
      "web": [
        "İçe aktarılan dokular kullanılabilir. Oyun kodu bir yüzeye yeni harita atayamaz.",
        "ts/engine.ts"
      ],
      "three": [
        "TextureLoader görüntüden doku yükler. Malzemenin haritaları atanabilir.",
        "https://threejs.org/docs/pages/TextureLoader.html"
      ],
      "test": "Kutunun renk ve normal haritalarını sahneyi yenilemeden değiştir."
    },
    {
      "id": "F10",
      "title": "Video karesini doku olarak kullanmak",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Hareketli görüntü kaynağına bağlanan bir malzeme seçeneği yok.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "VideoTexture bir video öğesinden kare alır.",
        "https://threejs.org/docs/pages/VideoTexture.html"
      ],
      "test": "Bir ekran yüzeyinde oynatmayı durdur ve kaldığı kareden sürdür."
    },
    {
      "id": "F11",
      "title": "Özel malzeme yazmak",
      "scope": "missing",
      "ts": "",
      "mac": [
        "TS içinden özel gölgelendirici veya malzeme düğümü tanımlanamıyor.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "NodeMaterial düğümlerle gölgeleme kurar.",
        "https://threejs.org/docs/pages/NodeMaterial.html"
      ],
      "test": "Zamana bağlı çizgili bir yüzey yap. Ana kamera ve yansımada aynı anı karşılaştır."
    },
    {
      "id": "F12",
      "title": "Sahneyi glTF olarak dışa aktarmak",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Oyun sahnesi için glTF dışa aktarma çağrısı bulunmuyor.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "GLTFExporter eklentisi glTF veya GLB üretir.",
        "https://threejs.org/docs/pages/GLTFExporter.html"
      ],
      "test": "İki modeli dışa aktar, tekrar yükle ve dönüşümlerini kontrol et."
    },
    {
      "id": "F13",
      "title": "Perspektif kamera ve görüş açısı",
      "scope": "ready",
      "ts": "scene.camera({ position: [0, 2, 6], target: [0, 1, 0], fov: 38 })",
      "mac": [
        "Otomobil sahnesi özel dikey görüş açısı kullanıyor.",
        "game/car.ts"
      ],
      "web": [
        "Aynı kamera iki hedefte eşleştirildi.",
        "output/capabilities/frames.tsv"
      ],
      "three": [
        "PerspectiveCamera dikey görüş açısını dereceyle alır.",
        "https://threejs.org/docs/pages/PerspectiveCamera.html"
      ],
      "test": "Aynı mesafede 30 ve 60 dereceyi karşılaştır. Görüntü merkezini sabit tut."
    },
    {
      "id": "F14",
      "title": "Ortografik oyun kamerası",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Oyun kamerasında paralel projeksiyon seçeneği yok.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "OrthographicCamera nesne boyunu mesafeden bağımsız tutar.",
        "https://threejs.org/docs/pages/OrthographicCamera.html"
      ],
      "test": "Farklı uzaklıklardaki iki eşit küpün aynı piksel genişliğini verdiğini göster."
    },
    {
      "id": "F15",
      "title": "Sahnede eksen tutamaçlarıyla düzenleme",
      "scope": "limited",
      "ts": "",
      "mac": [
        "Native editör hazır sahnelerde taşıma, döndürme ve ölçekleme sunuyor.",
        "output/editing/README.md"
      ],
      "web": [
        "Düzenleme araçları web oyuncusuna eklenmiyor.",
        "roadmap/UI.md"
      ],
      "three": [
        "TransformControls eklentisi taşımaya, döndürmeye ve ölçeklemeye yardım eder.",
        "https://threejs.org/docs/pages/TransformControls.html"
      ],
      "test": "Bir kutuyu bir eksende sürükle. Kamera hareketinden ayır. Editör aracı native pakette kalmalı."
    },
    {
      "id": "F16",
      "title": "Güneş, gökyüzü ve bulutlar",
      "scope": "ready",
      "ts": "scene.sun({ direction: [-1, .45, .41], intensity: 1.53 })",
      "mac": [
        "Güneş yönü ve gücü oyun kodunda ayarlanır.",
        "game/valley.ts"
      ],
      "web": [
        "Gökyüzü 20 saniyelik ileri zamanla da karşılaştırıldı.",
        "output/sky-parity.txt"
      ],
      "three": [
        "DirectionalLight yönlü ışık sağlar. Gökyüzü ve bulutlar ayrıca kurulur.",
        "https://threejs.org/docs/pages/DirectionalLight.html"
      ],
      "test": "Güneşi ufka indir. Gölge yönüyle gökyüzü değişiminin birbirini izlediğini göster."
    },
    {
      "id": "F17",
      "title": "Noktasal ve konik ışık eklemek",
      "scope": "ready",
      "ts": "scene.pointLight({ color: \"#ff6633\" })\nscene.spotLight({ angle: 28, target: [1,0,0], shadow: true })",
      "mac": [
        "Nokta ve spot ışıklar hareket eder. Seçili ışıklar 16 gölge yüzünü paylaşır.",
        "output/local-shadows/README.md"
      ],
      "web": [
        "WebGPU aynı 64 ışık sınırını, koni ve gölge ayarlarını kullanır.",
        "output/local-shadows/cases/cases.json"
      ],
      "three": [
        "PointLight çevresini, SpotLight bir koniyi aydınlatır.",
        "https://threejs.org/docs/pages/SpotLight.html"
      ],
      "test": "Bir odada iki farklı renkli lambayı ayrı hareket ettir."
    },
    {
      "id": "F18",
      "title": "Güneş gölgesi ve yüzey teması",
      "scope": "ready",
      "ts": "scene.sun()\nscene.ground()\nscene.box({ position: [0, .5, 0] })",
      "mac": [
        "Küre gölgesi ve zeminin temas kontrastı ölçüldü.",
        "output/light-check.txt"
      ],
      "web": [
        "Aynı temas ve gölge deneyi tarayıcıda da yapıldı.",
        "output/light-check-web.txt"
      ],
      "three": [
        "Yönlü ışıkta gölge için castShadow özelliği bulunur.",
        "https://threejs.org/docs/pages/DirectionalLight.html"
      ],
      "test": "Küreyi zeminden kaldır. Temas bölgesinin ayrıldığını ve gölge yumuşaklığını denetle."
    },
    {
      "id": "F19",
      "title": "Dinamik dolaylı aydınlatma",
      "scope": "ready",
      "ts": "scene.sun()",
      "mac": [
        "Duvar rengi, örtme ve yeniden açılma deneyi DDGI katkısını ayırdı.",
        "output/gi-check.txt"
      ],
      "web": [
        "Gölde 180 karede SSGI, 84 karede GI ışınları çalıştı. Renk katkısı ayrıca ölçülmedi.",
        "output/water/stages.tsv"
      ],
      "three": [
        "LightProbe ortam aydınlatması sağlar. Dinamik DDGI + SSGI ile aynı yöntem sayılmadı.",
        "https://threejs.org/docs/pages/LightProbe.html"
      ],
      "test": "Kadraj dışındaki duvarı kırmızıdan griye değiştir. Dolaylı renk değişimini iki platformda ölç."
    },
    {
      "id": "F20",
      "title": "Ekran dışı yansımalar",
      "scope": "ready",
      "ts": "scene.sphere({ metallic: 1, roughness: .1 })",
      "mac": [
        "Kamera arkasındaki renkli panonun metal küredeki yansıması ölçüldü.",
        "output/reflection-check.txt"
      ],
      "web": [
        "Gölde 180 karede SSR çalıştı, 6 karede yerel yansımalar güncellendi. Renk deneyi ayrıca yapılmadı.",
        "output/water/stages.tsv"
      ],
      "three": [
        "ReflectorNode düzlem yansıması için bir araçtır. Genel yerel yansıma ve SSR farklı bir çözümdür.",
        "https://threejs.org/docs/pages/ReflectorNode.html"
      ],
      "test": "Renkli bir kutuyu kamera dışına taşı. Yansımanın hangi açılarda korunduğunu ölç."
    },
    {
      "id": "F21",
      "title": "Pozlama, TAA, bloom ve tonlama",
      "scope": "ready",
      "ts": "scene.sun()",
      "mac": [
        "Varsayılan çizim hattı kamera işlemlerini üstlenir.",
        "ARCHITECTURE.md"
      ],
      "web": [
        "Göl turunda efektlerin GPU süreleri kaydedildi.",
        "output/water/stages.tsv"
      ],
      "three": [
        "WebGPU tarafında RenderPipeline ile efekt zinciri kurulabilir. Aynı varsayılan görünüm iddiası yok.",
        "https://threejs.org/docs/pages/RenderPipeline.html"
      ],
      "test": "Kamerayı karanlık bir köşeden güneşe çevir. Pozlama süresini ve hareket izini ölç."
    },
    {
      "id": "F22",
      "title": "Alan derinliğini ayarlamak",
      "scope": "ready",
      "ts": "scene.camera({ position: [0, 0, 2.8], target: [0, 0, 0], fov: 39, focusDistance: 0.75, fStop: 1.5 })",
      "mac": [
        "Metal’de 0,75 ve 2,6 metredeki iki odak noktası ile f/1,5 ve f/16 ölçüldü.",
        "output/night/optics/results.json"
      ],
      "web": [
        "Aynı netlik geçişi WebGPU’da sınandı.",
        "output/night/optics/web-pull.png"
      ],
      "three": [
        "WebGPU işlem hattında odak etkisi ayrıca kurulur.",
        "https://threejs.org/docs/pages/RenderPipeline.html"
      ],
      "test": "Odak noktasını öndeki camdan arkadaki modele taşı ve iki bölgenin keskinliğini ölç."
    },
    {
      "id": "F23",
      "title": "İkinci kamerayı dokuya çizmek",
      "scope": "missing",
      "ts": "",
      "mac": [
        "İç yansıma kamerası var. Oyuna açık ikinci kamera hedefi yok.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "RenderTarget sonucu malzemede okunabilecek bir dokuya yönlendirir.",
        "https://threejs.org/docs/pages/RenderTarget.html"
      ],
      "test": "Bir ekranda arkaya bakan ikinci kamera görüntüsünü göster."
    },
    {
      "id": "F24",
      "title": "Aynı modeli toplu çizmek",
      "scope": "ready",
      "ts": "for (let i=0; i<8; i++) scene.model('assets/nature/pine.glb', { position: [i, 0, 0] })",
      "mac": [
        "Aynı geometriyi kullanan nesneler gruplanıyor.",
        "src/renderer.rs"
      ],
      "web": [
        "Orman ve gölde gruplama öncesi ve sonrası 37’şer kare ölçüldü.",
        "output/tree-batches.md"
      ],
      "three": [
        "InstancedMesh aynı geometri ve malzemeyi farklı dönüşümlerle çizer.",
        "https://threejs.org/docs/pages/InstancedMesh.html"
      ],
      "test": "Bin çamdan yalnız onunu taşı. Ekrandaki sonuçla çizim sayısını denetle."
    },
    {
      "id": "F25",
      "title": "Modele göre ayrıntı düzeyi belirlemek",
      "scope": "limited",
      "ts": "scene.model('assets/nature/stone.glb')",
      "mac": [
        "Sabit modeller ve bitkiler için otomatik seçim var.",
        "output/static-lod/README.md"
      ],
      "web": [
        "Aynı örnekler ölçüldü. TS özel LOD zinciri almıyor.",
        "output/static-lod/README.md"
      ],
      "three": [
        "LOD farklı mesafelere farklı nesneler ekler.",
        "https://threejs.org/docs/pages/LOD.html"
      ],
      "test": "Üç elle hazırlanmış model arasında yaklaşma ve uzaklaşma geçişini sına."
    },
    {
      "id": "F26",
      "title": "Yüz ifadeleri için şekil anahtarları",
      "scope": "missing",
      "ts": "",
      "mac": [
        "İskelet pozları destekleniyor. Morf hedef ağırlıkları oyun koduna açık değil.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "Mesh üzerindeki morphTargetInfluences ile ağırlıklar değiştirilebilir.",
        "https://threejs.org/docs/pages/Mesh.html"
      ],
      "test": "Gülümseme ve göz kırpmayı aynı yüzde bağımsız oynat."
    },
    {
      "id": "F27",
      "title": "Klipleri vücut bölgelerine göre katmanlamak",
      "scope": "missing",
      "ts": "",
      "mac": [
        "play hedef klibe geçer. Üst ve alt gövdeyi ayrı karıştırma kontrolü yok.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "AnimationMixer birden çok eylemi yönetir. Bölge ayrımı için izleri oyun ayırır.",
        "https://threejs.org/docs/pages/AnimationMixer.html"
      ],
      "test": "Bacaklar yürürken yalnız kolun selam vermesini sağla."
    },
    {
      "id": "F28",
      "title": "Tek sesi durdurmak ve kısmak",
      "scope": "limited",
      "ts": "scene.sound('water.wav', { loop: true })",
      "mac": [
        "Sahne duraklatması var. sound çağrısı tekil kontrol döndürmüyor.",
        "ts/engine.ts"
      ],
      "web": [
        "Sekme ve sahne geçişi sınandı. Tekil ses seviyesi ayarı yok.",
        "output/sound/lifecycle/web.json"
      ],
      "three": [
        "Audio ses düzeyi ve oynatmayı yönetir.",
        "https://threejs.org/docs/pages/Audio.html"
      ],
      "test": "Yalnız suyu kıs. Rüzgâr ve klip saatinin değişmediğini kontrol et."
    },
    {
      "id": "F29",
      "title": "Aynı oyunu iki hedefte çalıştırmak",
      "scope": "ready",
      "ts": "scene.sun()",
      "mac": [
        "Mac, JavaScriptCore ve Metal ile aynı oyun paketini çalıştırır.",
        "output/capabilities/build.txt"
      ],
      "web": [
        "Chrome WebGPU’da altı sahnenin aynı paketten görüntüsü var.",
        "output/capabilities/frames.tsv"
      ],
      "three": [
        "Three.js WebGPURenderer tarayıcıdaki karşılıktır. Ayrı bir native Metal oyuncusu bu kıyasın dışında.",
        "https://threejs.org/docs/pages/WebGPURenderer.html"
      ],
      "test": "İki hedefte aynı girdi sırasını oynat. Oyun paketinin ve sahne sonucunun eşleştiğini doğrula."
    },
    {
      "id": "F30",
      "title": "WebGPU olmayan tarayıcıda çalışmak",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Native Metal uygulaması tarayıcı gerektirmez. Bu ölçüt yalnız web için geçerli.",
        "src/main.rs"
      ],
      "web": [
        "WebGPU yoksa oyun başlatılamıyor. WebGL yedek yolu yok.",
        "web/app.js"
      ],
      "three": [
        "WebGPURenderer WebGL 2 arka ucuna geçebilir.",
        "https://threejs.org/docs/pages/WebGPURenderer.html"
      ],
      "test": "WebGPU kapalı bir tarayıcıda başlangıcı sına. Bu ayrı bir platform kararı gerektirir."
    },
    {
      "id": "F31",
      "title": "XR oturumuna bağlanmak",
      "scope": "missing",
      "ts": "",
      "mac": [
        "Ortak oyun sözleşmesinde göz başına kamera ve XR oturum yönetimi yok.",
        "ts/engine.ts"
      ],
      "web": [
        "Web oyunu da aynı TS sözleşmesiyle sınırlı.",
        "ts/engine.ts"
      ],
      "three": [
        "WebXRManager, WebGLRenderer ile WebXR oturumunu yönetir.",
        "https://threejs.org/docs/pages/WebXRManager.html"
      ],
      "test": "Destekli bir cihazda iki göz kameralarını ve oturumdan çıkışı doğrula."
    }
  ],
  "labels": {
    "ready": "Hazır",
    "limited": "Kısmi",
    "missing": "Eksik"
  },
  "frames": [
    {
      "scene": "car",
      "name": "Otomobil",
      "mae": 0.03706469,
      "peak": 12,
      "gt32": 0
    },
    {
      "scene": "flight",
      "name": "Turna Göleti",
      "mae": 0.02621576,
      "peak": 83,
      "gt32": 4
    },
    {
      "scene": "lake",
      "name": "Orman Gölü",
      "mae": 0.03865998,
      "peak": 20,
      "gt32": 0
    },
    {
      "scene": "physics",
      "name": "Fizik Atölyesi",
      "mae": 0.02831517,
      "peak": 3,
      "gt32": 0
    },
    {
      "scene": "valley",
      "name": "Dağ Vadisi",
      "mae": 0.0290461,
      "peak": 10,
      "gt32": 0
    },
    {
      "scene": "main",
      "name": "Küp ve küre",
      "mae": 0.01953881,
      "peak": 5,
      "gt32": 0
    }
  ],
  "product": {
    "revision": "187",
    "width": 1920,
    "height": 1080,
    "pixel": [
      543,
      709
    ],
    "hit": "BodyHood",
    "face": 6369,
    "control": "BodyDoorLColor1",
    "shared_before": true,
    "material": "Paint 1 Carmine",
    "initial": "970a05",
    "selected_after": "005fb8",
    "control_after": "970a05"
  }
}
