// 15.12.2026 · U01 sonundaki sürüm. Sabit karşılaştırma örneklemi, görev veya öncelik listesi değil.
// Her satır tek sonuç. "Var" yalnız bu sınırdaki işin kanıtına dayanır.
const epic = 'https://dev.epicgames.com/documentation/en-us/unreal-engine/'
const systems = 'unreal-engines-systems-and-workflows-overview-for-unity-developers'
const docs = page => {
  const useCanonical = [systems, 'unreal-mcp-in-unreal-editor', 'packaging-your-project',
    'state-machines-in-unreal-engine', 'overview-of-niagara-effects-for-unreal-engine'].includes(page)
  return (useCanonical ? 'https://dev.epicgames.com/documentation/unreal-engine/' : epic) + page
}
const graphics = 'designing-visuals-rendering-and-graphics-with-unreal-engine'
const game = 'gameplay-systems-in-unreal-engine'
const test = 'testing-and-optimizing-your-content'
const content = 'working-with-content-in-unreal-engine'
const api = 'ts/engine.ts'
const catalog = 'output/capabilities/README.md'
const arch = 'ARCHITECTURE.md'
export const areas = [
  ['Işık ve malzeme', [
    ['Var','Modeli metalik ve pürüzlü yüzeylerle göstermek','Fenerde hazır malzemeler.','output/lantern.png',graphics],
    ['Var','Güneşi değiştirip atmosfer ve gölgeleri izlemek','Teras ve güneş turu.','output/sky-check.txt',graphics],
    ['Var','Kadraj dışından gelen dolaylı ışığı göstermek','Renkli duvar ve engel deneyi.','output/gi-check.txt','lumen-global-illumination-and-reflections-in-unreal-engine'],
    ['Eksik','Odaya hareketli spot ve nokta ışığı eklemek','Doğrudan ışık olarak tek güneş.',api,graphics],
    ['Eksik','Kendi malzeme efektini oyun projesinde tanımlamak','Özel yüzey programı oyun koduna açık değil.',catalog,graphics],
  ]],
  ['Dünya', [
    ['Var','Rüzgârda hareket eden ve gölge veren orman kurmak','Tanınan bitki modelleriyle.','output/wind-check.txt',systems],
    ['Kısmi','Tek seviyede nehir, göl ve deniz birleştirmek','Yüzeyler ayrı sahnelerde.','output/water/README.md',systems],
    ['Kısmi','Araziyi üretip editörde şekillendirmek','Vadi çevrimdışı üretiliyor.','output/valley/README.md',systems],
    ['Kısmi','Yakınlaşınca dünya hücrelerini yükleyip uzaklaşınca bırakmak','Yalnız yüzey ayrıntıları.','output/streaming/README.md','world-partition-in-unreal-engine'],
    ['Eksik','Yoğun bir ağın yalnız gerekli geometri kümelerini diskten getirmek','Sabit LOD var. Sanallaştırılmış geometri akışı yok.','output/static-lod/README.md','nanite-virtualized-geometry-in-unreal-engine'],
  ]],
  ['Oynanış', [
    ['Var','Sert cisimleri bir engele düşürüp durdurmak','Kutu, küre ve sabit zemin.','output/physics/workshop/README.md',systems],
    ['Kısmi','Tuşlarla karakter yürütüp duvar boyunca kaymak','Tek eksen ve dönüşüm yazımı var. Karakter denetimi eksik.',catalog,game],
    ['Eksik','Bir oyun karakterine engelin çevresinden yol buldurmak','Navigasyon sorgusu yok.',api,game],
    ['Eksik','İki oyuncunun hareketini ağda eşlemek','Çoğaltma altyapısı gösterilmedi.',arch,game],
    ['Eksik','Oyun içinde odak alan menü ve gösterge kurmak','Panel yalnız native editörde.','output/editor.md','umg-ui-designer-quick-start-guide-in-unreal-engine'],
  ]],
  ['Hareket ve ses', [
    ['Var','İskeletli modelin iki klibini yumuşak geçişle oynatmak','Turna üzerinde iki klip.','output/transitions/README.md',systems],
    ['Var','Hareketli nesneye bağlı sesi konumlandırmak','Yön ve mesafe ölçüldü.','output/sound/README.md','working-with-audio-in-unreal-engine'],
    ['Kısmi','Hareket durumlarıyla klip geçişlerini yönetmek','Seçim elle oyun kodunda. Durum makinesi eksik.','game/flight.ts','state-machines-in-unreal-engine'],
    ['Eksik','Özel parçacık efekti tasarlamak','Genel parçacık sistemi yok.',catalog,'overview-of-niagara-effects-for-unreal-engine'],
    ['Eksik','Editörde çok kameralı film zaman çizelgesi hazırlamak','Kodla tek kamera rotası var.','output/editor.md','cinematics-and-movie-making-in-unreal-engine'],
  ]],
  ['Üretim araçları', [
    ['Kısmi','Editörde nesne seçmek, taşımak, geri almak ve kaydetmek','Sahne önizleme ve ayar paneli var.','output/editor.md','level-editor-modes-in-unreal-engine'],
    ['Kısmi','Varlığı içe aktarmak, bağımlılıklarını görmek ve yeniden aktarmak','Dosya yükleniyor. Varlık tarayıcısı eksik.','src/load.rs',content],
    ['Eksik','Görsel düğümlerle tekrar kullanılabilir davranış kurmak','Oyun mantığı TypeScript ile yazılıyor.',api,'overview-of-blueprints-visual-scripting-in-unreal-engine'],
    ['Eksik','Ajanın MCP ile açık sahneyi sorgulaması','Yerel çalışma belgeleri var. Luma MCP sunucusu bulunamadı.','AGENTS.md','unreal-mcp-in-unreal-editor'],
    ['Eksik','Editör içeriğini kodla topluca değiştirip kaydetmek','Oyun komutları editör otomasyonu sağlamıyor.',arch,'scripting-the-unreal-editor-using-python'],
  ]],
  ['Ölçüm ve teslim', [
    ['Var','Mac için bağımsız yerel oyuncu paketi oluşturmak','Yerel imza. Mağaza dağıtımı kapsam dışında.','scripts/package-macos.mjs','packaging-your-project'],
    ['Var','GPU aşamalarını kare bazında ölçmek','Geometri, su, ışık ve görüntü işlemleri.','output/water/stages.tsv',test],
    ['Var','Kamera rotasını tekrar oynatıp görüntü farkı çıkarmak','İki hedefte eşlenen kareler.','output/platform/report.txt',test],
    ['Kısmi','Yükleme takılmasını CPU ve GPU izinde ilişkilendirmek','Toplu yükleme ve GPU süreleri ayrı.','output/load-check.txt',test],
    ['Eksik','Dağıtımdaki çökmeleri simgeli hata raporunda birleştirmek','Birleşik çökme raporu kanıtı yok.',arch,test],
  ]],
].map(([name, rows]) => ({ name, rows: rows.map(([status, task, note, proof, source]) =>
  ({ status, task, note: note.trim(), proof, url: docs(source) })) }))
