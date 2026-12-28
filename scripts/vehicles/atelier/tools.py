"""Small surface tools for the Kora design. SI, X right, Y up, -Z forward.

All sections stay editable in Blender. Joining by finish and baking normals
happen only on the runtime copy, so there is no scene graph cost per screw.
"""
from math import cos, sin, pi, tau, sqrt, atan2, exp, radians, floor, ceil, hypot
from mathutils import Vector as V
from mathutils.geometry import tessellate_polygon
import numpy as np

X,Y,Z = V((1,0,0)),V((0,1,0)),V((0,0,1))
O = V((0,0,0))
sides = (-1,1)
parts = {}
group = "Kora"
part = "Chassis"

def asset(name):
    global group
    group = name
    parts.setdefault(group,{})

def section(name):
    global part
    part = name

def emit(finish, p, n, tex, faces):
    key = part, finish
    parts[group].setdefault(key, []).append((p,n,tex,faces))

def clamp(t):
    return min(1.,max(0.,t))

def mix(a,b,t):
    return a+(b-a)*t

def ramp(a,b,t):
    w=clamp((t-a)/(b-a))
    return w*w*(3-2*w)

def knots(points, x, ease=0.):
    """Monotone cubic Hermite, one coordinate per column."""
    k = next((i for i in range(len(points)-1) if x <= points[i+1][0]),len(points)-2)
    a,b = points[k:k+2]
    d=b[0]-a[0]
    t=clamp((x-a[0])/d)
    def slope(i,j):
        return (points[i+1][j]-points[i][j])/(points[i+1][0]-points[i][0])
    def tangent(i,j):
        if i==0 or i==len(points)-1:
            return slope(max(i-1,0),j)*(1-ease)
        l,r=slope(i-1,j),slope(i,j)
        return 2*l*r/(l+r) if l*r>0 else 0
    v = [mix(a[j],b[j],t*t*(3-2*t))+
         d*t*(1-t)*((1-t)*tangent(k,j)-t*tangent(k+1,j)) for j in range(1,len(a))]
    return v[0] if len(v)==1 else v

def arc(center, a,b,start=0,end=tau,n=32):
    c=V(center)
    return [c+a*cos(t)+b*sin(t) for t in np.linspace(start,end,n+1)]

def rounded(points, radius, steps=3):
    """Quadratic shoulders between straight landings. No repeated endpoint."""
    p=list(map(V,points))
    out=[]
    for i,b in enumerate(p):
        a,c=p[i-1],p[(i+1)%len(p)]
        r=radius[i] if isinstance(radius,(list,tuple)) else radius
        if r<=0:
            out.append(b)
            continue
        l=b+(a-b).normalized()*min(r,(a-b).length*.49)
        h=b+(c-b).normalized()*min(r,(c-b).length*.49)
        out.extend([l*(1-t)**2 + b*(2*t*(1-t)) + h*t*t for t in np.linspace(0,1,steps+1)])
    return out

def rectangle(w,h,r=0,n=3):
    a,b=w*.5,h*.5
    return rounded([(-a,-b),(a,-b),(a,b),(-a,b)],r,n)

def frame(axis, up=None):
    a=V(axis).normalized()
    up=V(up) if up is not None else (Y if abs(a.y)<.92 else Z)
    x=up.cross(a).normalized()
    return x,a.cross(x),a

def norm(a):
    return a/np.maximum(np.linalg.norm(a,axis=-1,keepdims=True),1e-18)

def grid(finish, rows, out=None, uv=None, *, reverse=False, close=False, loop=False):
    """Row × column surface. out is a witness direction for winding."""
    p=np.asarray(rows,dtype=np.float64)
    h,w=p.shape[:2]
    a,b,c,d=p[:-1,:-1],p[:-1,1:],p[1:,1:],p[1:,:-1]
    # Face area weighted across diagonals, identical shading on a wrap seam.
    u,v=c-a,d-b
    face=norm(np.cross(u,v))
    if out is not None:
        reverse = np.dot(face.reshape(-1,3).sum(axis=0),out)<0
    if reverse:
        face *= -1
    n=np.zeros_like(p)
    for dr,dc in [(0,0),(0,1),(1,1),(1,0)]:
        n[dr:dr+h-1, dc:dc+w-1] += face
    if close:
        n[:,0] = n[:,-1] = n[:,0]+n[:,-1]
    if loop:
        n[0] = n[-1] = n[0]+n[-1]
    n=norm(n)
    ii=np.arange(w*h,dtype=np.int32).reshape(h,w)[:-1,:-1].ravel()
    f=(ii[:,None]+np.array([0,1,w+1,0,w+1,w],dtype=np.int32)).reshape(-1,3)
    if reverse: f=f[:,::-1]
    if uv is None:
        tex=np.stack(np.meshgrid(np.linspace(0,1,w),np.linspace(0,1,h)),axis=-1)
    elif callable(uv):
        tex=np.array([[uv(*v) for v in row] for row in p])
    else:
        tex=np.asarray(uv)
    emit(finish,p.reshape(-1,3),n.reshape(-1,3),tex.reshape(-1,2),f)

