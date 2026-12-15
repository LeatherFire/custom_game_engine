// N01 · Turna. Bütün parçalar aynı pozda üretilir. Eklem konumları metre cinsinden.
import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import {
  BufferGeometry, Color, Euler, Float32BufferAttribute, Matrix4, Quaternion, Vector3
} from 'three'

const { abs, cos, max, min, PI, sin, sqrt } = Math
const tau = 2 * PI
const vec = (x, y, z) => new Vector3(x, y, z)
const mix = (a, b, t) => a + t * (b - a)
function smooth(t) {
  const u = min(max(t, 0), 1)
  return u*u*(3 - 2*u)
}

// Ötelemeden oluşan başlangıç pozunda her eklemin ters matrisi doğrudan biliniyor.
const bones = []
function joint(name, parent, x, y, z) {
  return bones.push({ name, parent, p: vec(x, y, z) }) - 1
}
const root = joint('Body', null, 0, 0, 0)
const neck = joint('Neck', root, 0, .01, .24)
const throat = joint('Throat', neck, 0, .105, .67)
const head = joint('Head', throat, 0, .19, .945)
const tail = joint('Tail', root, 0, .005, -.39)
const legs = joint('Legs', root, 0, -.07, -.305)

// Etki alanları örtüşür. Tek tüyün ucu ve kökü de farklı ağırlıklar alabilir.
function blend(axis, links) {
  return p => {
    const u = axis(p)
    for (const [from, to, pivot, width] of links) {
      if (u < pivot - width) return [from]
      if (u < pivot + width) return [from, to, smooth((u - pivot + width)/(2*width))]
    }
    return [links.at(-1)[1]]
  }
}
const neckWeight = blend(p => p.z, [[root, neck, .24, .115], [neck, throat, .67, .13], [throat, head, .93, .074]])
const tailWeight = blend(p => -p.z, [[root, tail, .39, .099]])
const legWeight = blend(p => -p.z, [[root, legs, .305, .095]])

const materials = [], meshes = []
function glaze(name, hex, metallicFactor, roughnessFactor) {
  const baseColorFactor = [...new Color(hex).toArray(), 1]
  materials.push({ name, pbrMetallicRoughness: { baseColorFactor, metallicFactor, roughnessFactor } })
  const part = { xyz: [], joints: [], weights: [], indices: [] }
  meshes.push(part)
  return part
}
const ivory = glaze('Ivory porcelain', 0xfff8e9, .02, .32)
const pearl = glaze('River pearl', 0xe2d5c1, .115, .365)
const ink = glaze('Blue ink', 0x192634, .175, .30)
const brass = glaze('Brushed gold', 0xe5ab50, .83, .245)
const red = glaze('Vermilion lacquer', 0xc3271b, .095, .23)

// Kapalı bir dizi elips. İlk ve son halka tek birer uç noktasında biter.
function shell(part, influence, rows, sides, point) {
  const { xyz, joints, weights, indices } = part
  const start = xyz.length / 3
  for (let i = 0; i <= rows; ++i) {
    const count = i === 0 || i === rows ? 1 : sides
    for (let k = 0; k < count; ++k) {
      const t = (1 - cos(PI*i/rows)) * .5, a = tau*k/sides
      const p = point(t, cos(a), sin(a))
      const [j, h = 0, w = 0] = typeof influence === 'number' ? [influence] : influence(p)
      xyz.push(p.x, p.y, p.z)
      joints.push(j, h, 0, 0)
      weights.push(1-w, w, 0, 0)
    }
  }
  const end = xyz.length / 3 - 1
  for (let k = 0; k < sides; ++k) {
    let a = start+1+k, b = start+1+(k+1)%sides
    indices.push(start, b, a)
    for (let i = 1; i < rows-1; ++i) {
      indices.push(a, b, a+sides, b, b+sides, a+sides)
      a += sides
      b += sides
    }
    indices.push(a, b, end)
  }
}
const circle = t => 2*sqrt(t*(1-t))
function oval(part, influence, p, rx, ry, rz, rows = 10, sides = 16) {
  shell(part, influence, rows, sides, (t, c, s) =>
    vec(p.x + rx*c*circle(t), p.y + ry*s*circle(t), p.z + rz*(2*t-1)))
}

