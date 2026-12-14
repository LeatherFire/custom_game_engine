// The gallery also opens over file://. Keep the projection independent of
// the DOM, the renderer, npm packages and the bytes of the candidate image.
const alignment = (() => {
  const scene = {
    width:1920, height:1080,
    eye:[1,2.35,6.85], focus:[0,0.96,0], verticalFov:32,
    ground:{center:[0,0,0],size:200,yaw:0,srgb:'#999187',metallic:0,roughness:0.72},
    box:{center:[-1.28,0.9,0],size:1.8,yaw:-0.57,srgb:'#e4d6bc',metallic:0,roughness:0.39},
    sphere:{center:[1.23,0.98,0],size:1.96,yaw:0,srgb:'#c57847',metallic:0.83,roughness:0.25},
    towardSun:[-2.8,3.3,3.6],
  }
  const {width,height,eye,focus,verticalFov,box,sphere}=scene
  const deg=180/Math.PI
  const focal=height/2/Math.tan(verticalFov/2/deg)
  const sub=(a,b)=>a.map((x,i)=>x-b[i])
  const unit=v=>v.map(n=>n/Math.hypot(...v))
  const dot=(u,v)=>u.reduce((sum,x,i)=>sum+x*v[i],0)
  const cross=([x,y,z],[a,b,c])=>[y*c-z*b,z*a-x*c,x*b-y*a]
  const rightAxis=forward=>unit(cross(forward,[0,1,0]))
  const forward=unit(sub(focus,eye)), right=rightAxis(forward), up=cross(right,forward)
  function project(p) {
    const offset=sub(p,eye)
    const scale=focal/dot(offset,forward)
    return [width/2+dot(offset,right)*scale, height/2-dot(offset,up)*scale]
  }

  // A cube with sharp edges is the common reference. Only show edges of
  // faces turned towards the eye. Luma adds a small geometric bevel.
  const c=Math.cos(box.yaw), s=Math.sin(box.yaw)
  const rotate=([x,y,z])=>[x*c+z*s,y,-x*s+z*c]
  const corner=signs=>project(rotate(signs).map((n,i)=>box.center[i]+n*box.size/2))
  const edges=[]
  for(let i=0;i<3;i++){
    const other=[0,1,2].filter(k=>k!==i)
    for(const a of [-1,1])for(const b of [-1,1]){
      const p=[0,0,0]
      p[other[0]]=a
      p[other[1]]=b
      if(!other.some(k=>dot(rotate(p.map((n,j)=>j===k?n:0)),sub(eye,box.center))>box.size/2))continue
      p[i]=-1
      const start=corner(p)
      p[i]=1
      edges.push([start,corner(p)])
    }
  }
  // Rays tangent to an off-axis sphere form a circle in 3D. Project that
  // circle point by point, including the perspective shift of its centre.
  const axis=sub(sphere.center,eye)
  const r=sphere.size/2
  const t=1-r*r/dot(axis,axis)
  const u=rightAxis(unit(axis)), v=cross(u,unit(axis))
  const rim=Array.from({length:128},(_,i)=>{
    const angle=2*Math.PI*i/128
    return project(eye.map((x,j)=>x+axis[j]*t+r*Math.sqrt(t)*(Math.cos(angle)*u[j]+Math.sin(angle)*v[j])))
  })
  const point=p=>p.map(x=>x.toFixed(2)).join(' ')
  const path=edges.map(([a,b])=>'M'+point(a)+'L'+point(b)).join('')+'M'+rim.map(point).join('L')+'Z'

  const round=n=>Number(n.toFixed(6))
  const toUE=([x,y,z])=>[-z,x,y]
  const cm=v=>toUE(v).map(n=>round(100*n))
  const angles=([x,y,z])=>({
    pitch:round(Math.atan2(z,Math.hypot(x,y))*deg), yaw:round(Math.atan2(y,x)*deg), roll:0,
  })
  const lightRay=toUE(scene.towardSun).map(x=>-x)
  const pose=({center,size,yaw,srgb,metallic,roughness})=>({
    centerCm:cm(center), sizeCm:round(100*size), yaw:round(-yaw*deg), srgb, metallic, roughness,
  })
  const ue={
    width,height, camera:{positionCm:cm(eye),targetCm:cm(focus), ...angles(toUE(sub(focus,eye))),
      horizontalFov:round(2*deg*Math.atan(width/2/focal))},
    box:pose(box), sphere:pose(sphere), ground:pose(scene.ground),
    light:{ray:lightRay,...angles(lightRay)},
  }
  // A receipt binds a user declaration to one file. It cannot certify how
  // that file was produced, or whether the lighting matches the target.
  function readReceipt(data, sha256) {
    const matches=(a,b)=>a===b || (a!=null && b!=null &&
      typeof a==='object' && typeof b==='object' && Array.isArray(a)===Array.isArray(b) &&
      Object.keys(a).length===Object.keys(b).length && Object.keys(a).every(k=>Object.hasOwn(b,k) && matches(a[k],b[k])))
    if(data?.schema!=='Luma-D03-1' || data.status!=='candidate' || !matches(ue,data.expected)){
      throw Error('Kayıt bu sahneye veya kadraja ait değil.')
    }
    if(!/^[0-9a-f]{64}$/.test(sha256) || !matches({format:'PNG',width,height,sha256},data.image)){
      throw Error('PNG bu kayıtla eşleşmiyor. Özgün görüntüyü seçin.')
    }
    const fields={}
    for (const [key,size] of Object.entries({version:60,device:150,lighting:600,settings:600})){
      const value=data.declared?.[key]
      if(typeof value!=='string' || !value.trim() || value.length>size || /[\r\n]/.test(value)){
        throw Error('Çekim bilgileri eksik veya geçersiz.')
      }
      fields[key]=value.trim()
    }
    if(!/^5\.\d+/.test(fields.version))throw Error('UE5 sürümünü kontrol edin.')
    return fields
  }
  return {scene,ue,project,edges,rim,path,readReceipt}
})()