def patch(finish, fn, nu,nv, out=None, uv=None, **kwargs):
    u=np.linspace(0,1,nu+1) if isinstance(nu,int) else nu
    v=np.linspace(0,1,nv+1) if isinstance(nv,int) else nv
    grid(finish,[[fn(x,y) for x in u] for y in v],out,uv,**kwargs)

def cap(finish, pts, out, uv=None, concave=False):
    p=np.asarray(pts,dtype=np.float64)
    k=len(p)
    if concave:
        f=np.asarray(tessellate_polygon([list(map(V,pts))]),dtype=np.int32)
        if len(f)==0:
            raise ValueError("Empty cap")
    else:
        p=np.vstack([p,p.mean(axis=0)])
        i=np.arange(k,dtype=np.int32)
        f=np.stack([np.full(k,k),i,(i+1)%k],axis=-1)
    n=np.cross(p[f[:,1]]-p[f[:,0]],p[f[:,2]]-p[f[:,0]]).sum(axis=0)
    if np.dot(n,out)<0:
        f=f[:,::-1]
        n=-n
    if np.dot(n,n)<1e-24: return
    if uv is None:
        x,y,_=frame(n)
        tex=p @ np.array([x,y]).T
    else:
        tex=np.array([uv(*v) for v in p])
    emit(finish,p,np.tile(norm(n),(len(p),1)),tex,f)

def rail(finish, points, radius, n=10, ends=True, loop=False, up=None):
    """Parallel-transport circular sweep. Its first axis is along the path."""
    pts=list(map(V,points))
    if loop:
        if (pts[0]-pts[-1]).length<1e-6: pts.pop()
        pts.append(pts[0])
    rings=[]
    angles=np.linspace(0,tau,n+1)
    for i,b in enumerate(pts):
        a = pts[i-1] if i>0 else (pts[-2] if loop else b)
        c = pts[i+1] if i+1<len(pts) else (pts[1] if loop else b)
        t=((b-a).normalized()+(c-b).normalized()).normalized()
        if i==0:
            x,y,_=frame(t,up)
            start=t
        else:
            y=t.cross(x).normalized()
            x=y.cross(t)
        if loop and i==len(pts)-1:
            rings.append(rings[0])
        else:
            r=radius[i] if isinstance(radius,(tuple,list)) else radius
            rings.append([b+(x*cos(a)+y*sin(a))*r for a in angles])
    grid(finish,rings,close=True,loop=loop)
    if ends and not loop:
        cap(finish,rings[0][:-1],-start)
        cap(finish,rings[-1][:-1],t)

def lathe(finish, base, axis, profile, n=32, caps=False, phase=0, uv=None, reverse=False):
    """Revolve (distance, radius) about the positive axis."""
    x,y,z=frame(axis)
    t=np.linspace(phase,phase+tau,n+1)
    radial=np.outer(np.cos(t),x)+np.outer(np.sin(t),y)
    rows=np.array([np.array(base) + np.array(z)*d + r*radial for d,r in profile])
    grid(finish,rows,uv=uv,close=True,reverse=reverse)
    if caps:
        cap(finish,rows[0,:-1],-z)
        cap(finish,rows[-1,:-1],z)

def rod(finish, a,b, radius,n=12, bevel=0., caps=True):
    a,b=V(a),V(b)
    d=(a-b).length
    if d<1e-7: return
    h=min(radius*.8,d*.4,bevel)
    prof=[(0,radius-h),(h,radius),(d-h,radius),(d,radius-h)] if h else [(0,radius),(d,radius)]
    lathe(finish,a,b-a,prof,n,caps)

