// U04 · Geçit. Sağ el koordinatları, +Y yukarı, +Z ileri, birim metre.
// Geometri ve yürüyüş örnekleri aynı dinlenme pozundan üretilir.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import {
  AnimationMixer, Box3, BufferGeometry, CatmullRomCurve3, Color, Euler,
  Float32BufferAttribute, Matrix4, Quaternion, TubeGeometry, Vector3,
} from 'three'
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js'

const { abs, cos, max, min, PI, sin, sqrt } = Math
const tau = PI * 2
const v = (x, y, z) => new Vector3(x, y, z)
const q = (x, y = 0, z = 0) => new Quaternion().setFromEuler(new Euler(x, y, z, 'YXZ'))
const mix = (a, b, t) => a + (b - a) * t
function smooth(x, a, b) {
  const t = min(1, max(0, (x - a) / (b - a)))
  return t * t * (3 - 2 * t)
}

// Düz duran bağlama pozunda bütün eklem dönüşleri birim kuaterniyondur.
const joints = []
function joint(name, parent, x, y, z) {
  const p = v(x, y, z)
  const local = parent === null ? p : p.clone().sub(joints[parent].p)
  return joints.push({ name, parent, p, local }) - 1
}
const ankle = .098, shin = .446, thigh = .444
const heel = -.088, toe = .192, soleMid = (toe + heel) / 2
const hip = shin + thigh + ankle
const root = joint('Ground', null, 0, 0, 0)
const hips = joint('Pelvis', root, 0, hip, 0)
const trunk = joint('Spine', hips, 0, 1.119, 0)
const neck = joint('Head', trunk, 0, 1.527, .019)
const pack = joint('Rucksack', trunk, 0, 1.389, -.12)
const limbs = [-1, 1].map(d => {
  const prefix = d === 1 ? 'L_' : 'R_'
  const leg = joint(prefix + 'Hip', hips, d * .093, hip, 0)
  const knee = joint(prefix + 'Knee', leg, d * .093, shin + ankle, 0)
  // Yürüyüşten duruşa geçerken yere değen burun dönme merkezi olarak kalır.
  const boot = joint(prefix + 'Boot', root, d * .093, 0, toe)
  const arm = joint(prefix + 'Shoulder', trunk, d * .209, 1.451, 0)
  const elbow = joint(prefix + 'Elbow', arm, d * .23, 1.151, 0)
  const wrist = joint(prefix + 'Wrist', elbow, d * .231, .893, 0)
  return { d, leg, knee, boot, arm, elbow, wrist }
})

// Renk ve dikiş çeşitliliği çizim sayısını artırmasın. Dört yüzeyde de
// doğrusal COLOR_0, opak üçgenler ve en çok iki etkin ağırlık kullanılır.
const materials = [], groups = []
function surface(name, roughnessFactor, metallicFactor) {
  const g = { xyz: [], colors: [], joints: [], weights: [], indices: [] }
  materials.push({ name, pbrMetallicRoughness: { roughnessFactor, metallicFactor } })
  groups.push(g)
  return hex => ({ g, tint: new Color(hex).toArray().map(x => Math.round(255 * x)) })
}
const fabric = surface('Ripstop', .78, 0)
const trim = surface('Leather and rubber', .48, .025)
const alloy = surface('Anodized fittings', .32, .74)
const mirror = surface('Polarized goggles', .135, .54)
const orange = fabric(0xed6422), saffron = fabric(0xff932c), burnt = fabric(0xb63816)
const trouser = fabric(0x354454), patch = fabric(0x495c69), charcoal = fabric(0x222f3d)
const spruce = fabric(0x17515a), marine = fabric(0x246b73), mist = fabric(0x81aaa3)
const tape = fabric(0x182934), piping = fabric(0xf1e0b4), cord = trim(0xf5ad3c)
const rubber = trim(0x17202a), leather = trim(0x83462e), tan = trim(0xab613a)
const silver = alloy(0xc4d2d0), brass = alloy(0xe9a552), visor = mirror(0x153444)

const blend = (lo, hi, a, b) => p => [lo, hi, smooth(p.y, a, b)]
const torso = blend(hips, trunk, 1.02, 1.22)
function vertex({ g, tint }, binding, p) {
  const [j, h = 0, w = 0] = typeof binding === 'number' ? [binding] : binding(p)
  g.xyz.push(...p.toArray())
  g.joints.push(j, h, 0, 0)
  g.weights.push(1 - w, w, 0, 0)
  g.colors.push(...tint, 255)
}