// Her uçuş tüyünün ortası hafif kavisli, kenarları bir sonrakinin üzerine biner.
function quill(part, influence, a, b, width, depth, arch = 0, rows = 9, sides = 10) {
  const direction = b.clone().sub(a).normalize()
  const across = vec(0, 1, 0).cross(direction).normalize()
  const up = direction.clone().cross(across)
  shell(part, influence, rows, sides, (t, c, s) => {
    const r = circle(t) * (1.32 - .69*t)
    const p = a.clone().lerp(b, t)
    p.y += arch*4*t*(1-t)
    return p.addScaledVector(across, width*r*c).addScaledVector(up, depth*r*s)
  })
}

// Göğüs, ense, boğaz ve baş.
shell(ivory, root, 18, 28, (t, c, s) => {
  const r = circle(t)*(.60+.70*t)
  return vec(.203*r*c, .02*(.5-t)+.184*r*s, mix(-.662, .412, t))
})
const neckLine = t => .017 + .188*smooth((t-.14)/.84)
const girth = t => (.067 + .090*(1-t)**4 + .021*t**6) * circle(max(.5, t**12))
for (const [part, radius, shift] of [[ink, 1, 0], [ivory, .87, .29]]) {
  shell(part, neckWeight, 27, 20, (t, c, s) => {
    const r = girth(t)*circle(min(.5,t*9))
    return vec(r*radius*c, neckLine(t)+r*(s*radius+shift), mix(.155, 1.06, t))
  })
}
oval(ink, head, vec(0,.204,1.033), .099,.095,.162, 14,24)
oval(ivory, head, vec(0,.236,1.002), .098,.076,.154, 13,24)
oval(red, head, vec(0,.287,1.046), .078,.043,.104, 12,24)
for (const d of [-1,1]) {
  const eye = vec(.088*d,.228,1.082)
  oval(brass, head, eye, .018,.025,.028)
  oval(ink, head, vec(.097*d,.228,1.088), .014,.020,.022)
  oval(ivory, head, vec(.109*d,.235,1.095), .003,.005,.005, 5,8)
  quill(ivory, head, vec(d*.057,.209,.88), vec(d*.096,.194,1.05), .015,.018,.003)
  quill(brass, neckWeight, vec(d*.084,.105,.276), vec(d*.077,.016,.478), .01,.009,.009)
}
// Gaganın profilden görünen iki ayrı parçası.
for (const [part, y, height] of [[ink,.17,.031], [brass,.206,.044]]) {
  shell(part, head, 9, 10, (t,c,s) => {
    const r = (1-t)**.78 * circle(min(.5,t*4))
    return vec(.057*c*r, mix(y,.128,t)+s*height*r, mix(1.102,1.478,t))
  })
}