def ring(finish, pos, axis, radius, thickness, n=32, k=8):
    x,y,z=frame(axis)
    rail(finish,arc(pos,x*radius,y*radius,n=n),thickness,k,loop=True,up=z)

def mould(finish, boundary, mapper, thick, bevel=0., out=None, base=True, top=True, uv=None, concave=False):
    """Extrude a 2D outline through a local surface map(u,v,h)."""
    p=list(map(V,boundary))
    q=[]
    e=min(thick*.49,bevel)
    for i,b in enumerate(p):
        a,c=p[i-1],p[(i+1)%len(p)]
        u,v=(b-a).normalized(),(c-b).normalized()
        normal=V((-u.y-v.y,u.x+v.x))/max(.45,1+u.dot(v))
        q.append(normal*e)
    # The polygon may have been sketched clockwise.
    if sum(a.x*b.y-a.y*b.x for a,b in zip(p,p[1:]+p[:1]))<0:
        q=[-v for v in q]
    profile=[(0,1),(e,0),(thick-e,0),(thick,1)] if e else [(0,0),(thick,0)]
    rows = [[V(mapper(*(b+v*d),h)) for b,v in zip(p,q)] for h,d in profile]
    norm_dir=V(out) if out is not None else (V(mapper(*p[0],thick))-V(mapper(*p[0],0)))
    edge=rows[0][1]-rows[0][0]
    ref=V((0,0,0))
    for i,b in enumerate(rows[0]):
        ref+=(b-rows[0][0]).cross(rows[0][(i+1)%len(p)]-rows[0][0])
    if len(p)==4 and e==0:
        # Keep square corners sharp.
        for i in range(4):
            grid(finish,[[r[i-1],r[i]] for r in rows],reverse=ref.dot(norm_dir)<0,uv=uv)
    else:
        grid(finish,[r+[r[0]] for r in rows],reverse=ref.dot(norm_dir)<0,close=True,uv=uv)
    if base: cap(finish,rows[0],-norm_dir,uv,concave)
    if top: cap(finish,rows[-1],norm_dir,uv,concave)

def plane(c,u,v,normal=None):
    c,u,v=V(c),V(u),V(v)
    n=u.cross(v).normalized() if normal is None else V(normal)
    return lambda x,y,h: c+u*x+v*y+n*h

def pad(finish,c,w,h,d,r=0.,bevel=0.,u=X,v=Y,n=3,base=True):
    u,v=V(u),V(v)
    z=u.cross(v).normalized()
    mould(finish,rectangle(w,h,r,n),plane(V(c)-z*(d*.5),u,v),d,bevel,z,base)

def fastener(pos,axis,r=.009,washer=True, finish="inox"):
    a=V(axis).normalized()
    p=V(pos)
    if washer:
        rod("gunmetal",p-a*(r*.15),p+a*(r*.27),r*1.48,10)
    rod(finish,p+a*(r*.12 if washer else -.12*r),p+a*(r*.96),r,6,.13*r,True)
    if washer and r>.009:
        rod("socket",p+a*(r*.945),p+a*(r*.99),r*.51,6)

def path(finish, points, r, bend=.025, n=10, steps=4, loop=False):
    pts=rounded(points,bend,steps)
    if not loop:
        pts=[V(points[0])]+pts[steps+1:-(steps+1)]+[V(points[-1])]
    rail(finish,pts,r,n,loop=loop)

def merged(chunks):
    p,n,uv,f=zip(*chunks)
    idx=np.cumsum([0]+[len(v) for v in p[:-1]])
    f=np.vstack([v+i for v,i in zip(f,idx)])
    p=np.vstack(p)
    n=np.vstack(n)
    uv=np.vstack(uv)
    a,b,c=p[f].transpose(1,0,2)
    area=np.cross(b-a,c-a)
    ok=(area*area).sum(axis=1)>1.e-22
    f=f[ok]
    weak=np.linalg.norm(n,axis=1)<.5
    if np.any(weak):
        fix=np.zeros_like(n)
        for col in f.T:
            np.add.at(fix,col,area[ok])
        n[weak]=norm(fix[weak])
        n[np.linalg.norm(n,axis=1)<.5]=[0,1,0]
    assert np.isfinite(p).all() and np.isfinite(n).all() and np.isfinite(uv).all()
    return p.astype('<f4'),n.astype('<f4'),uv.astype('<f4'),f.astype('<u4')
