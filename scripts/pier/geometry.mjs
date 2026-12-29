// Rıhtım 07. Original port and tram street in metres. The façades,
// furniture, catenary, pier and road each have their own editable anchor.
import {builder,rx,ry,rz,identity,add,mul,lerp,tau} from '../interiors/geometry.mjs'
import {lettering} from '../vehicles/lettering.mjs'
import {hash} from '../mesh-kit.mjs'
const {sin,cos,PI}=Math
const origin=[0,0,0],sides=[-1,1]
const colors={
  ink:'202737',tar:'303347', iron:'475262', titanium:'8e92a0', jade:'217683',
  vermilion:'d84221', amber:'ffb331', ivory:'f1efdc', bone:'e0d2c3', peach:'df9b6d',
  stucco:'dfd2b8', mint:'71afa9',glass:'274057',slate:'546382',blue:'136bbe',
  asphalt:'505265',clay:'a45b4c', canopy:'2d614e',leaf:'7d9e45', bay:'4c8495'
}
function material(file,key){
  const tint=colors[key].match(/../g).map(h=>(parseInt(h,16)/255)**2.2)
  const batch=file.material(key,tint,key==='iron'?.54:0,key==='glass'?.16:.81)
  batch.tile=1
  return batch
}
function make(name,draw){
  const g=builder(name,material)
  g.text=lettering(g)
  draw(g)
  return g.file.encode({explicit:true,finish({doc}){doc.asset.copyright='Luma · Rıhtım 07 · MPL-2.0'}})
}
function rail({rod,box},n,x,y,z,length){
  for(let i=0;i<=n;i++)box('iron',[x-length/2+length*i/n,y+.456,z],[.034,.91,.04])
  for(const h of [.15,.88])rod('iron',[x-length/2,y+h,z],[x+length/2,y+h,z],.024,{segments:6})
}
function house(g,kind){
  const {box,rod,group,text,ball,drum}=g
  const floors=[2,3,1][kind],height=3.45+floors*3.08
  const wall=['stucco','mint','peach'][kind],trim=['vermilion','jade','blue'][kind]
  const sign=['KORA','UMI','LUMA'][kind]
  box(wall,[0,height*.5,-3.58],[8.82,height,7.12])
  for(const s of sides){
    box('bone',[s*4.24,height*.5,.012],[.32,height,.12])
    rod('iron',[s*4.03,.02,.065],[s*4.03,height,.065],.058)
    for(let y=.3;y<height;y+=2.4)box('titanium',[s*4.03,y,.123],[.14,.06,.044])
  }
  // Café front, striped valance and wood slats, flush display windows.
  box('ink',[0,1.46,.047],[7.86,2.93,.124])
  box(trim,[0,.39,.128],[7.72,.75,.112])
  for(let i=0;i<6;i++){
    const x=(i-2.5)*1.27,door=i===kind+1
    box('glass',[x,door?1.31:1.64,.128],[1.18,door?2.42:1.66,.05])
    box('iron',[x,2.17,.16],[1.22,.058,.045])
    if(door){
      box('ivory',[x-.45,1.26,.21],[.04,.46,.055])
      box('titanium',[x,.2,.16],[1.15,.225,.048])
    }else for(let j=0;j<3;j++){
      const w=.14+.082*hash(i,j),y=.34+.27*hash(i+2,j+1)
      box(['clay','amber','jade'][(j+i+kind)%3],[x+(j-1)*.295,1.31,.17],[w,y,.02])
    }
  }
  box(trim,[0,3.06,.21],[8,.76,.38])
  text('ivory',[0,3.08,.408],sign,.5,identity,1.18,0)
  for(const s of sides)for(let j=0;j<2;j++)
    box('ivory',[s*2.62,3.02+j*.105,.405],[1.92,.035,.01])
  if(kind!==1){
    for(let i=0;i<21;i++){
      group([(i-10)*.378,2.49,.74],rx(.34),()=>{
        const k=(kind===0?i:Math.floor(i/2))%2?trim:'ivory'
        box(k,origin,[.378,.05,1.27])
        box(k,[0,-.102,.615],[.378,.19,.04])
      })
    }
  }else{
    box('bone',[0,2.73,.582],[8.5,.167,1.26])
    for(let i=0;i<8;i++)drum('vermilion',[(i-3.5)*.94,2.39,1.045],.168,.414,.045,{segments:10})
  }
  // Pottery by the steps, a drinks cabinet and a freestanding timetable.
  for(const s of sides){
    const x=s*3.54
    if(s===1&&kind!==2){
      group([x,1.01,.61],ry(-.19),()=>{
        box(trim,origin,[.965,2.02,.784],.015)
        text('ivory',[0,.841,.401],'SOLA',.175,identity,.98,.08)
        box('glass',[0,.284,.40],[.847,.841,.04])
        for(let j=0;j<3;j++){
          box('ivory',[0,j*.266-.097,.438],[.832,.033,.061])
          for(let k=0;k<6;k++){
            const l=['amber','ivory','jade','vermilion','blue','leaf'][(j+k)%6]
            drum(l,[-.334+.132*k,j*.266+.027,.441],.052,.166,0,{segments:7})
          }
        }
        box('ink',[0,-.693,.405],[.658,.255,.05])
        box('ivory',[.251,-.336,.405],[.34,.195,.017])
        box('ink',[.253,-.322,.418],[.208,.041,.022])
      })
    }else{
      box('clay',[x,.16,.55],[.747,.346,.625],.016)
      box('peach',[x,.317,.55],[.808,.068,.716])
      for(let j=0;j<6;j++)ball(j%2?'leaf':'canopy',[x+cos(j)*.272,.49+.28*hash(j,kind),.54+.173*sin(j)],[.37,.383,.37],{segments:8,rings:5})
    }
  }
  group([-1.75,.61,1.57],ry(-.53),()=>{
    for(const s of sides)group(origin,rx(s*.317),()=>{
      box('clay',origin,[.81,1.21,.046])
      if(s===1) return
      box('ink',[0,0,.028],[.72,1.07,.019])
      text('ivory',[0,.341,.047],'MENU',.139)
      for(let j=0;j<6;j++)box('bone',[0,.146-j*.094,.042],[.47-.1*(j%2),.016,.009])
    })
  })
  // Balconies, split panes, air conditioners with louvers and condensate pipes.
  for(let j=0;j<floors;j++){
    const y=3.45+j*3.08
    box('bone',[0,y,.008],[8.87,.16,.235])
    for(let i=0;i<3;i++){
      const x=(i-1)*2.55,balcony=(i+kind+j)%3!==0
      box('ink',[x,y+1.44,.061],[2.11,2.13,.12])
      for(const s of sides){
        box('glass',[x+s*.5,y+1.44,.14],[.936,1.91,.057])
        box('slate',[x+s*.5,y+2.06,.176],[.921,.611,.037])
        if(hash(i+8*j+s,kind)>.43)box('bone',[x+s*.737,y+1.43,.172],[.27,1.9,.067])
      }
      box('bone',[x,y+2.57,.126],[2.25,.14,.34])
      if(balcony){
        box('bone',[x,y+.292,.408],[2.55,.185,.982])
        rail(g,10,x,y+.345,.86,2.52)
        for(const s of sides)box('iron',[x+s*1.235,y+1.24,.50],[.04,.054,.75])
        if((j+i)%2===1){
          box(trim,[x-.394,y+.934,.893],[.57,.652,.045])
          box('ivory',[x+.23,y+.958,.894],[.496,.621,.043])
        }
      }else{
        box('ivory',[x,y+.51,.318],[1.03,.61,.484])
        for(let k=0;k<6;k++)box('iron',[x+.1,y+.31+k*.078,.569],[.64,.03,.015])
        rod('ivory',[x-.45,y+.46,.36],[x-.827,y+.46,.36],.03)
      }
    }
  }
  box('bone',[0,height+.04,-3.58],[9.12,.2,7.56])
  rail(g,24,0,height+.123,-.34,8.38)
  box(wall,[1.79,height+1.28,-3.3],[2.91,2.6,3.1])
  for(const x of [-1.22,-2.5])drum('titanium',[x,height+1.32,-2.3],.516,1.82,.06,{segments:12})
  rod('ink',[.64,height,-1.7],[.64,height+5.4,-1.7],.038)
  for(let j=0;j<6;j++)box('iron',[.64,height+4.2+.21*j,-1.7],[1.02-.11*j,.028,.028])
  // Perpendicular blade visible down the street.
  for(const h of [3.04,5.74])box('iron',[-3.73,h,.8],[.11,.088,1.85])
  box('ink',[-3.73,4.39,1.16],[.286,2.68,1.24])
  for(const side of sides){
    group([-3.73+side*.149,4.39,1.16],ry(side*PI/2),()=>{
      box(trim,origin,[1.18,2.58,.066])
      const word=['07','UMI','PIER'][kind]
      for(let j=0;j<word.length;j++)text('ivory',[0,(word.length/2-j-.5)*2.36/word.length,.04],word[j],1.83/word.length,identity,1,0)
    })
  }
}