// Omuz, dirsek, bilek ve kanat uçları.
const wings = []
const wingY = x => .057 + .139*sin(2.17*x) + .075*x
const front = x => .296 - .188*(x-.57)**2
for (const d of [-1,1]) {
  const label = d === 1 ? 'L' : 'R'
  const pivots = [.126, .648, 1.12, 1.52]
  const links = []
  let parent = root
  for (const [i, name] of ['Shoulder','Elbow','Wrist','Primaries'].entries()) {
    const x = pivots[i], j = joint(label+name, parent, d*x, wingY(x), front(x)-.174)
    links.push([parent, j, x, [.082,.218,.185,.2][i]])
    parent = j
  }
  wings.push({ d, joints: links.map(l => l[1]) })
  const weight = blend(p => abs(p.x), links)
  const pos = (x, y, z) => vec(d*x, wingY(x)+y, z)
  // Taşıyıcı ön kenar, altın şerit ve gövdeye bağlanan omuz.
  shell(ivory, weight, 32, 16, (t,c,s) => {
    const x = mix(.032,1.774,t), r = circle(t)**.76
    const chord = .266*r*(1.23-.52*t)
    return pos(x, -d*s*(.102-.06*t)*r, front(x) - chord + c*chord)
  })
  shell(brass, weight, 29, 8, (t,c,s) => {
    const x = mix(.123,1.685,t), r = circle(t)
    return pos(x, -d*s*.014*r, front(x) + c*.012*r - .004)
  })

  // Uçlarda açılan yelpaze. En uzun dış tüyler mavi siyah mürekkep renginde.
  for (let i = 0; i < 21; ++i) {
    const u = i/20, spread = max(0, (u-.57)/.43)
    const base = .103 + 1.412*u, end = .23 + 1.798*sin(1.38*u)
    const z = -.478 - .226*sin(PI*u*.89) + .622*spread**2.05
    const p = pos(base, 0, front(base)-.156)
    const q = pos(end, -.066 + .175*spread**3, z)
    const dark = i >= 11
    const width = .083+.025*sin(u*PI) - .019*spread
    quill(dark ? ink : (i%2 ? pearl : ivory), weight, p,q,width,.023,.016, 11,12)
    if (dark) {
      const line = p.clone().lerp(q,.88)
      line.y += .014
      quill(brass, weight, p, line, .0046,.0032,.042, 9,6)
    }
    for (const side of [-1,1]) {
      const from = p.clone(), to = p.clone().lerp(q, .68-.159*spread)
      from.y += side*.016
      to.y += .023*side
      quill(i%3 === 1 ? pearl : ivory, weight, from,to,width*1.02,.026,.016+side*.016)
    }
  }
  // Ön kenardaki daha kısa örtü tüyleri ve omuzdaki yaldızlı uçlar.
  for (let i = 0; i < 16; ++i) {
    const u = i/15, x = .108+1.339*u, end = x+.103+.218*u
    const h = .065*sin(.25+PI*u*.94)
    const a = pos(x,h*.79,front(x)-.082), b = pos(end,.037,front(end)-.631+.344*u**2)
    quill(ivory,weight,a,b,.09,.029,.034)
    if (i < 4) {
      const tip = a.clone().lerp(b,.81)
      tip.y += .03
      quill(brass,weight,a,tip,.009,.006,.066,8,6)
    }
  }

  // Arkaya yatık bacaklar, parmaklar ve koyu renkli kuyruk.
  quill(ink,legWeight,vec(d*.092,-.069,-.19),vec(d*.091,-.149,-.858),.032,.031,.01)
  oval(brass,legs,vec(d*.091,-.146,-.807),.026,.026,.036,7,10)
  quill(ink,legs,vec(d*.091,-.146,-.788),vec(d*.081,-.103,-1.404),.019,.02)
  for (let i=-1; i<=1; ++i)
    quill(ink,legs,vec(d*.082,-.108,-1.35),vec(d*.083+i*.038,-.136,-1.55+.043*abs(i)),.009,.009,0,6,6)
  for (let i=0; i<5; ++i) {
    const a = vec(d*.022,.015,-.244)
    const b = vec(d*(.028+.051*i),.035-.013*i,-1.025+.073*i)
    quill(ink,tailWeight,a,b,.064,.029,.014)
    b.z += .104
    b.y += .033
    quill(i%2 ? pearl : ivory,tailWeight,a,b,.069,.029,.068)
  }
  // Göğsün iki yanındaki katmanlar.
  for (let i=0; i<4; ++i)
    quill(ivory,root,vec(d*(.109+.008*i),.086-i*.025,.24),vec(d*(.22-.018*i),.06-i*.032,-.443),.066,.045,.021)
}

// GLB dosyası her üretimde aynı bayt sırası ve aynı zaman anahtarlarıyla yazılır.
const accessors = [], bufferViews = [], chunks = []
let size = 0
function push(data, type, target, bounds) {
  const components = { SCALAR:1, VEC3:3, VEC4:4, MAT4:16 }[type]
  const componentType = data instanceof Float32Array ? 5126 : data instanceof Uint16Array ? 5123 : 5121
  assert(data.every(Number.isFinite))
  assert.equal(data.length % components, 0)
  const bufferView = bufferViews.push({ buffer:0, byteLength:data.byteLength, byteOffset:size, target })-1
  const padding = (4-data.byteLength%4)%4
  chunks.push(Buffer.from(data.buffer),Buffer.alloc(padding))
  size += data.byteLength+padding
  return accessors.push({ bufferView, componentType, type, count:data.length/components, ...bounds })-1
}
const inverseBindMatrices = push(new Float32Array(bones.flatMap(({p}) =>
  new Matrix4().makeTranslation(-p.x,-p.y,-p.z).toArray())), 'MAT4')
