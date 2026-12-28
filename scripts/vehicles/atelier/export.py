"""Produce indexed, optically consistent glTF from the editable sections."""
from tools import *
from paint import finishes, rgb
from graphics import textures
from functools import lru_cache
from mathutils.bvhtree import BVHTree
import json
import struct

maps=lru_cache(None)(textures)

def occlusion(name, material_batches, rays, radius=None):
    # Bake only short-range self-occlusion. Never bake position, sky or
    # neighbouring parts into a moving tyre or suspension component.
    if not rays or radius is None and name not in ('kora','kora-wheel','kora-upright','kora-upright-alt',
                                'vela-gt','vela-wheel','vela-caliper','vela-caliper-alt'):
        return {}
    p,f=[],[]
    count=0
    def unbaked(mat):
        return 'glass' in finishes[mat][3:] or mat in ('screen','led','tail','reverse','rev-limit','lcd','stop','back-up')
    for mat,(v,_,_,idx) in material_batches.items():
        if unbaked(mat):continue
        p.extend(v.tolist())
        f.extend((idx+count).tolist())
        count+=len(v)
    tree=BVHTree.FromPolygons(p,f,all_triangles=True)
    del p,f
    basis=[(sqrt((i+.5)/rays)*cos(i*2.399963),sqrt((i+.5)/rays)*sin(i*2.399963),
            sqrt(1-(i+.5)/rays)) for i in range(rays)]
    if radius is None: radius=.195 if name=='kora' else .063
    table={}
    for mat,(v,normal,_,_) in material_batches.items():
        if unbaked(mat):continue
        tint=[]
        for point,n in zip(v.tolist(),normal.tolist()):
            x,y,z=frame(n)
            start=V(point)+z*.00085
            occ=0
            for u,w,t in basis:
                dist=tree.ray_cast(start,x*u+y*w+z*t,radius)[3]
                if dist is not None:
                    occ+=1-(dist/radius)**1.42
            c=round(255*(1-.85*occ/rays))
            tint.append([c,c,c,255])
        table[mat]=np.array(tint,dtype='u1')
    return table

def laminate(p,n,uv,f):
    """Close each panel with the inner surface and its cut edge."""
    inner=len(p)
    boundary=set()
    for a,b,c in f.tolist():
        for x,y in ((a,b),(b,c),(c,a)):
            if (y,x) in boundary:
                boundary.remove((y,x))
            else:
                assert (x,y) not in boundary
                boundary.add((x,y))
    sides=[]
    for a,b in sorted(boundary):
        sides.extend([(b,a,a+inner),(b,a+inner,b+inner)])
    faces=np.vstack((f,f[:,::-1]+inner,np.array(sides,dtype='<u4')))
    # The UVs and cut direction stay identical on both faces of a sheet.
    return (np.vstack((p,p-n*GLASS_DEPTH)),np.vstack((n,-n)),
            np.vstack((uv,uv)),faces)

def frames(p,n,uv,f):
    """Bake tangent frames from the actual mapped UVs. Mirrored islands
    may touch at a vertex. Give the two directions separate handedness."""
    a,b,c=f.T
    u=uv[b].astype('f8')-uv[a]
    v=uv[c].astype('f8')-uv[a]
    det=u[:,0]*v[:,1]-u[:,1]*v[:,0]
    neg=det < -1.e-12
    seam=np.intersect1d(f[neg],f[~neg])
    remap=np.arange(len(p),dtype='<u4')
    remap[seam]=np.arange(len(seam))+len(p)
    vertices=np.concatenate((np.arange(len(p)),seam))
    out=f.copy()
    out[neg]=remap[f[neg]]
    e1=p[b].astype('f8')-p[a]
    e2=p[c].astype('f8')-p[a]
    inv=np.divide(1.,det,out=np.zeros_like(det),where=np.abs(det)>1.e-12)
    t=(e1*v[:,1:]-e2*u[:,1:])*inv[:,None]
    tangent=np.zeros((len(vertices),3))
    for col in out.T:
        np.add.at(tangent,col,t)
    normal=norm(n[vertices].astype('f8'))
    tangent-=normal*(tangent*normal).sum(axis=1)[:,None]
    bad=np.linalg.norm(tangent,axis=1)<1.e-9
    least=np.eye(3)[np.argmin(np.abs(normal[bad]),axis=1)]
    tangent[bad]=np.cross(normal[bad],least)
    tangent=norm(tangent)
    hand=np.ones(len(vertices))
    hand[out[neg]]=-1.
    assert np.all(np.ptp(hand[out],axis=1)==0)
    assert np.max(abs((tangent*normal).sum(axis=1)))<.0001
    assert np.min(np.linalg.norm(tangent,axis=1))>.9999
    return vertices,out,np.column_stack((tangent,hand)).astype('<f4')