function street({box,group,patch,rod,drum}){
  // 10.8 m carriageway and 3 m raised sidewalks with kerbs and rain channels.
  box('asphalt',[0,-.106,0],[10.8,.206,130])
  patch('asphalt',54,96,(u,v)=>[(u-.5)*10.8,0,(.5-v)*130],{
    tint:(u,v,[x,,z])=>.94-.21*Math.exp(-(((Math.abs(x)-2.46)/1.24)**2))-.076*hash(x,z)})
  for(const s of sides){
    box('bone',[s*6.93,.025,0],[3.06,.216,130])
    for(let i=-44;i<44;i++){
      box('ivory',[s*5.392,.065,i+.5],[.225,.197,.988])
      box('titanium',[s*5.22,.001,i+.5],[.123,.008,.978])
      if(i%5===0){
        for(let j=0;j<6;j++)box('ink',[s*5.222,.013,i+.05*j+.335],[.091,.015,.027])
      }
    }
    for(let j=0;j<2;j++){
      box('ivory',[s*4.81,.006,j?25.82:-24.42],[.124,.012,j?37.52:55.8])
      box('amber',[s*.13,.006,j?25.82:-19.9],[.078,.012,j?37.52:39.6])
    }
  }
  for(const z of [4.75,-17.3,28.62]){
    for(let i=0;i<15;i++)box('ivory',[(i-7)*.667,.012,z],[.424,.013,2.36])
    for(const s of sides)box('ivory',[s*2.47,.015,z+s*1.84],[4.39,.014,.216])
  }
  for(let i=0;i<4;i++){
    const z=-4.2-i*7.36
    drum('tar',[2.04,.007,z],.382,.015,0,{segments:18})
    drum('iron',[2.04,.018,z],.308,.01,0,{segments:16})
    for(let j=-2;j<3;j++)box('ink',[2.04+.081*j,.024,z],[.021,.01,.394])
    box('ivory',[-3.21,.009,z],[.15,.016,1.38])
    for(const sign of sides)
      group([-3.21+sign*.21,.014,z-.412],ry(-.67*sign),()=>box('ivory',origin,[.136,.012,.741]))
  }
  for(const s of sides)for(let k=-6;k<7;k++){
    const z=1.6-k*6.01
    for(let i=-1;i<=1;i++)drum('jade',[s*5.676,.476,z+i*.938],.042,.71,0,{segments:8})
    for(const h of [.435,.827])rod('jade',[s*5.676,h,z-.94],[s*5.676,h,z+.94],.04,{segments:8})
  }
}
function wires({rod,box,drum,tube,group}){
  const rows=[-40,-26,-12,2,16,30,44]
  function span(a,b,sag,width){
    const points=Array.from({length:14},(_,i)=>{
      const u=i/13
      return add(lerp(a,b,u),[0,-sag*4*u*(1-u),0])
    })
    tube('ink',points,width,{sides:5})
  }
  for(const [i,z] of rows.entries()){
    for(const s of sides){
      const x=s*6.07
      rod('iron',[x,0,z],[x,9.62,z],.151,{end:.082})
      for(const [k,y] of [5.96,7.62,8.894].entries()){
        box('ink',[x,y,z],[2.45,.087,.086])
        for(const t of sides){
          rod('iron',[x,y-.72,z],[x+t*.67,y,z],.024)
          for(let h=0;h<3;h++)drum('ivory',[x+t,y+.077+h*.082,z],.077,.057,0,{segments:7})
          if(i){
            const lx=x+t*(k===1?.614:1)
            span([lx,y+.242,rows[i-1]],[lx,y+.242,z],.49+.15*k+.24*t,k?.022:.037)
          }
        }
      }
      for(let j=0;j<3;j++)drum('titanium',[x-s*.239,6.435,z+.373*(j-1)],.164,.668,.021,{segments:10})
      const a=[x,4.762,z+.14],b=[x-s*.63,5.131,z+.14]
      rod('ink',a,b,.044)
      rod('ink',b,[x-s*1.181,b[1],b[2]],.044)
      box('iron',[x-s*1.35,5.04,z+.14],[.772,.173,.325],.01)
      box('ivory',[x-s*1.35,4.947,z+.14],[.74,.035,.3])
      for(let j=0;j<4;j++)drum(j%2?'amber':'ink',[x,.727+j*.216,z],.154,.216,0,{segments:10})
    }
    span([-6,8.5,z],[6,7.86,z-.1],.86,.022)
    span([-6,6.07,z-.1],[6,6.18,z],.692,.032)
    if(i>0)span([-6,7.86,rows[i-1]],[6,7.61,z],1.39,.024)
  }
}
function signal({box,drum,rod,group}){
  drum('iron',[0,2.78,0],.101,5.56,0,{segments:10})
  rod('iron',[0,5.03,0],[2.8,5.03,0],.086)
  rod('iron',[0,5.43,0],[2.85,5.,0],.034)
  box('ink',[2.85,4.82,.08],[1.95,.72,.324],.06)
  for(let i=0;i<3;i++)group([2.32+.51*i,4.82,.256],rx(PI/2),()=>{
    drum('tar',origin,.229,.118,.013)
    drum(i===2?'vermilion':'iron',[0,.062,0],.183,.021)
  })
  box('jade',[.866,3.87,0],[1.678,.67,.129],.02)
  box('ivory',[.948,3.87,.072],[.821,.114,.038])
  for(const s of sides)group([.633,3.87+s*.095,.072],rz(s*.71),()=>box('ivory',origin,[.342,.114,.038]))
}