const nodes = bones.map(({name,p,parent},i) => {
  const translation = parent === null ? p.toArray() : p.clone().sub(bones[parent].p).toArray()
  const children = bones.flatMap((b,k) => b.parent === i ? [k] : [])
  return { name, translation, children:children.length ? children : undefined }
})
const model = nodes.push({name:'Tsuru', mesh:0, skin:0})-1
const primitives = meshes.map(({ xyz, weights, joints, indices },material) => {
  assert(xyz.length/3 < 65536)
  const geo = new BufferGeometry()
  geo.setAttribute('position',new Float32BufferAttribute(xyz,3))
  geo.setIndex(indices)
  geo.computeVertexNormals()
  geo.computeBoundingBox()
  const bounds = { min:geo.boundingBox.min.toArray(), max:geo.boundingBox.max.toArray() }
  const attributes = {
    POSITION:push(geo.attributes.position.array,'VEC3',34962,bounds),
    NORMAL:push(geo.attributes.normal.array,'VEC3',34962),
    JOINTS_0:push(new Uint8Array(joints),'VEC4',34962),
    WEIGHTS_0:push(new Float32Array(weights),'VEC4',34962)
  }
  return { material, attributes, indices:push(new Uint16Array(indices),'SCALAR',34963) }
})

function clip(name, duration, strength) {
  const samplers = [], channels = []
  const keys = 49
  const input = push(Float32Array.from({length:keys}, (_,i) => duration*i/(keys-1)), 'SCALAR',
    undefined,{ min:[0], max:[duration] })
  function track(node, path, sample) {
    const value = Array.from({length:keys}, (_,i) => {
      const v = sample(tau*(i%(keys-1))/(keys-1))
      return path === 'rotation' ? new Quaternion().setFromEuler(new Euler(...v)).toArray() : v
    })
    const output = push(new Float32Array(value.flat()),path === 'rotation' ? 'VEC4' : 'VEC3')
    const sampler = samplers.push({ input, output, interpolation:'LINEAR' })-1
    channels.push({ sampler, target:{node,path} })
  }
  const amp = strength
  track(root,'translation',t => [0,-(.019+.069*amp)*cos(t-.72),0])
  track(root,'rotation',t => [.049*amp*sin(t-.13),.021*sin(t),.044*sin(t-.58)])
  track(neck,'rotation',t => [-.081*amp*sin(t-.38),.024*cos(t),0])
  track(throat,'rotation',t => [.046*amp*sin(t-.8),.045*sin(t-.6),0])
  track(head,'rotation',t => [-.046*amp*sin(t-.65),.111*sin(t-.88),-.026*sin(t)])
  track(tail,'rotation',t => [.11*amp*cos(t-1.2),.048*sin(t),0])
  track(legs,'rotation',t => [.053*amp*sin(t-1.5),.025*sin(t-.1),0])
  for (const {d,joints:[shoulder,elbow,wrist,fingers]} of wings) {
    track(shoulder,'rotation',t => [.078*amp*sin(t),d*.08*amp*cos(t-.36),d*(.17+.532*amp*cos(t))])
    track(elbow,'rotation',t => [.049*amp*sin(t-.23),-d*.102*amp*cos(t-.93),d*(.048+.179*amp*cos(t-.69))])
    track(wrist,'rotation',t => [.09*amp*sin(t-.92),d*(.06+.118*amp*cos(t-1.55)),d*(-.156+.343*amp*sin(t-.54))])
    track(fingers,'rotation',t => [.07*amp*sin(t-1.48),d*.048*cos(t),d*(.126+.245*amp*sin(t-1.04))])
  }
  return { name, samplers, channels }
}

