import {readFileSync} from 'node:fs'

function cubic(a,b,c,d,t) {
  return b+t*.5*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)))
}

// Smooth parametric surfaces through the simulation grid. Keep the rest
// coordinates for UVs, including undercuts where projection would stretch.
export function fabric(name,layers=1) {
  const bytes=readFileSync(new URL('fabric/'+name+'.bin',import.meta.url))
  const w=bytes.readUInt16LE(),h=bytes.readUInt16LE(2)
  const stride=(w+1)*3,count=stride*(h+1)
  if(!w||!h||bytes.length!==4+2*layers*count)throw Error('Damaged rest pose: '+name)
  const points=Float64Array.from({length:count*layers},(_,i)=>bytes.readInt16LE(4+2*i)*.0001)
  return (u,v,layer=0)=>{
    const x=u*w,z=v*h,i=Math.floor(x),j=Math.floor(z),tx=x-i,tz=z-j
    const index=layer*count+i*3
    const row=k=>{
      const a=index+stride*k
      const b=i===0?a:a-3,c=i===w?a:a+3,d=i>=w-1?c:a+6
      return [0,1,2].map(t=>cubic(points[b+t],points[a+t],points[c+t],points[d+t],tx))
    }
    const A=row(Math.max(0,j-1)),B=row(j),C=row(Math.min(h,j+1)),D=row(Math.min(h,j+2))
    return A.map((a,k)=>cubic(a,B[k],C[k],D[k],tz))
  }
}
