// Integer sample addresses are global. Adjacent pieces share the same edge,
// including normals from a stencil that continues across the next piece.
export const valleySeed = 319721
export const tileCells = 32
const {sin, cos, exp, abs, hypot, floor, max, min, fround} = Math
const bell = (x: number,z: number) => exp(-x*x-z*z)
export function ease(t: number) {
  const f = max(0,min(1,t))
  return f*f*(3-2*f)
}

// A fixed, nonuniform sampling grid. These are distances from the valley,
// not from the moving camera. No levels or camera-dependent transitions.
function axis(start: number, ...bands: [number,number][]) {
  const points = [start]
  for (const [stop,tiles] of bands) {
    const n = tiles*tileCells
    for (let i=1; i<=n; i++) points.push(fround(start+(stop-start)*i/n))
    start = stop
  }
  return points
}
export const xs = axis(-360,[-134,1],[-54,3],[-18,2],[0,2],[18,2],[54,2],[134,3],[360,1])
export const zs = axis(-380,[-221,1],[-103,4],[-37,3],[7,2],[35,4],[81,1],[310,1])
export function field(seed: number) {
  function hash(i: number, j: number) {
    let h = seed ^ Math.imul(i,0x1f1f1f1f) ^ Math.imul(j,0x5bd1e995)
    h = Math.imul(h ^ h>>>16, 0x7feb352d)
    h = Math.imul(h ^ h>>>15, 0x846ca68b)
    return (h ^ h>>>16)/2147483648
  }
  function noise(x: number, z: number) {
    const i = floor(x), j = floor(z), a = ease(x-i), b = ease(z-j)
    return (1-b)*((1-a)*hash(i,j)+a*hash(i+1,j)) + b*((1-a)*hash(i,j+1)+a*hash(i+1,j+1))
  }
  const ridge = (u: number,v: number) => 1-abs(noise(u,v))
  function height(x: number,z: number) {
    // A glacial hollow, with two overlapping spurs and an open saddle.
    const bend = 4.9*sin(.071*z-.73) + 1.7*cos(.143*z) + 1.9*noise(x*.038,z*.061)
    const stream = x-bend
    const bank = hypot(stream*.97,(z+22)*.41) - 16.8 +
      4.8*bell((x-14)/6,(z+15)/9) + 6.7*bell((x+12)/9,(z+39)/10) +
      .61*noise(x*.28,z*.23) + .16*noise(x*1.1,z*1.4)
    const gravel = .085*noise(x*.89,z*.93) + .027*noise(x*2.8,z*2.6)
    const floorY = max(-5.5,.34*bank-.22*max(0,bank-12)) + gravel + .1*noise(x*.35,z*.24)
    const grass = ease(bank/8)
    const moraine = 3.6*bell((x+20)/13,(z-3)/17) + 4.5*bell((x-16)/11,(z+28)/11)
      + 3.9*bell((x-1)/16,(z-35)/9) + 3*bell((x+17)/12,(z+48)/18)
    const base = floorY + grass*(moraine + .88*noise(x*.115,z*.084) + .32*noise(.29*x,.33*z))
    if (bank < 3) return fround(base)

    // Warp the large ridges first. Run the smaller outcrops at an angle
    // to the valley so the two walls do not mirror one another.
    const u = x + 5.6*noise(.016*x,.02*z) + 1.12*noise(x*.075,z*.09)
    const v = z + 6.1*noise(.018*x+.6,.022*z-.2) + 1.18*noise(x*.09,z*.092)
    const summit = (a:number,b:number,w:number,d:number) =>
      max(0,1-hypot((u-a)/w,(v-b)/d))
    const spine = max(
      58*summit(28,-167,71,88), 54*summit(20,-167,59,67), 57*summit(-23,-170,69,63),
      72*summit(-31,-158,55,57), 62*summit(-46,-159,47,48),
      51*summit(-10,-181,44,88), 45*summit(7,-194,45,86),
      58*summit(58,-173,78,55), 42*summit(-74,-104,51,55),
      39*summit(66,-75,55,64), 23*summit(66,-24,46,42),
      24*summit(-61,1,42,52), 55*summit(-52,-204,72,45),
      48*summit(-12,116,82,64), 40*summit(85,54,61,47))
    const apron = ease((bank-3)/26)
    const relief = ease((bank-10)/23)
    const flank = .86*ease((u-18)/14) + .37*ease((-u-25)/27)
    const ledge = ease((u-23+2*sin(.41*v))/6)*ease((-v+20)/29)*ease((v+84)/25)
    const layers = 1.8*noise(x*.52+z*.12,z*.09)+1.2*noise(x*.27,z*.28)
    const wall = (7.8 + 4*noise(.05*v,1.4) + layers)*flank*ease((-v+4)/20)*ease((v+116)/22)
      + ledge*(7.6+3.3*noise(.22*x,.055*z)+layers*1.3)
    const folds = 1.8*noise(u*.08,v*.066) + 3.9*noise(.038*u,.032*v)
    const ridgeLine = x+.24*z+1.25*noise(x*.22,z*.073)
    const ribs = (ridge(.085*ridgeLine,.032*z)-.58)*3.9 + (ridge(.22*ridgeLine,.11*z)-.57)*1.68
      + .41*noise(x*.54,z*.49) + .14*noise(x*1.9,z*1.6)
    const high = 6 + 4*noise(u*.019,v*.014) + spine + wall + .69*folds
      + (.52 + min(.8,spine*.04) + .78*flank)*ribs
    const buttress = 1.2*ease((bank-6)/12)*ease((x-12)/12)*ease((30-abs(z+5))/18)
    const shelf = ease((bank-6)/11)*.48*sin(x*1.76-z*.43+noise(x*.34,z*.54)*1.48)
    const upland = 1.8*noise(x*.104,z*.076) + .39*noise(x*.39,z*.41)
    return fround(max(.4,base + apron*upland+shelf + buttress*max(0,layers) + relief*max(0, high-.09*bank)))
  }
  return {height,noise}
}

// Find the exact upward triangle emitted by the offline generator. Avoid
// evaluating a different smooth surface underneath the foot of a tree.
function cell(axis: number[], value: number) {
  if (!(value>=axis[0]! && value<=axis[axis.length-1]!)) throw RangeError('Valley bounds')
  let lo=0, hi=axis.length-1
  while (hi-lo>1) {
    const m = (hi+lo)>>>1
    if (value<axis[m]!) hi=m
    else lo=m
  }
  return lo
}
export function sample(height: (x:number,z:number)=>number, x:number,z:number) {
  const i=cell(xs,x), j=cell(zs,z)
  const l=xs[i]!, r=xs[i+1]!, b=zs[j]!, t=zs[j+1]!
  const u=(x-l)/(r-l), v=(z-b)/(t-b)
  const h=height(r,b), k=height(l,t)
  return u+v <= 1 ? (1-u-v)*height(l,b) + u*h + v*k
    : (u+v-1)*height(r,t) + (1-v)*h + (1-u)*k
}
