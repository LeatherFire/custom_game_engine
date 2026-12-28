"""Sample the authored paint shell, preserving the original references."""
from tools import *
from mathutils import Matrix,Quaternion
from mathutils.bvhtree import BVHTree
from functools import lru_cache
import json

def load(file,resize=None):
    raw=bytearray(file.read_bytes())
    touched=set()
    end=20+int.from_bytes(raw[12:16],'little')
    doc=json.loads(raw[20:end])
    def values(i):
        item=doc['accessors'][i]
        view=doc['bufferViews'][item['bufferView']]
        start=end+8+view.get('byteOffset',0)+item.get('byteOffset',0)
        kind={5123:'<u2',5125:'<u4',5126:'<f4'}[item['componentType']]
        n={'SCALAR':1,'VEC3':3,'VEC4':4,'VEC2':2}[item['type']]
        step=view.get('byteStride',n*np.dtype(kind).itemsize)
        return np.ndarray((item['count'],n),kind,raw,start,(step,np.dtype(kind).itemsize))
    def visit(i,prev):
        node=doc['nodes'][i]
        mat=Matrix.Identity(4)
        if 'matrix' in node:
            mat=Matrix(np.array(node['matrix']).reshape(4,4).T)
        else:
            x,y,z,w=node.get('rotation',[0,0,0,1])
            mat=Matrix.LocRotScale(node.get('translation',[0,0,0]),Quaternion([w,x,y,z]),[1,1,1])
        m=prev@mat
        if 'mesh' in node:
            for p in doc['meshes'][node['mesh']]['primitives']:
                a=values(p['attributes']['POSITION'])
                if resize:
                    from arches import apply
                    # All referenced position buffers belong to distinct meshes.
                    key=p['attributes']['POSITION']
                    assert key not in touched
                    touched.add(key)
                    attrs={name:values(i) for name,i in p['attributes'].items()}
                    apply(attrs,np.asarray(m))
                    for name,i in p['attributes'].items():
                        if 'min' in doc['accessors'][i]:
                            doc['accessors'][i].update(min=attrs[name].min(axis=0).tolist(),
                                                       max=attrs[name].max(axis=0).tolist())
                v=a@np.asarray(m)[:3,:3].T+np.asarray(m)[:3,3]
                yield node.get('name',str(i)),v,values(p['indices']).reshape(-1,3)
        for child in node.get('children',[]): yield from visit(child,m)
    for key in doc['scenes'][0]['nodes']:
        yield from visit(key,Matrix.Translation((0,.62,0)))

    if resize:
        from arches import save
        save(doc,raw[end:],resize)

def body(file,report=False,resize=None):
    global shell
    verts=[]
    tris=[]
    for name,points,idx in load(file,resize):
        if not name.startswith('Body') and name not in ('License Plate','Axles'): continue
        if report:
            print(name,points.min(axis=0).astype(float).round(3).tolist(),points.max(axis=0).astype(float).round(3).tolist())
        tris.extend((idx.astype(np.int64)+len(verts)).tolist())
        verts.extend(points.tolist())
    shell=BVHTree.FromPolygons(verts,tris,all_triangles=True)

@lru_cache(None)
def panel(x,y,s):
    p=shell.ray_cast((x,y,4*s),(0,0,-s),3.0)[0]
    return p.z if p is not None else None

@lru_cache(None)
def top(x,z):
    p=shell.ray_cast((x,3,z),(0,-1,0),3.)[0]
    return p.y if p is not None else None

@lru_cache(None)
def side(z,y,s):
    p=shell.ray_cast((3*s,y,z),(-s,0,0),2.294)[0]
    return p.x if p is not None else None