// Yükseklik kesitleri [y, yarı genişlik, yarı derinlik, merkez z, merkez x].
// Kumaşta yumuşak kıvrımlar, çanta ve botta daha köşeli bir süperelips.
const power = (x, p) => Math.sign(x) * abs(x) ** p
function loft(mat, bind, x, rows, shape = 1, n = 20, fold = 0) {
  const { xyz, indices } = mat.g
  const first = xyz.length / 3
  for (const [i, [y, rx, rz, z = 0, offset = 0]] of rows.entries()) {
    for (let k = 0; k < n; k++) {
      const a = tau * k / n
      const wrinkle = fold * (.62 * sin(a * 3 + i * 1.33) + .38 * sin(a * 5 - i * 2))
      const p = v(x + offset + (rx + wrinkle) * power(sin(a), shape),
        y + wrinkle * 1.35, z + (rz + wrinkle) * power(cos(a), shape))
      vertex(mat, bind, p)
      if (i) {
        const a = first + (i - 1) * n + k, b = first + (i - 1) * n + (k + 1) % n
        indices.push(a, b, a + n, b, b + n, a + n)
      }
    }
  }
  for (const i of [0, rows.length - 1]) {
    const [y, , , z = 0, offset = 0] = rows[i]
    const center = xyz.length / 3
    vertex(mat, bind, v(x + offset, y, z))
    for (let k = 0; k < n; k++) {
      const a = first + i * n + k, b = first + i * n + (k + 1) % n
      if (i) indices.push(center, a, b)
      else indices.push(center, b, a)
    }
  }
}

function pad(mat, bind, x, y, z, w, h, depth, shape = .46, n = 12) {
  const edge = min(.27 * h, .19 * w, .19 * depth)
  loft(mat, bind, x, [[y - h/2, w/2 - edge, depth/2 - edge, z],
    [y - h/2 + edge, w/2, depth/2, z], [y + h/2 - edge, w/2, depth/2, z],
    [y + h/2, w/2 - edge, depth/2 - edge, z]], shape, n)
}

function seam(mat, bind, r, points, closed = false) {
  const path = new CatmullRomCurve3(points.map(a => v(...a)), closed)
  const geo = new TubeGeometry(path, (points.length - 1) * 3, r, 6, closed)
  const base = mat.g.xyz.length / 3
  for (let i = 0; i < geo.attributes.position.count; i++) {
    vertex(mat, bind, new Vector3().fromBufferAttribute(geo.attributes.position, i))
  }
  for (const index of geo.index.array) mat.g.indices.push(base + index)
}

// Omuzdan aşağı kıvrılan geniş dokuma kayış. Her düğümde kesit yüzeye teğet.
function strap(mat, bind, w, points) {
  const path = new CatmullRomCurve3(points.map(a => v(...a)))
  const base = mat.g.xyz.length / 3
  const n = points.length * 3
  for (let i = 0; i <= n; i++) {
    const tangent = path.getTangent(i/n)
    const side = v(1, 0, 0).cross(tangent).normalize()
    const across = tangent.clone().cross(side)
    for (const [x, z] of [[1, 1], [-1, 1], [-1, -1], [1, -1]]) {
      vertex(mat, bind, path.getPoint(i/n).addScaledVector(side, z * .006).addScaledVector(across, x * w/2))
    }
    if (i) for (let k = 0; k < 4; k++) {
      const a = base + 4 * (i - 1) + k, b = base + 4 * (i - 1) + (k + 1) % 4
      mat.g.indices.push(a, a + 4, b, b, a + 4, b + 4)
    }
  }
}

// Parka. Belde büzülür, omuzların altında hafif genişler.
loft(trouser, hips, 0, [[.891,.116,.075],[.933,.173,.105,-.008],[1.02,.16,.1],[1.064,.141,.092]], .87)
loft(orange, torso, 0, [
  [.971,.162,.11], [.983,.188,.126], [1.014,.194,.125], [1.043,.175,.114],
  [1.07,.178,.117], [1.101,.169,.113], [1.13,.172,.115], [1.183,.16,.111],
  [1.275,.175,.119,.006], [1.349,.194,.125,.012], [1.433,.203,.122,.01],
  [1.475,.197,.11,.006], [1.504,.151,.09,.007], [1.518,.1,.08,.007],
], .83, 32, .0033)
loft(burnt, hips, 0, [[.961,.172,.114],[.965,.182,.119],[.982,.189,.125],[.985,.187,.124]], .85, 32)
loft(tape, torso, 0, [[1.047,.177,.12],[1.055,.185,.123],[1.096,.181,.122],[1.1,.172,.12]], .8, 28)
pad(rubber, torso, 0,1.074,.125,.09,.055,.024)
pad(silver, torso, 0,1.074,.139,.047,.034,.009)
pad(rubber, torso, 0,1.074,.143,.028,.019,.009)
const zip = [[0,.973,.125],[0,1.03,.122],[0,1.165,.113],[0,1.311,.133],[0,1.415,.14],[0,1.51,.115]]
seam(burnt, torso, .009, zip)
seam(rubber, torso, .0045, zip.map(([x,y,z]) => [x,y,z + .006]))
pad(brass, trunk, 0,1.436,.149,.018,.043,.011)
pad(tape, trunk, 0,1.345,.142,.237,.025,.013)
pad(rubber, trunk, .027,1.345,.153,.052,.035,.014)
pad(silver, trunk, .024,1.345,.159,.013,.028,.009)
for (const d of [-1,1]) {
  seam(burnt, torso, .006, [[d*.074,1.117,.109],[d*.101,1.157,.095],[d*.152,1.238,.069]])
  pad(brass, torso, d*.15,1.236,.073,.012,.033,.012)
  strap(tape, torso, .047, [[d*.128,1.062,.092],[d*.144,1.208,.093],[d*.12,1.362,.132],
    [d*.139,1.467,.108],[d*.154,1.515,-.006],[d*.135,1.472,-.114],[d*.119,1.316,-.14]])
  pad(rubber, trunk, d*.125,1.307,.127,.061,.049,.023)
  pad(mist, trunk, d*.125,1.305,.138,.044,.013,.008)
}

