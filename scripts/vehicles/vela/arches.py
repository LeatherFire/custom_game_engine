"""Widen the two arches of the licensed car. Deform in metric space across
part seams, then pull the tangent frames back into the original node space."""
import json,struct
import numpy as np
from tools import norm

def blend(a,b,x):
    t=np.clip((x-a)/(b-a),0,1)
    return t*t*(3-2*t)

def arch(p):
    x,y,z=p.T
    ax=np.abs(x)
    dz=z-np.where(z<0,-1.485,1.314)
    r=np.abs(dz)
    flank=blend(.436,.704,ax)*blend(.936,.386,r)
    upper=blend(.279,.694,y)*blend(1.208,.934,y)
    # Lift painted wings and the wheel tubs together. Flare towards the
    # outer lip only, keeping the width available inside at full lock.
    lift=np.where(z<0,.041,.036)*flank*upper
    flare=.021*flank*blend(.844,1.09,ax)*blend(.326,.705,y)*blend(1.164,.873,y)
    reach=flank*blend(1.031,.753,y)*blend(.298,.511,y)
    return p+np.column_stack([np.sign(x)*flare,lift,dz*.054*reach])

def apply(attributes,matrix):
    a=matrix[:3,:3]
    b=np.linalg.inv(a)
    pos=attributes['POSITION']
    p=pos@a.T+matrix[:3,3]
    warped=arch(p)
    if not np.any(warped!=p):
        orthogonalize(attributes)
        return
    cols=[]
    for shift in np.eye(3)*.0002:
        cols.append((arch(p+shift)-arch(p-shift))/.0004)
    local=b@np.stack(cols,axis=2)@a
    assert np.all(np.linalg.det(local)>.15)
    pos[:]=(warped-matrix[:3,3])@b.T
    n=attributes['NORMAL']
    n[:]=norm(np.einsum('ki,kij->kj',n,np.linalg.inv(local)))
    if 'TANGENT' in attributes:
        t=attributes['TANGENT'][:,:3]
        t[:]=norm(np.einsum('ki,kji->kj',t,local))
    orthogonalize(attributes)

def orthogonalize(attributes):
    # The source has non-orthogonal frames even on unmoved trim. Preserve
    # both UV handedness and the tangent's direction in the surface plane.
    if 'TANGENT' not in attributes:return
    n=norm(attributes['NORMAL'].astype(np.float64))
    t=attributes['TANGENT'][:,:3]
    projected=t-n*np.sum(t*n,axis=1)[:,None]
    assert np.all(np.linalg.norm(projected,axis=1)>1.e-6)
    t[:]=norm(projected)
    assert np.max(abs((n*t).sum(axis=1)))<.00001

def save(doc,binary,file):
    meta=json.dumps(doc,separators=(',',':'),allow_nan=False).encode()
    meta+=b' '*(-len(meta)%4)
    with file.open('wb') as f:
        f.write(struct.pack('<5I',0x46546c67,2,20+len(meta)+len(binary),len(meta),0x4e4f534a))
        f.write(meta)
        f.write(binary)
