"""Offline fit test against a continuous 37 inch envelope. The check is
deliberately conservative between tread blocks. Uses the same end frames
and Ackermann angles as the runtime, never the studio camera."""
import numpy as np
from math import atan2, tan, sin, cos, radians
from mathutils.bvhtree import BVHTree
from pathlib import Path
from tools import parts,merged,X,O,lathe
import tools
from export import HEIGHT

def data(key):
    points,faces,labels=[],[],[]
    for (section,finish),chunks in parts[key].items():
        v,_,_,f=merged(chunks)
        labels.extend([section+" / "+finish]*len(f))
        faces.extend((f+len(points)).tolist())
        points.extend(v.tolist())
    return np.asarray(points),faces,np.asarray(labels,dtype=object)

def envelope():
    tools.asset('sweep')
    # Full outside profile, then the inside of the barrel. Include 1 mm
    # for the small variation between the alternating shoulder blocks.
    half=[(.181,.202),(.181,.23),(.175,.336),(.175,.39),(.166,.426),(.152,.448),
          (.124,.465),(.10,.472),(.06,.474)]
    profile=[(-x,r) for x,r in half]+[(0,.474)]+list(reversed(half))
    profile.extend([(.116,.199),(.11,.194),(-.149,.18),(-.181,.202)])
    lathe("rubber",O,X,profile,72)
    g=data('sweep')
    del parts['sweep']
    return g

def inspect(links):
    pts,faces,titles=data('kora')
    body=BVHTree.FromPolygons(pts.tolist(),faces,all_triangles=True)
    local,faces,_=envelope()
    data_by_link={Path(l['model']).stem:data(Path(l['model']).stem) for l in links[0]['links']}
    collisions={}
    count=0
    damper=[]
    def overlap(tree,labels,tire,case,material):
        hits=tree.overlap(tire)
        if hits:
            ids=np.unique([h[0] for h in hits])
            for idx in ids:
                key=material+labels[idx]
                collisions.setdefault(key,set()).add(case)
    for key in ("kora-upright","kora-upright-alt"):
        v,f,l=data(key)
        overlap(BVHTree.FromPolygons(v.tolist(),f,all_triangles=True),l,
                BVHTree.FromPolygons(local.tolist(),faces,all_triangles=True),(0,0,0),key+" ")
    for i,w in enumerate(links):
        for angle in (range(-39,40,3) if not w['axle'] else [0]):
            t=tan(radians(angle))
            turn=atan2(t,1-w['center'][0]*t/2.845)
            ct,st=cos(turn),sin(turn)
            yaw=np.array([[ct,0,-st],[0,1,0],[st,0,ct]])
            for travel in [-.264,-.212,-.16,-.107,-.055,0,.048,.096,.144,.189]:
                hub=np.array(w['center'])+[0,HEIGHT+travel,0]
                points=local@yaw.T+hub
                tire=BVHTree.FromPolygons(points.tolist(),faces,all_triangles=True)
                case=(i,travel,angle)
                count+=1
                overlap(body,titles,tire,case,"")
                moving=[]
                for j,l in enumerate(w['links']):
                    name=Path(l['model']).stem
                    v,f,label=data_by_link[name]
                    a=np.array(l['chassis'])+[0,HEIGHT,0]
                    b=hub+(yaw@l['hub'] if l.get('steer') else l['hub'])
                    mode=l.get('mount','span')
                    if mode=='hub': a,b=b,a
                    d=np.linalg.norm(b-a)
                    if mode=="chassis": damper.append(d)
                    y=(b-a)/d
                    x=np.cross(y,[0,0,1]); x/=np.linalg.norm(x)
                    z=np.cross(x,y)
                    phi=radians(l.get('rollDeg',0))
                    r=np.array([x*cos(phi)-z*sin(phi),y*(d/l['length'] if mode=='span' else 1),
                                x*sin(phi)+z*cos(phi)])
                    vv=v@r+a
                    tree=BVHTree.FromPolygons(vv.tolist(),f,all_triangles=True)
                    overlap(tree,label,tire,case,str(j)+" "+name+"  ")
                    for k,other in enumerate(moving):
                        # Mating halves, common pivots and the spring's own seat
                        # are allowed to meet. Check the other pairs under load.
                        if k>=6 or (k,j) in ((0,2),(1,3),(0,9),(2,9)): continue
                        if tree.overlap(other):
                            collisions.setdefault(f"Link {k}/{j}",set()).add(case)
                    moving.append(tree)
                    if j in (6,7,8):
                        # The top clevis is intentionally clamped by two
                        # bolted plates on the chassis. Keep the joint, exclude
                        # only its socket area from the clearance test.
                        top=np.array(l['chassis'])+[0,HEIGHT,0]
                        for u,h in body.overlap(tree):
                            if titles[u].startswith("Suspension pick-ups") and np.linalg.norm(vv[f[h]].mean(axis=0)-top)<.079:
                                continue
                            collisions.setdefault(f'Spring {j} / '+titles[u],set()).add(case)
    # A rigid 555 mm ram must not punch through the top eye, nor
    # disconnect from its 558 mm housing at full droop.
    print(f"Damper eye centres: {min(damper):.4f}..{max(damper):.4f} m",flush=True)
    assert min(damper)>.555+.01 and max(damper)+.01<.555+.558
    print("Swept tyre fit:",count,"poses,",len(collisions),"contact groups",flush=True)
    for key,results in sorted(collisions.items()):
        cases=sorted(results)
        print("%-50s %2d   %s"%(key,len(cases),cases[:2]+cases[-1:]),flush=True)
    if collisions: raise ValueError('Check tyre, suspension and mounting points')
    return dict(poses=count,steeringDeg=[-39,39],travelMetres=[-.264,.189],
                damperMetres=[round(min(damper),6),round(max(damper),6)],contacts=len(collisions))