// Başlık, boyun körüğü, çevresi contalı tek parça koyu gözlük ve çene koruyucu.
loft(burnt, trunk, 0, [[1.441,.103,.093,.015],[1.485,.15,.14,.011],
  [1.521,.16,.154,.009],[1.553,.145,.149,.008],[1.564,.112,.126,.012]], .93, 28, .004)
loft(saffron, neck, 0, [[1.505,.105,.11,.019],[1.559,.141,.131,.018],
  [1.624,.15,.151,.013],[1.694,.145,.153,.01],[1.74,.124,.139,.006],
  [1.775,.08,.096,.004],[1.791,.041,.052],[1.795,.011,.015]], .94, 32, .0022)
loft(orange, neck, 0, [[1.548,.123,.127,.011],[1.587,.147,.145,.005],
  [1.642,.153,.151,.002],[1.702,.145,.153,.003],[1.723,.129,.141,.004]], .95, 32)
loft(tape, neck, 0, [[1.512,.061,.048,.111],[1.563,.105,.079,.101],
  [1.632,.125,.089,.1],[1.694,.111,.075,.105],[1.722,.093,.061,.104]], .79, 28)
loft(rubber, neck, 0, [[1.59,.081,.043,.148],[1.602,.112,.058,.143],
  [1.64,.126,.068,.136],[1.689,.119,.059,.134],[1.706,.092,.045,.129]], .71, 28)
loft(visor, neck, 0, [[1.604,.085,.037,.153],[1.615,.109,.052,.149],
  [1.646,.116,.064,.146],[1.679,.112,.057,.142],[1.693,.095,.04,.144]], .74, 32)
loft(burnt, neck, 0, [[1.511,.098,.046,.116],[1.536,.109,.055,.127],
  [1.577,.112,.061,.123],[1.587,.103,.058,.121]], .83, 24, .002)
for (const d of [-1,1]) {
  seam(burnt, neck, .0035, [[d*.097,1.556,-.098],[d*.101,1.628,-.117],[d*.085,1.732,-.111],
    [d*.06,1.777,-.06],[d*.047,1.789,.017],[d*.068,1.754,.119],[d*.102,1.703,.132]])
  pad(rubber, neck, d*.131,1.648,.065,.027,.063,.085,.7)
  pad(silver, neck, d*.145,1.65,.067,.011,.032,.034,.91)
  seam(tape, trunk, .004, [[d*.067,1.518,.149],[d*.061,1.486,.146],[d*.071,1.433,.149]])
  pad(brass, trunk, d*.071,1.435,.149,.009,.021,.008)
}

// Teknik çanta. Ana hazne, körüklü dış cep, üst kapak ve iki yan göz.
loft(spruce, pack, 0, [[1.015,.121,.058,-.173],[1.029,.155,.083,-.18],[1.079,.172,.091,-.18],
  [1.257,.17,.094,-.182],[1.403,.168,.093,-.178],[1.469,.146,.077,-.17],
  [1.484,.109,.048,-.167]], .49, 28, .0019)
pad(charcoal, pack, 0,1.077,-.207,.323,.11,.144,.49,20)
pad(marine, pack, 0,1.228,-.267,.27,.222,.066,.48,24)
pad(spruce, pack, 0,1.235,-.289,.242,.173,.036,.53,20)
pad(tape, pack, 0,1.4,-.213,.344,.084,.153,.48,24)
pad(marine, pack, 0,1.443,-.198,.355,.111,.189,.51,28)
pad(mist, pack, 0,1.466,-.201,.343,.056,.192,.59,24)
pad(marine, pack, 0,1.474,-.197,.34,.05,.194,.57,24)
seam(tape, pack, .01, [[-.055,1.47,-.193],[-.05,1.529,-.194],[0,1.542,-.194],[.05,1.529,-.194],[.055,1.47,-.193]])
seam(tape, pack, .004, [[-.12,1.156,-.302],[-.126,1.27,-.301],[-.109,1.308,-.3],[0,1.316,-.303],
  [.109,1.308,-.3],[.126,1.27,-.301],[.12,1.156,-.302]])
