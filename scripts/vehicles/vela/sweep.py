"""Clearance test with a rounded tyre envelope, including the mounted aero kit."""
from tools import *
from math import tan
from mathutils.bvhtree import BVHTree
from shell import load
from clearance import data
from collections import defaultdict

def inspect(base,debug=False):
    verts,faces,labels=[],[],[]
    for name,v,f in load(base):
        faces.extend((f.astype(np.int64)+len(verts)).tolist())
        verts.extend(v.tolist())
        labels.extend([name]*len(f))
    v,f,l=data('vela-gt')
    labels.extend(l.tolist())
    faces.extend((np.asarray(f)+len(verts)).tolist())
    verts.extend(v.tolist())
    shell=BVHTree.FromPolygons(verts,faces,all_triangles=True)
    asset('tyre')
    half=[(.141,.237),(.141,.33),(.139,.351),(.134,.363),(.123,.376),(.111,.382),(.102,.384)]
    profile=[(-x,r) for x,r in half]+[(0,.386)]+list(reversed(half))
    profile.extend([(.105,.231),(-.105,.231),(-.141,.237)])
    lathe('rubber',O,X,profile,80)
    tyre,idx,_=data('tyre')
    del parts['tyre']
    from suspension import halfshaft
    halfshaft()
    cv,tri,_=data('kora-cv')
    del parts['kora-cv']
    issues=defaultdict(set)
    count=0
    for z,width in ((-1.485,.976),(1.314,.982)):
        for side in sides:
            x=width*side
            for ang in (range(-35,36,5) if z<0 else [0]):
                tan_a=tan(radians(ang))
                delta=atan2(tan_a,1-x*tan_a/2.799)
                c,s=cos(delta),sin(delta)
                rotated=tyre@np.array([[c,0,s],[0,1,0],[-s,0,c]])
                for travel in [-.118,-.078,-.038,0,.015,.03,.045,.058]:
                    pos=rotated+[x,.384+travel,z]
                    t=BVHTree.FromPolygons(pos.tolist(),idx,all_triangles=True)
                    count+=1
                    a=np.array([.324*side,.384,z])
                    b=np.array([x-.06*side*c,.384+travel,z-.06*side*s])
                    uy=(b-a)/.64
                    ux=np.cross(uy,[0,0,1]);ux/=np.linalg.norm(ux)
                    uz=np.cross(ux,uy);uz/=np.linalg.norm(uz)
                    v=cv@np.array([ux,uy,uz])+a
                    if BVHTree.FromPolygons(v.tolist(),tri,all_triangles=True).overlap(t):
                        issues[('cv',ang,travel) if debug else 'cv'].add((x,travel,ang))
                    for i,j in shell.overlap(t):
                        key=labels[i]
                        if debug and side<0 and (ang in (0,-35,35)) and travel in (0,.058):
                            hit=pos[idx[j]].mean(axis=0)
                            issues[(key,ang,travel)].add(tuple(hit.round(4).tolist()))
                        elif not debug:
                            issues[key].add((x,travel,ang))
    print("GT · swept tyre fit:",count,"poses,",len(issues),"contact groups",flush=True)
    for desc,points in sorted(issues.items()):
        samples=np.array(list(points))
        print(desc,len(samples),samples.min(axis=0),samples.max(axis=0),flush=True)
    if issues and not debug:
        raise ValueError('GT · check running gear')
    return dict(poses=count,steeringDeg=[-35,35],travelMetres=[-.118,.058],contacts=len(issues))