function palm({rod,patch,ball,group}){
  rod('clay',origin,[.44,6.34,0],.18,{segments:10,end:.094})
  for(let i=0;i<17;i++){
    const a=i*2.39996,fallen=i/17,h=1.76-1.46*fallen,w=1.86+.69*fallen
    group([.44,6.34,0],ry(a),()=>{
      // Drooping midrib and two rows of individually tapered blades.
      const stem=t=>[w*t,h*1.74*t-t*t*2.13,0]
      for(let j=0;j<7;j++)rod('canopy',stem(j/7),stem((j+1)/7),.035-j*.004,{segments:4})
      for(let j=0;j<16;j++)for(const s of sides){
        const root=stem((j+1)*.056)
        const r=(1+.12*sin(j))*(.14+.32*sin((j+2)*.171))
        patch(i%3?'canopy':'leaf',1,3,(u,v)=>add(root,[
          .184*u*(1-v)+.27*v,-.088*v-.385*v*v,s*r*v
        ]),{pole1:true,flip:s>0,normal:()=>[0,-s*.92847669,-.37139068*s]})
      }
    })
  }
  for(let j=0;j<6;j++)ball('clay',[.44+.163*cos(j),6.2,.163*sin(j)],[.193,.29,.192],{segments:6,rings:4})
}
function buffer({box,rod,group,text}){
  for(let i=0;i<5;i++){
    const x=i*2.08-4.16
    box('iron',[x,.35,0],[2.073,.7,.33])
    for(const s of sides) {
      box('titanium',[x+s*.914,.36,.181],[.064,.68,.053])
      box('ivory',[x+s*.66,.343,.171],[.081,.22,.025])
    }
    for(let j=0;j<5;j++)group([x-.448+j*.224,.35,.173],rz(-.52),()=>box('amber',origin,[.111,.53,.019]))
  }
  box('vermilion',[0,.76,0],[10.36,.107,.37])
  for(const s of sides)rod('iron',[s*.677,.74,0],[s*.677,1.67,0],.035)
  box('jade',[0,1.401,.014],[1.72,.55,.122],.022)
  text('ivory',[0,1.408,.084],'PIER 07',.279,identity,1,0)
}
// The opposite (driving) direction terminates at the elevated port tram.
// Keep the silhouette three-dimensional even at the gate or on a high camera.
function terminus(g){
  const {box,rod,drum,group,text}=g
  for(let k=0;k<30;k++){
    const x=k*4.5-65,h=7+hash(k,100)**2*24
    box(k%4?'slate':'mint',[x,h*.5,-52-hash(k,12)*18],[5.1,h,5.8])
    if(k%4===0){
      box('iron',[x,h+.67,-53-hash(k,12)*18],[3.6,1.412,2.6])
      rod('iron',[x,h,-53-hash(k,12)*18],[x,h+6.7,-53-hash(k,12)*18],.043)
    }
  }
  box('stucco',[0,2,-12.18],[58,4,4.8])
  for(let i=-5;i<=5;i++){
    const x=i*4.68
    box('slate',[x,1.698,-9.74],[4.32,3.39,.18])
    for(let j=0;j<12;j++)box('titanium',[x,3.216-j*.278,-9.638],[4.32,.036,.045])
    box('jade',[x,3.72,-9.244],[4.64,.15,1.3])
  }
  for(let i=-2;i<3;i++){
    const x=13.8*i
    for(const side of sides){
      box('bone',[x+side*6.512,2.51,-1],[.91,5.04,2.14])
      group([x+side*5.728,4.09,-1],rz(-side*.705),()=>box('bone',origin,[.66,2.97,1.92]))
    }
    box('iron',[x,5.42,-1],[13.77,.956,4.04])
    box('jade',[x,5.445,1.044],[13.77,.57,.14])
    for(let j=0;j<9;j++)box('titanium',[x+j*1.52-6.12,5.4,1.157],[.11,.907,.148])
    box('iron',[x+2.4,8.52,-2.87],[.16,5.26,.16])
    box('iron',[x+2.4,11.02,-.8],[.156,.151,4.55])
  }
  for(const y of [10,10.74])rod('ink',[-31,y,0],[31,y,0],.044)
  for(let i=0;i<4;i++){
    const x=i*11.84-19.94
    group([x,6.263,-1],identity,()=>{
      box('ink',[0,-.178,0],[10.45,.33,2.53])
      box('ivory',[0,1.566,0],[11.524,3.112,2.81])
      box('vermilion',[0,.475,.08],[11.548,.804,2.74])
      box('jade',[0,2.836,.049],[11.546,.166,2.814])
      for(const side of sides){
        box('titanium',[side*3.03,3.307,0],[2.91,.4,1.936])
        const d=side*3.54
        box('jade',[d,1.327,1.439],[1.497,2.592,.12])
        for(const sign of sides)box('glass',[d+sign*.332,1.776,1.529],[.572,1.282,.12])
        for(const u of [.61,1.95,4.981]){
          box('ink',[u*side,1.785,1.428],[1.249,1.56,.083])
          box('glass',[u*side,1.846,1.476],[1.112,1.366,.064])
          box('titanium',[u*side,2.15,1.52],[1.113,.035,.04])
        }
      }
      box('ink',[-5.911,1.45,0],[.32,2.895,1.82])
    })
  }
  // Clock and platform sign on a small freestanding canopy.
  box('jade',[0,3.31,1.496],[11.72,.866,.45])
  box('ivory',[0,3.791,1.52],[11.93,.092,.71])
  for(const side of sides){
    for(const x of [5.47,2.22])rod('iron',[x*side,0,1.528],[x*side,3.6,1.528],.087)
    text('ivory',[3.876*side,3.27,1.752],side===1?'PORT':'TRAM',.484,identity,1.05,0)
  }
  for(const [z,r,c] of [[1.797,.751,'ink'],[1.88,.637,'ivory']])group([0,3.416,z],rx(PI/2),()=>drum(c,origin,r,.122,.017,{segments:24}))
  for(let i=0;i<12;i++)group([0,3.416,1.955],rz(tau*i/12),()=>box('iron',[0,.536,0],[.034,.123,.041]))
  rod('ink',[0,3.416,1.982],[-.255,3.64,1.982],.042)
  rod('vermilion',[0,3.416,1.991],[.419,3.71,1.991],.029)
}
function harbor({box,rod,patch,group,drum}){
  box('bay',[0,-1.28,-114],[320,.11,137])
  for(let i=0;i<68;i++){
    const x=(i-34)*2.1,h=2+hash(3,i)**2*18
    box(i%4?'slate':'mint',[x,h*.5-1,-104-hash(5,i)*28],[3+hash(1,i),h,5])
  }
  for(const s of [-1,1]){
    const x=s*13+1
    for(const k of sides){
      box('vermilion',[x+k*2.227,8.48,-57],[.61,18.52,.81])
      box('ivory',[x+k*2.227,16.09,-57],[.64,.83,.84])
    }
    for(const y of [4,9.3,13.8,17])box('vermilion',[x,y,-57],[4.5,.55,.63])
    if(s>0)for(const z of [-56.67,-57.44]){
      for(let i=0;i<17;i++){
        const f=t=>[1+(t*2-1)*13,8+Math.pow(t*2-1,2)*9.2,z]
        rod('iron',f(i/17),f((i+1)/17),.086,{segments:6})
        const [a,b]=f(i/17)
        rod('iron',[a,4,z],[a,b,z],.032,{segments:5})
      }
      for(const side of sides)rod('iron',[1+side*13,17,z],[1+side*36,4,z],.093)
    }
  }
  box('iron',[0,3.93,-57],[132,.662,1.82])
  box('bone',[0,4.5,-57],[132,.32,1.86])
  for(let i=0;i<16;i++)box('titanium',[-55+i*7.5,1.61,-57],[.546,4.51,.504])
  for(let i=0;i<5;i++){
    const x=i*10-17,y=i%2?1.6:.7
    group([x,y,-49-i%3*2],identity,()=>{
      rod('ivory',origin,[0,4.88,0],.052)
      box('jade',[0,-1.18,0],[6,.975,1.33])
      patch('ivory',1,1,(u,v)=>[.07+u*2.38*(1-v),4.73*v,0],{pole1:true,normal:()=>[0,0,1]})
    })
  }
}
export function scenery(){
  return {
    avenue:make('Breakwater Lane',street),
    buffer:make('Rail end',buffer),
    jetty:make('Twin span',harbor),
    terminus:make('Port tram',terminus),
    catenary:make('Tram power',wires),
    crossing:make('Signal',signal),
    palm:make('Date palm',palm),
    ...Object.fromEntries(['kora','umi','pier'].map((key,i)=>[key,make('Shop '+key,g=>house(g,i))]))
  }
}