// Dokuma dağ arması.
pad(tan, pack, 0,1.246,-.309,.09,.072,.012,.65,16)
seam(piping, pack, .0035, [[-.032,1.229,-.317],[-.007,1.262,-.317],[.009,1.242,-.317],[.02,1.253,-.317],[.032,1.229,-.317]])
pad(piping, pack, 0,1.171,-.309,.084,.012,.007)
for (const d of [-1,1]) {
  const x = .093 * d
  strap(tape, pack, .028, [[x,1.118,-.282],[x,1.165,-.306],[x,1.306,-.309],
    [x,1.378,-.293],[x,1.466,-.295],[x,1.503,-.236],[x,1.477,-.104]])
  pad(rubber, pack, x,1.352,-.305,.048,.052,.019)
  pad(silver, pack, x,1.356,-.315,.033,.032,.008)
  pad(tape, pack, x,1.356,-.32,.021,.017,.008)
  pad(tan, pack, x,1.133,-.3,.038,.036,.015)
  pad(marine, pack, d*.164,1.191,-.184,.072,.202,.145,.63,16)
  pad(spruce, pack, d*.167,1.205,-.182,.078,.043,.15,.61,16)
  if (d === 1) {
    loft(silver, pack, .167, [[1.267,.027,.03,-.192],[1.274,.034,.044,-.192],
      [1.347,.034,.044,-.192],[1.363,.02,.023,-.192]], .95, 16)
    pad(rubber, pack, .167,1.373,-.192,.047,.024,.053,.96,16)
  } else {
    pad(tan, pack, -.165,1.28,-.182,.077,.05,.141,.6)
    pad(brass, pack, -.2,1.274,-.182,.009,.013,.013,.9)
  }
}