def export(path,name,source,rays,*,maps=maps,occlusion_radius=None):
    doc={'asset':{'version':'2.0','generator':'Luma / Vehicles','copyright':'Luma contributors, MPL-2.0'},
        'scene':0,'scenes':[{'nodes':[0]}],'nodes':[{'name':name,'mesh':0}],
        'meshes':[{'name':name,'primitives':[]}],'materials':[],'accessors':[],'bufferViews':[]}
    data=bytearray()
    def view(chunk):
        i=len(doc['bufferViews'])
        doc['bufferViews'].append({'buffer':0,'byteLength':len(chunk),'byteOffset':len(data)})
        data.extend(chunk)
        data.extend(bytes(-len(data)%4))
        return i
    def acc(arr,kind,bounds=False):
        dim={'SCALAR':1,'VEC3':3,'VEC2':2,'VEC4':4}[kind]
        gl_type={'f':5126,'H':5123,'I':5125,'B':5121}[arr.dtype.char]
        m={'bufferView':view(arr.tobytes()),'componentType':gl_type,'count':arr.size//dim,'type':kind}
        doc['bufferViews'][m['bufferView']]['target']=34963 if kind=='SCALAR' else 34962
        if bounds:
            m.update(min=arr.min(axis=0).tolist(),max=arr.max(axis=0).tolist())
        if gl_type==5121: m['normalized']=True
        doc['accessors'].append(m)
        return len(doc['accessors'])-1
    def texture(key,kind):
        i=len(doc.setdefault('textures',[]))
        doc.setdefault('images',[]).append({'name':key+'-'+kind,'mimeType':'image/png',
            'bufferView':view(maps(key)[kind])})
        doc['textures'].append({'source':i})
        return {'index':i}
    def material(key):
        color,metal,rough,*extra=finishes[key]
        pbr={'baseColorFactor':rgb(color)+[1],'metallicFactor':metal,'roughnessFactor':rough}
        m={'pbrMetallicRoughness':pbr,'name':key}
        if 'base' in maps(key): pbr['baseColorTexture']=texture(key,'base')
        if 'normal' in maps(key): m['normalTexture']=texture(key,'normal')
        if 'emission' in maps(key): m['emissiveTexture']=texture(key,'emission')
        if 'clear' in extra:
            m['extensions']={'KHR_materials_clearcoat':{'clearcoatFactor':.84,'clearcoatRoughnessFactor':.139}}
        if 'glass' in extra:
            m['extensions']={'KHR_materials_transmission':{'transmissionFactor':.94},
                'KHR_materials_volume':{'thicknessFactor':GLASS_DEPTH},'KHR_materials_ior':{'ior':1.49}}
            if 'sheet' in extra:
                # Parallel interfaces. Keep Fresnel and tint, with the glTF
                # thin-wall path for panes that need no interior ray march.
                del m['extensions']['KHR_materials_volume']
                m['doubleSided']=True
        if 'holes' in extra:
            m.update(doubleSided=True,alphaMode='MASK',alphaCutoff=.45)
        if extra and isinstance(extra[0],tuple): m['emissiveFactor']=extra[0]
        for ext in m.get('extensions',{}):
            if ext not in doc.setdefault('extensionsUsed',[]): doc['extensionsUsed'].append(ext)
        doc['materials'].append(m)
        return len(doc['materials'])-1

    sections={}
    for (part,mat),chunks in source.items():
        sections.setdefault(mat,[]).extend(chunks)
    batches={mat:merged(chunks) for mat,chunks in sections.items()}
    ao=occlusion(name,batches,rays,occlusion_radius)
    totals=[0,0]
    for key,(p,n,uv,f) in batches.items():
        if name=='kora': p[:,1]-=HEIGHT
        if key=='carbon':
            # UVs in metres for planar trim, normalized for small vents.
            uv*=9
        if key=='weave': uv*=3
        if key=='cast': uv*=2
        extra=finishes[key][3:]
        if 'glass' in extra and 'sheet' not in extra: p,n,uv,f=laminate(p,n,uv,f)
        color=ao.get(key)
        tangent=None
        if 'normal' in maps(key):
            rows,f,tangent=frames(p,n,uv,f)
            p,n,uv=p[rows],n[rows],uv[rows]
            if color is not None: color=color[rows]
        totals[0]+=len(p)
        totals[1]+=len(f)
        attrs={'POSITION':acc(p,'VEC3',True),'NORMAL':acc(n,'VEC3')}
        if maps(key): attrs['TEXCOORD_0']=acc(uv,'VEC2')
        if color is not None: attrs['COLOR_0']=acc(color,'VEC4')
        if tangent is not None: attrs['TANGENT']=acc(tangent,'VEC4')
        indices=acc(f.astype('<u2') if len(p)<65535 else f,'SCALAR')
        doc['meshes'][0]['primitives'].append({'attributes':attrs,'indices':indices,'material':material(key)})
    doc['buffers']=[{'byteLength':len(data)}]
    meta=json.dumps(doc,separators=(',',':'),allow_nan=False).encode()
    meta+=b' '*(-len(meta)%4)
    with path.open('wb') as out:
        out.write(struct.pack('<5I',0x46546c67,2,28+len(meta)+len(data),len(meta),0x4e4f534a))
        out.write(meta)
        out.write(struct.pack('<2I',len(data),0x004e4942))
        out.write(data)
    print(f'{name:22} {totals[0]:8} v {totals[1]:8} t {len(batches):3} finishes {len(data)/1e6:5.2f} MB',flush=True)

HEIGHT=.812
GLASS_DEPTH=.009
