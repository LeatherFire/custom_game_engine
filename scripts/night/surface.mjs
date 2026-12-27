import {rgb} from '../interiors/surfaces.mjs'

// sRGB tint, metal factor, roughness factor, optional periodic PBR set, scale (m).
const swatches={
  concrete:['796f7b',0,.96,'cast',1.73],darkwall:['696366',0,1,'cast',1.62],
  tile:['4f505c',1,.782,'slate',1.953],bench:['44434a',.406,.87,'seal',.889],bronze:['787275',.674,.934,'brush',.97],deck:['686368',0,1,'ash',.89],
  ochre:['ef990e',1,.97,'coating',2.11],teal:['246168',1,.91,'coating',1.85],
  hull:['657374',1,.95,'coating',1.76],locker:['626465',1,1,'coating',1.39],
  ivory:['ddd3d0',1,.94,'coating',1.14],olive:['686d54',1,.99,'coating',.99],
  armor:['424046',.625,.84,'brushed',.68],brass:['d9a363',.887,.956,'brush',.19],
  alloy:['c4c6cc',.92,.93,'brush',.5],gunmetal:['615c64',.743,1,'brushed',1.32],
  enamel:['45424a',.31,.393],raw:['898d99',.77,.344],steel:['bbbfcd',.89,.243],
  nickel:['d5d5cb',.94,.172],edge:['c3a36c',.83,.28],gold:['d8a559',.85,.3],
  dark:['171a21',.21,.462],black:['080912',.23,.69],rubber:['292831',.014,.63],
  plastic:['41404a',.06,.506],coal:['1e222c',.41,.3],red:['9d3929',.33,.41],
  linen:['eddeda',0,.976,'twill',.407],saffron:['f6a122',0,.96,'terry',.41],
  quilt:['a999a8',0,.98,'twill',.347],cloth:['504d51',0,.981,'twill',.369],
  wool:['4a424b',0,.97,'terry',.739],thread:['9d969b',0,.846],
  leather:['413a42',0,1,'hide',.536],piping:['211e26',0,.407],silk:['2b2534',.036,.799,'twill',.291],
  braid:['8a5533',.256,.675,'twill',.186],
  espresso:['351307',.021,.131],foam:['8d4722',.02,.399],lacquer:['28272b',.307,.233],
  porcelain:['d5d5dc',.06,.216],pages:['e2dcd3',0,.849],board:['f2eee0',.03,.67],
  screen:['101923',.26,.16],shadow:['11151c',.09,.85],cord:['63352f',.168,.672,'twill',.11],
  bead:['d6ecff',0,.087],water:['f7fbff',0,.107],pane:['f6fcff',0,1,'rain',1.286],leaf:['e1f0ce',.014,.409],
  ribs:['bac277',0,.446],soil:['261e1b',0,.998],tar:['1b1c24',.048,.571],
}
// Distinguish visible luminous surfaces from the light sources placed by the game.
const lamps={
  tube:['ffede5',7.3],under:['decfff',7.43],blue:['83f5ff',4.6],ice:['b9ebff',4.5],
  led:['22eadb',2.2],standby:['f36439',2.5],halo:['ffca67',3.9],key:['8ecae2',.8],
  brake:['ff4c29',7.5],traffic:['ffefc3',13],rainfall:['8ecaff',1.21],
  drop:['b0e2ff',.346],cityblue:['53caff',6.9],cityred:['ff6f6b',7.3],fog:['3871ad',.397],mist:['459fff',.883],
  trace:['6acdff',1.29],curb:['f1a27c',1.44],
}
function extend(file,mat,key,value) {
  const used=file.doc.extensionsUsed??=[]
  if(!used.includes(key)) used.push(key)
  ;(mat.extensions??={})[key]=value
}
export function surface(file,key) {
  const [mode,map,power]=key.split(':')
  const ink=mode==='print', lit=mode==='lit'
  const light=lamps[key]??(lit?['ffffff',Number(power)]:null)
  const [hex,metal,rough,tileMap,tile]=ink?['ffffff',0,.74]:
    light?[lit?'474b54':'eeeeee',.035,lit?.334:.276]:swatches[key]??[]
  if(!hex) throw Error('Unknown material '+key)
  const m=file.material(key,rgb(hex),metal,rough)
  if(!light&&!['water','bead','pane','gold','steel','raw','edge','nickel','brass','alloy'].includes(key))m.charts=[]
  m.tile=tile??1
  const mat=file.doc.materials[m.material],pbr=mat.pbrMetallicRoughness
  if(tileMap) {
    const suffix=['rain','ash','brush'].includes(tileMap)?'.png':'.jpg'
    const tex=channel=>file.texture('maps/'+tileMap+'-'+channel+suffix)
    pbr.baseColorTexture=tex('albedo')
    pbr.metallicRoughnessTexture=mat.occlusionTexture=tex('orm')
    mat.normalTexture=tex('normal')
    if(key==='bench')mat.normalTexture.scale=.628
  }
  if(key==='leaf')pbr.baseColorTexture=file.texture('maps/canopy.png')
  if(lit||ink)pbr.baseColorTexture=file.texture('maps/'+map+'.png')
  if(light) {
    mat.emissiveFactor=rgb(light[0])
    if(lit) mat.emissiveTexture=pbr.baseColorTexture
    extend(file,mat,'KHR_materials_emissive_strength',{emissiveStrength:light[1]})
  }
  if(key==='pane'||key==='water'||key==='bead') {
    const glass=key==='pane'
    if(glass) mat.normalTexture.scale=.64
    extend(file,mat,'KHR_materials_transmission',{transmissionFactor:glass?.983:.978})
    extend(file,mat,'KHR_materials_volume',{thicknessFactor:glass?.037:key==='bead'?.0041:.048})
    extend(file,mat,'KHR_materials_ior',{ior:glass?1.47:1.34})
  }
  if(key==='rainfall'||key==='drop'){
    mat.alphaMode='BLEND'
    pbr.baseColorFactor[3]=key==='drop'?.294:.273
    mat.doubleSided=true
  }
  if(key==='leaf'||key==='quilt'||key==='saffron'||key==='pages')mat.doubleSided=true
  return m
}