// Manşet, iç eldiven, başparmak, eklem takviyeleri ve dağ botları.
for (const { d, leg, knee, boot, arm, elbow, wrist } of limbs) {
  const x = d * .093, a = d * .23
  const sleeve = p => p.y > 1.31 ? [arm, trunk, .42 * smooth(p.y, 1.41, 1.531)]
    : p.y < 1 ? [wrist, elbow, smooth(p.y, .872, .942)] : [elbow, arm, smooth(p.y, 1.093, 1.207)]
  loft(orange, sleeve, a, [[.913,.053,.056],[.945,.064,.063],[.973,.06,.064],
    [.993,.067,.07],[1.039,.067,.074],[1.085,.066,.076],[1.112,.072,.076],
    [1.137,.063,.068],[1.167,.074,.073],[1.204,.066,.075],[1.253,.071,.076],
    [1.348,.075,.085,0,-.005*d],[1.41,.078,.092,0,-.013*d],
    [1.462,.076,.082,0,-.02*d],[1.495,.063,.067,0,-.024*d],
    [1.512,.04,.053,0,-.032*d],[1.517,.016,.02,0,-.034*d]], .93, 22, .003)
  loft(saffron, sleeve, a, [[1.361,.078,.087,0,-.006*d],[1.372,.08,.089,0,-.008*d],
    [1.414,.081,.094,0,-.012*d],[1.46,.079,.087,0,-.02*d],[1.49,.07,.074,0,-.026*d],
    [1.512,.052,.054,0,-.028*d],[1.519,.02,.027,0,-.031*d]], .94, 24)
  loft(burnt, sleeve, a, [[1.302,.075,.085],[1.31,.077,.086],[1.326,.076,.086],[1.329,.074,.083]], .93)
  if (d === 1) {
    pad(charcoal, arm, .303,1.287,.005,.016,.082,.087,.73)
    pad(piping, arm, .312,1.304,.006,.006,.011,.058)
    pad(saffron, arm, .312,1.28,.006,.006,.019,.057)
  }
  loft(burnt, sleeve, a, [[1.076,.037,.026,-.046],[1.105,.056,.035,-.046],
    [1.159,.059,.035,-.047],[1.21,.048,.034,-.043],[1.226,.031,.025,-.045]], .8, 16)
  loft(charcoal, sleeve, a, [[.883,.049,.05],[.898,.055,.056],[.94,.064,.063],[.952,.062,.058]], .94)
  loft(rubber, sleeve, a, [[.897,.053,.055],[.904,.059,.06],[.924,.063,.063],[.929,.059,.061]], .89)
  if (d === -1) {
    pad(silver, wrist, a-.059,.913,0,.023,.046,.054,.64)
    pad(visor, wrist, a-.072,.913,0,.009,.036,.042,.8)
  }
  loft(rubber, wrist, a, [[.74,.015,.026,.01],[.754,.035,.049,.009],[.791,.04,.056,.007],
    [.838,.037,.054],[.857,.036,.049],[.888,.037,.04],[.913,.043,.044]], .79, 16)
  for (let k = 0; k < 4; k++) {
    const dz = .043 - k*.024
    pad(charcoal, wrist, a+.026*d,.78 + .004*k,dz,.035,.069-.004*k,.026,.73,10)
  }
  pad(leather, wrist, a+.031*d,.829,0,.024,.058,.094,.67,12)
  loft(rubber, wrist, a - d*.028, [[.781,.011,.013,.056],[.798,.018,.022,.056],
    [.834,.019,.028,.045],[.861,.012,.014,.025]], .88, 12)

  const pants = p => p.y > .72 ? [leg, hips, smooth(p.y,.865,1.017)]
    : p.y < .34 ? [boot, knee, smooth(p.y,.131,.245)] : [knee, leg, smooth(p.y,.466,.631)]
  loft(trouser, pants, x, [[.159,.061,.068],[.21,.062,.064],[.233,.074,.08],
    [.253,.07,.076],[.276,.073,.079],[.32,.068,.075,-.007],[.399,.077,.085,-.013],
    [.453,.074,.082,-.006],[.49,.068,.075],[.525,.076,.086,.004],[.559,.074,.083,.004],
    [.598,.083,.088],[.626,.079,.091],[.685,.088,.099],[.802,.094,.111,-.006],
    [.911,.099,.115,-.006],[.981,.094,.102],[1.018,.076,.087]], .95, 22, .0034)
  // Fırçalı dizlik, yan cep kapağı ve paça.
  loft(patch, pants, x, [[.449,.041,.03,.044],[.478,.065,.042,.044],
    [.52,.072,.052,.047],[.569,.072,.051,.045],[.602,.063,.049,.044],[.629,.045,.038,.04]], .78, 16)
  for (const y of [.492,.514]) pad(charcoal, pants, x,y,.092,.087,.008,.01,.59)
  pad(charcoal, leg, d*.175,.762,-.013,.062,.174,.161,.64,16)
  pad(patch, leg, d*.179,.82,-.012,.062,.065,.166,.69,16)
  pad(tan, leg, d*.21,.802,-.012,.01,.062,.032,.55)
  loft(charcoal, pants, x, [[.149,.069,.075],[.181,.076,.083],[.223,.078,.086],
    [.243,.075,.081],[.251,.069,.075]], .89, 18)
  loft(tape, pants, x, [[.19,.077,.084],[.196,.08,.086],[.216,.08,.086],[.222,.077,.084]], .9)
  // Tabanın ön ve arka uçları yere basarken dönme noktasıdır.
  loft(rubber, boot, x, [[0,.056,(toe-heel)/2,soleMid],[.009,.065,.141,soleMid],
    [.027,.067,.142,soleMid],[.036,.066,.14,soleMid]], .55, 24)
  loft(tan, boot, x, [[.029,.066,.141,soleMid],[.036,.068,.141,soleMid],[.047,.066,.137,soleMid]], .56, 24)
  loft(leather, boot, x, [[.04,.066,.137,soleMid],[.063,.064,.136,.05],
    [.084,.064,.123,.04],[.105,.061,.097,.023],[.134,.061,.077,.008],
    [.189,.063,.072],[.207,.059,.067]], .62, 24)
  loft(rubber, boot, x, [[.041,.058,.066,.127],[.054,.063,.065,.127],
    [.079,.059,.061,.122],[.091,.052,.037,.119]], .7, 20)
  pad(rubber, boot, x,.081,-.063,.115,.086,.069,.58,16)
  for (let i=0; i<4; i++) {
    const y = .096 + i*.016, z = [.137,.107,.089,.079][i]
    seam(cord, boot, .0037, [[x-.043,y,z-.012],[x,y+.004,z],[x+.043,y,z-.012]])
    for (const s of [-1,1]) pad(brass, boot, x+.045*s,y,z-.013,.012,.012,.013,.83,8)
  }
  pad(tan, boot, x,.154,-.073,.023,.084,.019)
  pad(piping, boot, x,.145,-.083,.023,.015,.005)
}

// Saat, ileri hareketin gerçekleşen mesafesiyle sürülebilir. İki adım bir çevrimdir.
const stride = 1.6
function target(d, t, walking) {
  const out = q(0, d * (walking ? .045 : .11))
  if (!walking) return { p: v(d*.113, ankle, .025*d), r: out }
  // Duruş boyunca taban zeminde sabit. İlk temas topukta, son itiş burunda.
  const swing = min(1, max(0, (t - .60) / .40))
  const blend = smooth(swing,0,1)
  const z = .388 + stride * (blend - t)
  const foot = v(d*(.077 + .017 * sin(PI*swing)**2), 0, z)
  const pitch = -.24 * (1 - smooth(t,0,.088)) + .82 * smooth(t,.356,.638) - 1.06 * smooth(t,.67,.953)
  const pivot = t < .2 ? heel : mix(toe, heel, smooth(t,.692,.898))
  const tip = v(0,0,pivot).applyQuaternion(out)
  const r = out.clone().multiply(q(pitch))
  const p = foot.add(tip).add(v(0,ankle,-pivot).applyQuaternion(r))
  p.y += (.105 - .037*swing) * sin(PI*swing)**2
  return { p, r }
}

