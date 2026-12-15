// npm run roadmap ile üretilir.
globalThis.lumaV2 = {
  "areas": [
    {
      "name": "Işık ve malzeme",
      "rows": [
        {
          "status": "Var",
          "task": "Modeli metalik ve pürüzlü yüzeylerle göstermek",
          "note": "Fenerde hazır malzemeler.",
          "proof": "output/lantern.png",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine"
        },
        {
          "status": "Var",
          "task": "Güneşi değiştirip atmosfer ve gölgeleri izlemek",
          "note": "Teras ve güneş turu.",
          "proof": "output/sky-check.txt",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine"
        },
        {
          "status": "Var",
          "task": "Kadraj dışından gelen dolaylı ışığı göstermek",
          "note": "Renkli duvar ve engel deneyi.",
          "proof": "output/gi-check.txt",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/lumen-global-illumination-and-reflections-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Odaya hareketli spot ve nokta ışığı eklemek",
          "note": "Doğrudan ışık olarak tek güneş.",
          "proof": "ts/engine.ts",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Kendi malzeme efektini oyun projesinde tanımlamak",
          "note": "Özel yüzey programı oyun koduna açık değil.",
          "proof": "output/capabilities/README.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/designing-visuals-rendering-and-graphics-with-unreal-engine"
        }
      ]
    },
    {
      "name": "Dünya",
      "rows": [
        {
          "status": "Var",
          "task": "Rüzgârda hareket eden ve gölge veren orman kurmak",
          "note": "Tanınan bitki modelleriyle.",
          "proof": "output/wind-check.txt",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers"
        },
        {
          "status": "Kısmi",
          "task": "Tek seviyede nehir, göl ve deniz birleştirmek",
          "note": "Yüzeyler ayrı sahnelerde.",
          "proof": "output/water/README.md",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers"
        },
        {
          "status": "Kısmi",
          "task": "Araziyi üretip editörde şekillendirmek",
          "note": "Vadi çevrimdışı üretiliyor.",
          "proof": "output/valley/README.md",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers"
        },
        {
          "status": "Kısmi",
          "task": "Yakınlaşınca dünya hücrelerini yükleyip uzaklaşınca bırakmak",
          "note": "Yalnız yüzey ayrıntıları.",
          "proof": "output/streaming/README.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/world-partition-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Yoğun bir ağın yalnız gerekli geometri kümelerini diskten getirmek",
          "note": "Sabit LOD var. Sanallaştırılmış geometri akışı yok.",
          "proof": "output/static-lod/README.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-virtualized-geometry-in-unreal-engine"
        }
      ]
    },
    {
      "name": "Oynanış",
      "rows": [
        {
          "status": "Var",
          "task": "Sert cisimleri bir engele düşürüp durdurmak",
          "note": "Kutu, küre ve sabit zemin.",
          "proof": "output/physics/workshop/README.md",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers"
        },
        {
          "status": "Kısmi",
          "task": "Tuşlarla karakter yürütüp duvar boyunca kaymak",
          "note": "Tek eksen ve dönüşüm yazımı var. Karakter denetimi eksik.",
          "proof": "output/capabilities/README.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-systems-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Bir oyun karakterine engelin çevresinden yol buldurmak",
          "note": "Navigasyon sorgusu yok.",
          "proof": "ts/engine.ts",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-systems-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "İki oyuncunun hareketini ağda eşlemek",
          "note": "Çoğaltma altyapısı gösterilmedi.",
          "proof": "ARCHITECTURE.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-systems-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Oyun içinde odak alan menü ve gösterge kurmak",
          "note": "Panel yalnız native editörde.",
          "proof": "output/editor.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/umg-ui-designer-quick-start-guide-in-unreal-engine"
        }
      ]
    },
    {
      "name": "Hareket ve ses",
      "rows": [
        {
          "status": "Var",
          "task": "İskeletli modelin iki klibini yumuşak geçişle oynatmak",
          "note": "Turna üzerinde iki klip.",
          "proof": "output/transitions/README.md",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/unreal-engines-systems-and-workflows-overview-for-unity-developers"
        },
        {
          "status": "Var",
          "task": "Hareketli nesneye bağlı sesi konumlandırmak",
          "note": "Yön ve mesafe ölçüldü.",
          "proof": "output/sound/README.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/working-with-audio-in-unreal-engine"
        },
        {
          "status": "Kısmi",
          "task": "Hareket durumlarıyla klip geçişlerini yönetmek",
          "note": "Seçim elle oyun kodunda. Durum makinesi eksik.",
          "proof": "game/flight.ts",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/state-machines-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Özel parçacık efekti tasarlamak",
          "note": "Genel parçacık sistemi yok.",
          "proof": "output/capabilities/README.md",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/overview-of-niagara-effects-for-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Editörde çok kameralı film zaman çizelgesi hazırlamak",
          "note": "Kodla tek kamera rotası var.",
          "proof": "output/editor.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/cinematics-and-movie-making-in-unreal-engine"
        }
      ]
    },
    {
      "name": "Üretim araçları",
      "rows": [
        {
          "status": "Kısmi",
          "task": "Editörde nesne seçmek, taşımak, geri almak ve kaydetmek",
          "note": "Sahne önizleme ve ayar paneli var.",
          "proof": "output/editor.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/level-editor-modes-in-unreal-engine"
        },
        {
          "status": "Kısmi",
          "task": "Varlığı içe aktarmak, bağımlılıklarını görmek ve yeniden aktarmak",
          "note": "Dosya yükleniyor. Varlık tarayıcısı eksik.",
          "proof": "src/load.rs",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/working-with-content-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Görsel düğümlerle tekrar kullanılabilir davranış kurmak",
          "note": "Oyun mantığı TypeScript ile yazılıyor.",
          "proof": "ts/engine.ts",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/overview-of-blueprints-visual-scripting-in-unreal-engine"
        },
        {
          "status": "Eksik",
          "task": "Ajanın MCP ile açık sahneyi sorgulaması",
          "note": "Yerel çalışma belgeleri var. Luma MCP sunucusu bulunamadı.",
          "proof": "AGENTS.md",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/unreal-mcp-in-unreal-editor"
        },
        {
          "status": "Eksik",
          "task": "Editör içeriğini kodla topluca değiştirip kaydetmek",
          "note": "Oyun komutları editör otomasyonu sağlamıyor.",
          "proof": "ARCHITECTURE.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/scripting-the-unreal-editor-using-python"
        }
      ]
    },
    {
      "name": "Ölçüm ve teslim",
      "rows": [
        {
          "status": "Var",
          "task": "Mac için bağımsız yerel oyuncu paketi oluşturmak",
          "note": "Yerel imza. Mağaza dağıtımı kapsam dışında.",
          "proof": "scripts/package-macos.mjs",
          "url": "https://dev.epicgames.com/documentation/unreal-engine/packaging-your-project"
        },
        {
          "status": "Var",
          "task": "GPU aşamalarını kare bazında ölçmek",
          "note": "Geometri, su, ışık ve görüntü işlemleri.",
          "proof": "output/water/stages.tsv",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content"
        },
        {
          "status": "Var",
          "task": "Kamera rotasını tekrar oynatıp görüntü farkı çıkarmak",
          "note": "İki hedefte eşlenen kareler.",
          "proof": "output/platform/report.txt",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content"
        },
        {
          "status": "Kısmi",
          "task": "Yükleme takılmasını CPU ve GPU izinde ilişkilendirmek",
          "note": "Toplu yükleme ve GPU süreleri ayrı.",
          "proof": "output/load-check.txt",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content"
        },
        {
          "status": "Eksik",
          "task": "Dağıtımdaki çökmeleri simgeli hata raporunda birleştirmek",
          "note": "Birleşik çökme raporu kanıtı yok.",
          "proof": "ARCHITECTURE.md",
          "url": "https://dev.epicgames.com/documentation/en-us/unreal-engine/testing-and-optimizing-your-content"
        }
      ]
    }
  ],
  "stats": [
    {
      "scene": "main",
      "name": "Küp ve küre",
      "mean": 10.147870305555552,
      "fps": 98.54284395540019,
      "p95": 12.363667,
      "p99": 13.578084,
      "within": 540,
      "cut": 0,
      "tours": [
        10.078896266666666,
        9.916043322222226,
        10.448671327777777
      ]
    },
    {
      "scene": "lantern",
      "name": "Fener",
      "mean": 8.452194996296297,
      "fps": 118.31246208093805,
      "p95": 10.352042,
      "p99": 12.468375,
      "within": 540,
      "cut": 0,
      "tours": [
        8.765456249999998,
        8.389770644444445,
        8.201358094444446
      ]
    },
    {
      "scene": "car",
      "name": "Otomobil",
      "mean": 11.500021905555561,
      "fps": 86.95635610197478,
      "p95": 15.804,
      "p99": 17.520875,
      "within": 531,
      "cut": 0,
      "tours": [
        11.278210399999999,
        11.250149311111116,
        11.971706005555555
      ]
    },
    {
      "scene": "physics",
      "name": "Fizik Atölyesi",
      "mean": 14.179862807407396,
      "fps": 70.52254408819891,
      "p95": 17.390958,
      "p99": 18.698583,
      "within": 507,
      "cut": 4.164758107824385,
      "tours": [
        14.159037788888885,
        14.079703,
        14.300847633333335
      ]
    },
    {
      "scene": "valley",
      "name": "Dağ Vadisi",
      "mean": 22.39934747037037,
      "fps": 44.644157662306455,
      "p95": 28.439667,
      "p99": 32.143667,
      "within": 4,
      "cut": 41.39640711451836,
      "tours": [
        22.876845188888886,
        21.728807127777777,
        22.59239009444445
      ]
    },
    {
      "scene": "lake",
      "name": "Orman Gölü",
      "mean": 22.97569614814817,
      "fps": 43.524252477572894,
      "p95": 26.704292,
      "p99": 44.772,
      "within": 0,
      "cut": 37.588060126564415,
      "tours": [
        23.71697402222223,
        22.375206527777777,
        22.834907894444445
      ]
    },
    {
      "scene": "flight",
      "name": "Turna Göleti",
      "mean": 29.92142938888888,
      "fps": 33.420863254993534,
      "p95": 32.458125,
      "p99": 34.374583,
      "within": 0,
      "cut": 48.65178852239103,
      "tours": [
        29.44283106666664,
        30.143594633333347,
        30.177862466666646
      ]
    },
    {
      "scene": "river",
      "name": "Orman Nehri",
      "mean": 23.836567837037048,
      "fps": 41.95234846042763,
      "p95": 33.425625,
      "p99": 37.643125,
      "within": 12,
      "cut": 50.138055259500256,
      "tours": [
        23.425789872222232,
        24.030620599999995,
        24.053293038888896
      ]
    },
    {
      "scene": "sea",
      "name": "Ege Koyu",
      "mean": 22.058328227777775,
      "fps": 45.3343512560808,
      "p95": 28.397541,
      "p99": 30.569708,
      "within": 21,
      "cut": 41.30947230020139,
      "tours": [
        21.542767088888883,
        22.337662488888892,
        22.29455510555556
      ]
    },
    {
      "scene": "ocean",
      "name": "Açık Okyanus",
      "mean": 7.854070672222216,
      "fps": 127.32251105617591,
      "p95": 9.542708,
      "p99": 10.566709,
      "within": 540,
      "cut": 0,
      "tours": [
        7.919181711111112,
        7.712513366666665,
        7.930516938888887
      ]
    }
  ],
  "totals": [
    10,
    8,
    12
  ],
  "states": [
    "Var",
    "Kısmi",
    "Eksik"
  ]
}