const animations = [clip('Flight',2,1),clip('Glide',4,.084)]
const json = JSON.stringify({
  asset:{ version:'2.0', generator:'Luma · scripts/crane.mjs' },
  scene:0, scenes:[{ nodes:[root,model] }], nodes, animations,
  skins:[{ skeleton:root, joints:bones.map((_,i)=>i), inverseBindMatrices }],
  meshes:[{ name:'Tsuru', primitives }], materials, accessors, bufferViews, buffers:[{byteLength:size}]
})
const header = Buffer.alloc(20)
const body = Buffer.from(json + ' '.repeat((4-Buffer.byteLength(json)%4)%4))
header.write('glTF')
header.writeUInt32LE(2,4)
header.writeUInt32LE(28+body.length+size,8)
header.writeUInt32LE(body.length,12)
header.write('JSON',16)
const bin = Buffer.alloc(8)
bin.writeUInt32LE(size)
bin.write('BIN',4)
const glb = Buffer.concat([header,body,bin,...chunks])
const directory = new URL('../assets/animation/',import.meta.url)
const path = new URL('crane.glb',directory)
if (process.argv.includes('--check')) {
  assert(readFileSync(path).equals(glb),'Turnayı node scripts/crane.mjs ile yenile.')
  await verify()
} else {
  mkdirSync(directory, {recursive:true})
  writeFileSync(path,glb)
}
console.log('Turna', {
  bytes:glb.length,
  vertices:meshes.reduce((n,m) => n+m.xyz.length/3,0),
  triangles:meshes.reduce((n,m) => n+m.indices.length/3,0),
  bones:bones.length
})

// Dışarı aktarılan veriyi bağımsız bir yükleyicide aç. LoopOnce son anahtarı
// gerçekten örnekler. Normal döngüde oynatıcı bu noktada başa sarabilir.
async function verify() {
  const { AnimationMixer, Box3, LoopOnce } = await import('three')
  const { GLTFLoader } = await import('three/examples/jsm/loaders/GLTFLoader.js')
  const loaded = await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer,'')
  const objects = []
  loaded.scene.traverse(obj => { if (obj.isSkinnedMesh) objects.push(obj) })
  assert.equal(objects.length, materials.length)
  loaded.scene.updateMatrixWorld(true)
  const actual = new Vector3(), expected = new Vector3()
  let blended = 0
  for (const obj of objects) {
    const { normal, position, skinIndex, skinWeight } = obj.geometry.attributes
    assert.equal(obj.skeleton.bones.length, bones.length)
    assert.equal(skinWeight.itemSize, 4)
    assert.equal(skinIndex.itemSize, 4)
    for (let i=0; i<position.count; ++i) {
      assert(abs(actual.fromBufferAttribute(normal,i).length()-1)<1e-5)
      obj.getVertexPosition(i,actual)
      assert(actual.distanceTo(expected.fromBufferAttribute(position,i))<1e-5,'Başlangıç pozu kaydı.')
      if (skinWeight.getY(i)>0) ++blended
    }
  }
  assert(blended>0)
  assert.deepEqual(loaded.animations.map(a=>[a.name,a.duration]), [['Flight',2],['Glide',4]])
  for (const animation of loaded.animations) {
    for (const track of animation.tracks) {
      const n = track.getValueSize()
      assert.deepEqual(track.values.slice(0,n),track.values.slice(-n))
    }
    const mixer = new AnimationMixer(loaded.scene)
    const action = mixer.clipAction(animation).setLoop(LoopOnce,1).play()
    action.clampWhenFinished = true
    const bounds = new Box3(), sample = new Box3()
    const first = []
    let high = -Infinity, low = Infinity
    for (let frame=0; frame<=96; ++frame) {
      mixer.setTime(animation.duration*frame/96)
      loaded.scene.updateMatrixWorld(true)
      sample.setFromObject(loaded.scene,true)
      bounds.union(sample)
      high = max(high,sample.max.y)
      low = min(low,sample.max.y)
      if (frame === 0 || frame === 96) {
        for (const [i,bone] of objects[0].skeleton.bones.entries()) {
          if (frame === 0) first.push(bone.matrixWorld.clone())
          else assert(bone.matrixWorld.elements.every((v,k) => abs(v-first[i].elements[k])<1e-6),
            'Klip uçlarında eklem pozu farklı.')
        }
      }
    }
    assert(animation.name === 'Flight' ? high-low > .8 : high-low > .04 && high-low < .25)
    console.log(animation.name, bounds.min.toArray(), bounds.max.toArray())
    mixer.stopAllAction()
  }
}