// İki bağlantılı ters kinematik. Diz, ayak yönünde ve hafif dışa bakar.
const down = v(0,-1,0)
function pose(t, walking, greeting) {
  const angle = tau * t
  const weight = sin(angle - .32)
  const twist = cos(angle + .11)
  const bob = cos(2*angle - .23)
  const breath = sin(angle) - .16 * sin(2*angle)
  const translations = new Map(), rotations = new Map()
  const p = walking ? v(.033*weight, .945 - .033*bob, -.005*sin(2*angle))
    : v(.009 + .006*sin(angle - .4),.971 + .002*breath, -.004)
  const pelvis = walking ? q(.027,-.121*twist,-.044*weight)
    : q(.009,-.019 + .011*cos(angle),-.015)
  translations.set(hips,p)
  rotations.set(hips,pelvis)
  const chest = walking ? q(.097 + .015*cos(2*angle-.88),.106*cos(angle-.24),-.026*weight)
    : q(.029 - .012*breath,.024+.015*sin(angle+.6),.009*cos(angle))
  rotations.set(trunk,pelvis.clone().invert().multiply(chest))
  rotations.set(neck, chest.clone().invert().multiply(walking
    ? q(.024 + .015*cos(2*angle - 1.5), .032*cos(angle-.56), -.013*weight)
    : q(.015 - .018*sin(angle-.65), .037+.063*sin(angle-.77),.014*sin(angle+.8))))
  rotations.set(pack, walking ? q(.022*sin(2*angle-.9),.019*sin(angle),.013*sin(angle-.9))
    : q(.006*sin(angle-.31)))
  for (const {d,leg,knee,boot,arm,elbow,wrist} of limbs) {
    const phase = (t + (d > 0 ? 0 : .5)) % 1
    const goal = target(d,phase,walking)
    translations.set(boot,goal.p.clone().add(v(0,-ankle,toe).applyQuaternion(goal.r)))
    rotations.set(boot,goal.r)
    const origin = joints[leg].local.clone().applyQuaternion(pelvis).add(p)
    const dir = goal.p.clone().sub(origin)
    const length = dir.length()
    assert(length < thigh + shin, 'Bacak erişimi aşıldı ' + [t,d,length])
    dir.normalize()
    const bend = v(.115*d,0,1)
    bend.addScaledVector(dir,-dir.dot(bend)).normalize()
    const along = (thigh**2 - shin**2 + length**2) / (2*length)
    const joint = origin.clone().addScaledVector(dir,along).addScaledVector(bend,sqrt(thigh**2 - along**2))
    const upper = new Quaternion().setFromUnitVectors(down,joint.clone().sub(origin).normalize())
    const lower = new Quaternion().setFromUnitVectors(down,goal.p.clone().sub(joint).normalize())
    rotations.set(leg,pelvis.clone().invert().multiply(upper))
    rotations.set(knee,upper.clone().invert().multiply(lower))
    // Karşı kol, dirsek ve bilek farklı fazlarda ivmelenir.
    const swing = walking ? d * cos(angle - .19) : 0
    rotations.set(arm,q(.134 + .326*swing + (walking ? 0 : .016*breath),
      -.057*d, d*(.101 + .018*swing)))
    rotations.set(elbow,q(-.275 + (walking ? .124*d*cos(angle-.52) : .017*breath),-.056*d,-.047*d))
    rotations.set(wrist,q(-.043 + (walking ? .064*d*cos(angle-.81) : 0),-.08*d,-.039*d))
    if (greeting && d < 0) {
      // Bir saniyelik selam. Bilek dönmeye başlamadan önce dirsek kalkar.
      // Bacaklar Idle ile aynı temasları korur.
      const raise = smooth(t,0,.32) * (1 - smooth(t,.72,1))
      const wave = sin(4*PI*(t-.32))
      rotations.get(arm).slerp(q(-.38,.12,-1.36),raise)
      rotations.get(elbow).slerp(q(-.32,0,-1.59+.28*wave),raise)
      rotations.get(wrist).slerp(q(.15,.28,-.17*wave),raise)
    }
  }
  return { translations, rotations }
}

