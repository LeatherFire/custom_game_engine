// Rectangular charts from the vertex grid of each authored patch. Retain
// edge arc lengths. Equal parameter steps are not equal metres on a bevel.
const {max,min,round,hypot}=Math
function distances(p,base,w,h) {
  const x=new Float64Array(w+1),y=new Float64Array(h+1)
  for(let j=0;j<=h;j++)for(let i=0;i<=w;i++) {
    const k=3*(base+j*(w+1)+i)
    function d(n) {
      return hypot(p[k]-p[k-n],p[k+1]-p[k+1-n],p[k+2]-p[k+2-n])
    }
    if(i)x[i]+=d(3)/(h+1)
    if(j)y[j]+=d((w+1)*3)/(w+1)
  }
  for(const axis of [x,y])for(let i=1;i<axis.length;i++)axis[i]=axis[i-1]+max(.000001,axis[i])
  return {x,y}
}

function place(entries,size,scale,gutter){
  const pad=2*gutter
  for(const chart of entries) {
    const a=max(4,round(chart.mx*scale))+pad,b=max(4,round(chart.my*scale))+pad
    chart.rotated=b>a
    chart.w=max(a,b)
    chart.h=min(a,b)
  }
  // A tallest-first shelf, longest dimension horizontal. Original order
  // breaks ties, so layout does not depend on earlier trial sizes.
  const sorted=entries.slice().sort((a,b)=>b.h-a.h||b.w-a.w)
  const rows=[]
  let height=0
  for(const chart of sorted) {
    if(chart.w>size)return false
    let row
    for(let n=rows.length-1;n>=0;n--)if(rows[n].x+chart.w<=size){row=rows[n];break}
    if(!row) {
      if(height+chart.h>size)return false
      row={x:0,y:height}
      rows.push(row)
      height+=chart.h
    }
    chart.u=row.x+gutter+.5
    chart.v=row.y+gutter+.5
    row.x+=chart.w
  }
  return true
}
export function pack(files,size,gutter=4){
  const entries=[]
  for(const {mesh,weight=1} of files){
    for(const batch of mesh.batches) {
      if(!batch.charts?.length)continue
      const {p}=batch
      const planes=batch.charts.map(({base,w,h})=>({base,...distances(p,base,w,h)}))
      // Exclude very small, almost entirely specular fittings from the
      // light field. They remain live PBR surfaces and occluders.
      const area=planes.reduce((a,{x,y})=>a+x.at(-1)*y.at(-1),0)
      if(area<.021)continue
      const uv=batch.chartUV=new Uint16Array(2*p.length/3)
      for(const plane of planes) {
        const {x,y}=plane
        const d=weight*min(1.15,max(.29,Math.pow(x.at(-1)*y.at(-1)*9,.227)))
        entries.push({uv,...plane,mx:d*x.at(-1),my:d*y.at(-1)})
      }
    }
  }
  let lo=0,hi=size
  for(let i=0;i<17;i++){
    const mid=(lo+hi)/2
    if(place(entries,size,mid,gutter))lo=mid
    else hi=mid
  }
  if(!lo||!place(entries,size,lo,gutter))throw Error('Too many islands for this atlas')
  const quantize=d=>round(65535*d/size)
  for(const {uv,base,x,y,w,h,u,v,rotated} of entries){
    let k=2*base
    for(const b of y)for(const a of x) {
      const s=a/x.at(-1),t=b/y.at(-1)
      uv[k++]=quantize(u+(w-2*gutter-1)*(rotated?t:s))
      uv[k++]=quantize(v+(h-2*gutter-1)*(rotated?s:t))
    }
  }
  return {islands:entries.length,size,gutter,density:+lo.toFixed(3)}
}

export function record({doc,batches,view,texture},uri,matrix,range){
  for(const batch of batches) {
    const coords=batch.chartUV
    if(!coords)continue
    const prim=doc.meshes[0].primitives[batch.material]
    const m=doc.materials[batch.material]
    const used=doc.extensionsUsed??=[]
    if(!used.includes('LUMA_lightmap'))used.push('LUMA_lightmap')
    const data=view(Buffer.from(coords.buffer))
    doc.bufferViews[data].target=34962
    prim.attributes.TEXCOORD_1=doc.accessors.push({
      componentType:5123,type:'VEC2',normalized:true,count:coords.length/2,bufferView:data,
    })-1
    // Keep standard glTF renderers usable even on the lightmap-only charts.
    if(prim.attributes.TEXCOORD_0===undefined)prim.attributes.TEXCOORD_0=prim.attributes.TEXCOORD_1
    const ext=m.extensions??={}
    ext.LUMA_lightmap={matrix,range,texture:{...texture(uri),texCoord:1}}
  }
}