// Tek GLB içinde kimlik dönüşümlü bir ağ, bir iskelet ve ikili veri bölümü.
const accessors = [], bufferViews = [], chunks = []
let bytes = 0
function put(array, type, target, extra = {}) {
  const width = { SCALAR:1, VEC3:3, VEC4:4, MAT4:16 }[type]
  const componentType = array instanceof Float32Array ? 5126 : array instanceof Uint16Array ? 5123 : 5121
  assert(array.every(Number.isFinite))
  assert.equal(array.length % width,0)
  const bufferView = bufferViews.push({ buffer:0, byteOffset:bytes, byteLength:array.byteLength, target }) - 1
  const pad = (4 - array.byteLength % 4) % 4
  chunks.push(Buffer.from(array.buffer),Buffer.alloc(pad))
  bytes += array.byteLength + pad
  return accessors.push({ bufferView, componentType, type, count:array.length / width, ...extra }) - 1
}
const inverseBindMatrices = put(new Float32Array(joints.flatMap(({p}) =>
  new Matrix4().makeTranslation(-p.x,-p.y,-p.z).toArray())), 'MAT4')
const nodes = joints.map(({name,local},i) => {
  const children = joints.flatMap((j,k) => j.parent === i ? [k] : [])
  return { name, translation:local.toArray(), children:children.length ? children : undefined }
})
const model = nodes.push({name:'Gecit',mesh:0,skin:0}) - 1
const primitives = groups.map(({xyz, colors, weights, joints, indices},material) => {
  assert(xyz.length/3 < 65536)
  const geo = new BufferGeometry()
  geo.setAttribute('position',new Float32BufferAttribute(xyz,3))
  geo.setIndex(indices)
  geo.computeVertexNormals()
  geo.computeBoundingBox()
  const bounds = { min:geo.boundingBox.min.toArray(), max:geo.boundingBox.max.toArray() }
  const attributes = {
    POSITION:put(geo.attributes.position.array,'VEC3',34962,bounds),
    NORMAL:put(geo.attributes.normal.array,'VEC3',34962),
    COLOR_0:put(new Uint8Array(colors),'VEC4',34962,{normalized:true}),
    JOINTS_0:put(new Uint8Array(joints),'VEC4',34962),
    WEIGHTS_0:put(new Float32Array(weights),'VEC4',34962),
  }
  return { material, attributes, indices:put(new Uint16Array(indices),'SCALAR',34963) }
})

function clip(name,duration,steps) {
  const samplers = [], channels = []
  const keys = Array.from({length:steps+1}, (_,i) => pose((i%steps)/steps, name === 'Walk', name === 'Wave'))
  const input = put(Float32Array.from(keys, (_,i) => duration*i/steps), 'SCALAR',
    undefined,{ min:[0], max:[duration] })
  for (const [source,path,type] of [['translations','translation','VEC3'],['rotations','rotation','VEC4']]) {
    for (const node of keys[0][source].keys()) {
      const values = keys.flatMap(k => k[source].get(node).toArray())
      const output = put(new Float32Array(values),type)
      const sampler = samplers.push({input,output,interpolation:'LINEAR'}) - 1
      channels.push({sampler,target:{node,path}})
    }
  }
  return { name,samplers,channels }
}

const animations = [clip('Idle',4,80),clip('Walk',1,100),clip('Wave',1,60)]
const json = JSON.stringify({
  asset:{version:'2.0',generator:'Luma · scripts/walker.mjs'},
  scene:0,scenes:[{nodes:[root,model]}],nodes,animations,
  skins:[{skeleton:root,joints:joints.map((_,i)=>i),inverseBindMatrices}],
  meshes:[{name:'Gecit',primitives}],materials,accessors,bufferViews,buffers:[{byteLength:bytes}],
})
const header = Buffer.alloc(20)
const body = Buffer.from(json + ' '.repeat((4-Buffer.byteLength(json)%4)%4))
header.write('glTF')
header.writeUInt32LE(2,4)
header.writeUInt32LE(28+body.length+bytes,8)
header.writeUInt32LE(body.length,12)
header.write('JSON',16)
const bin = Buffer.alloc(8)
bin.writeUInt32LE(bytes)
bin.write('BIN',4)
const glb = Buffer.concat([header,body,bin,...chunks])
const path = new URL('../assets/animation/walker.glb',import.meta.url)
if (process.argv.includes('--check')) {
  assert(readFileSync(path).equals(glb),'Gezgini node scripts/walker.mjs ile yenile.')
  await verify()
} else writeFileSync(path,glb)
console.log('Geçit', {
  bytes:glb.length,
  vertices:groups.reduce((n,g) => n + g.xyz.length / 3,0),
  triangles:groups.reduce((n,g) => n + g.indices.length / 3,0),
  bones:joints.length,
})

// Yeniden okuma yalnızca dışarı aktarılmış GLB'yi kullanır. Kaynak poz
// işlevi doğru olsa bile hatalı ters bağlama ve kanal sırası burada görünür.
async function verify() {
  const {scene,animations} = await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer,'')
  const meshes = []
  scene.traverse(o => { if (o.isSkinnedMesh) meshes.push(o) })
  assert.equal(meshes.length,4)
  assert.deepEqual(animations.map(a => [a.name,a.duration]),[['Idle',4],['Walk',1],['Wave',1]])
  for (const clip of animations) for (const track of clip.tracks) {
    const n = track.getValueSize()
    assert.deepEqual(track.values.slice(0,n),track.values.slice(-n))
  }
  scene.updateMatrixWorld(true)
  const rest = v(0,0,0), posed = v(0,0,0)
  const soles = []
  let blended = 0
  for (const mesh of meshes) {
    const {position,normal,skinWeight,skinIndex} = mesh.geometry.attributes
    assert.equal(mesh.skeleton.bones.length,joints.length)
    for (let i = 0; i < position.count; i++) {
      assert(abs(posed.fromBufferAttribute(normal,i).length() - 1) < 1e-5)
      assert(abs(skinWeight.getX(i) + skinWeight.getY(i) - 1) < 1e-6)
      if (skinWeight.getY(i) > 0 && skinWeight.getX(i) > 0) blended++
      rest.fromBufferAttribute(position,i)
      mesh.getVertexPosition(i,posed)
      assert(rest.distanceTo(posed) < 1e-5)
      if (rest.y < .055) {
        const boot = skinIndex.getX(i)
        assert(limbs.some(l => l.boot === boot))
        soles.push({mesh,i,boot,z:rest.z,base:rest.y === 0})
      }
    }
  }
  assert(blended > 0 && soles.length > 0)
  const mixer = new AnimationMixer(scene)
  const [idle,walk,greeting] = animations.map(clip => mixer.clipAction(clip).play())
  idle.setEffectiveWeight(0)
  walk.setEffectiveWeight(0)
  mixer.setTime(.5)
  const hand = meshes[0].skeleton.bones[limbs[0].wrist]
  assert(hand.getWorldPosition(v()).y > 1.6, 'Selam sırasında bilek omuz hizasını geçmeli')
  greeting.stop()
  const sample = (t, weight) => {
    idle.setEffectiveWeight(1 - weight)
    walk.setEffectiveWeight(weight)
    mixer.setTime(t)
    scene.updateMatrixWorld(true)
  }
  for (const [i,clip] of animations.slice(0,2).entries()) {
    const bounds = new Box3(), frame = new Box3()
    let low = Infinity, high = -Infinity
    for (let k = 0; k <= 40; k++) {
      sample(k * clip.duration / 40,i)
      frame.setFromObject(scene,true)
      low = min(low,frame.max.y)
      high = max(high,frame.max.y)
      bounds.union(frame)
    }
    assert(i === 0 ? high-low > .002 && high-low < .02 : high-low > .04 && high-low < .09)
    console.log(clip.name,bounds.min.toArray(),bounds.max.toArray(),low,high)
  }
  // Bütün taban köşelerini tara. Her yarım anahtarda gerçek hız eklenince
  // destek noktasındaki yatay sapmayı ve en alttaki köşenin yüksekliğini ölç.
  let slip = 0, gap = 0, sink = 0, transition = 0
  for (let k = 0; k <= 200; k++) {
    const t = k / 200
    sample(t,1)
    let floor = Infinity
    for (const item of soles) {
      const {mesh,i,boot,z} = item
      mesh.getVertexPosition(i,posed)
      floor = min(floor,posed.y)
      const phase = (t + (boot === limbs[0].boot ? .5 : 0)) % 1
      if (phase > .6 || !item.base) continue
      if (phase < .088 && abs(z-heel) > 1e-5 || phase > .356 && abs(z-toe) > 1e-5) continue
      assert(abs(posed.y) < .0002, 'Yük taşıyan bot zeminden ayrıldı')
      const translated = v(posed.x,0,posed.z + stride*phase)
      if (!item.anchor) item.anchor = translated
      slip = max(slip,translated.distanceTo(item.anchor))
    }
    gap = max(gap,floor)
    sink = max(sink,-floor)
  }
  // Her iki yönde, yürüyüşün 20 farklı anında 0,25 saniyelik geçiş dene.
  for (const stop of [true,false]) for (let start = 0; start < 20; start++) {
    for (let k = 0; k <= 30; k++) {
      const f = smooth(k,0,30)
      sample(start / 20 + k / 120, stop ? 1 - f : f)
      for (const {mesh,i} of soles) {
        mesh.getVertexPosition(i,posed)
        transition = max(transition,-posed.y)
      }
    }
  }
  assert(slip < .0001 && gap < .0001 && sink < .0001, 'Düz zeminde adım kaydı')
  assert(transition < .0005, 'Klip karışımında taban zemine girdi')
  console.log({blended,slip,gap,sink,transition})
}
