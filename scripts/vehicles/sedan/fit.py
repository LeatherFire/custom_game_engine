"""Offline checks in assembly coordinates (metres). No part name is needed
in the game engine. This file only validates the example vehicle."""
from layout import *
from running import wheel_sets,pose
from mathutils.bvhtree import BVHTree
from clearance import data
from math import tan
from collections import Counter
from pathlib import Path
import json

def mesh(*ids):
    pos,idx,labels=[],[],[]
    total=0
    for k in ids:
        if k not in parts:continue
        p,f,l=data(k)
        pos.append(p);idx.append(np.asarray(f)+total)
        labels.extend(k+' / '+s for s in l)
        total+=len(p)
    return np.concatenate(pos),np.concatenate(idx),np.asarray(labels,dtype=object)

def tree(p,f):
    return BVHTree.FromPolygons(p.tolist(),f.tolist(),all_triangles=True)

def tread():
    asset('tyre-envelope')
    profile=[(.116,.197),(.116,.29),(.114,.337),(.108,.353),(.09,.369),
        (.072,.371),(.035,.372)]
    ring=[(-x,r)for x,r in profile]+[(0,.372)]+list(reversed(profile))
    ring+=[(.098,.194),(-.098,.194),(-.116,.197)]
    lathe('seal',O,X,ring,80)
    result=mesh('tyre-envelope')
    del parts['tyre-envelope']
    return result

def wheels(brief=False):
    p,f,label=mesh('chassis','shell','interior',*DOOR)
    body=tree(p,f)
    local,faces,_=tread()
    linked={}
    hits={}
    counts=Counter()
    span=[]
    longest=0.
    def compare(hull,names,swept,case):
        for j in {a for a,_ in hull.overlap(swept)}:
            hits.setdefault(names[j],set()).add(case)
    for key in ('hub','hub-right'):
        v,i,l=mesh(key)
        compare(tree(v,i),l,tree(local,faces),-1)
    for i,w in enumerate(wheel_sets()):
        if brief and w['flip']:continue
        for angle in (([-30,0,30] if brief else range(-30,31,2))if not w['axle']else [0]):
            t=tan(radians(angle))
            turn=-atan2(t,1-w['center'][0]*t/(REAR-FRONT))
            longest=max(longest,abs(turn))
            ct,st=cos(turn),sin(turn)
            yaw=np.array([[ct,0,st],[0,1,0],[-st,0,ct]])
            for travel in ([-.102,0,.075] if brief else [-.102,-.085,-.067,-.049,-.022,0,.016,.032,.052,.066,.075]):
                hub=np.asarray(w['center'])+[0,RIDE+travel,0]
                swept=tree(local@yaw.T+hub,faces)
                counts[i]+=1
                case=(i,angle,travel)
                compare(body,label,swept,case)
                for d in w['links']:
                    name,a,x,y,z,k=pose(w,d,travel,turn)
                    if name not in linked:linked[name]=mesh(name)
                    pts,ids,names=linked[name]
                    if name=='spring':span.append(k*d['length'])
                    compare(tree(pts@np.asarray([x,y*k,z])+np.array(a),ids),names,swept,case)
    print('Wheel envelope:',sum(counts.values()),'collisions',len(hits),flush=True)
    for name,poses in sorted(hits.items()):
        print(name,len(poses),'|',sorted(poses)[:3],flush=True)
    return dict(poses=sum(counts.values()),byCorner=list(counts.values()),maxLockDeg=round(longest*180/pi,5),
        minSpringMm=round(min(span)*1000,3),maxSpringMm=round(max(span)*1000,3),collisions=len(hits))

def hinges(brief=False):
    import mathutils
    p,f,titles=mesh('chassis','shell','interior','roof','grille','honeycomb')
    solid=tree(p,f)
    result={}
    moving={}
    for name,pivot,axis,limit,*_ in panel_specs():
        if not limit:continue
        v,i,label=mesh(name,name+'-upper')
        def at(frac,c=np.array(pivot),axis=axis,angle=limit,v=v,f=i):
            r=np.asarray(mathutils.Matrix.Rotation(radians(angle)*frac,3,axis))
            return tree((v-c)@r.T+c,f)
        moving[name]=(at,label)
    # A 5% step can miss the first degrees of travel where the seals and
    # fender hem are nearest. Sample the start of the adjacent door's sweep
    # more densely too. Keep only that side's set of BVHs in memory.
    fractions=[0,.01,.025,.05,.1,.25,.5,1] if brief else sample(0,1,100)
    adjacent_steps=[0,.02,.5,1] if brief else [0,.01,.02,.03,.04,.05,.075,.1,.15,.2,.3,.4,.5,.6,.7,.8,.9,1]
    for name,(at,label)in moving.items():
        if brief and name.endswith('right'):continue
        others=[(solid,titles)]
        if name in DOOR:
            adjacent=door(1 if name.startswith('front')else 0,-1 if name.endswith('left') else 1)
            neighbor,l=moving[adjacent]
            others.extend((neighbor(t),l)for t in adjacent_steps)
        issues={}
        for opening in fractions:
            hull=at(opening)
            for frame,names in others:
                pairs=frame.overlap(hull)
                for a,b in {(names[j],label[k])for j,k in pairs}:
                    issues.setdefault(a+' × '+b,set()).add(round(opening,3))
        print(name,'overlaps',len(issues),flush=True)
        for k,v in sorted(issues.items(),key=lambda t:-max(t[1])):
            print(f'{min(v):.2f} .. {max(v):.2f}',k,flush=True)
        result[name]=dict(poses=len(fractions),adjacent=len(others)-1,atRest=sum(0. in v for v in issues.values()),
                          inMotion=sum(max(v)>0 for v in issues.values()),atFull=sum(1. in v for v in issues.values()))
    return result

def instruments(brief):
    import mathutils,console
    # Test full rotations against the column, stalks, cowl, seats and doors.
    # Include the parked marker when checking the sweep of the needle.
    result={}
    for name,(pivot,axis,limit) in console.instrument_slots().items():
        p,f,titles=mesh('interior','shell','roof',*DOOR,'selector',
                         'speed' if name=='steering' else 'steering')
        body=tree(p,f)
        v,idx,labels=mesh(name)
        start,n=(-1,144) if name=='steering' else (0,60)
        values=sample(start,1,8 if brief else n)
        faults=set()
        for fraction in values:
            mat=np.asarray(mathutils.Matrix.Rotation(limit*fraction,3,axis))
            part=tree((v-np.asarray(pivot))@mat.T+np.asarray(pivot),idx)
            for a,b in body.overlap(part):
                faults.add(titles[a]+' × '+labels[b])
        print(name,len(values),'poses',sorted(faults),flush=True)
        result[name]=dict(poses=len(values),overlaps=len(faults))
    positions=[]
    p,f,_=mesh('interior')
    panel=tree(p,f)
    marker,idx,_=mesh('selector')
    for gear in (-1,0,1):
        centre=console.marker(gear)
        assert not panel.overlap(tree(marker+np.asarray(centre-console.marker(1)),idx))
        positions.append(round(centre.x*1000,4))
    assert positions[0]<positions[1]<positions[2]
    result['selectorMm']=positions
    return result

def trim_clearance():
    """Check the visible surfaces even when both pieces are rigidly
    mounted on one panel. The pedestal meets the plastic housing. It must
    never break through the mirror. Likewise for the liner and wing tops.
    """
    def group(assembly,section,finish=None):
        chunks=[chunk for (part,material),items in parts[assembly].items()
                if part==section and finish in (None,material) for chunk in items]
        if not chunks:raise ValueError((assembly,section,finish))
        v,_,_,f=merged(chunks)
        return tree(v,f)
    tests={}
    for name in DOOR[:2]:
        pedestal=group(name,'Remote mirror  /  pedestal')
        glass=group(name,'Remote mirror  /  satin cap and glass','mirror')
        tests[name+'-mirror']=len(glass.overlap(pedestal))
    lining=group('shell','Corner  /  lamp return','seal')
    for name,section in [('front','Hood rail'),('rear','Rear shoulder')]:
        tests[name+'-rail']=len(group('shell',section,'sterling').overlap(lining))
    windshield=group('roof','Bonded windscreen','canopy')
    for name,section in [('spindles','sprung link and spindle'),('blades','blade and articulated yokes')]:
        tests[name]=len(group('shell','Wiper  /  '+section).overlap(windshield))
    print('Fixed trim overlaps',tests,flush=True)
    assert not any(tests.values()),'Body trim intersects a visible surface'
    return tests

def report(out,brief):
    result={'wheels':wheels(brief),'hinges':hinges(brief),'cluster':instruments(brief),'trim':trim_clearance()}
    (out/'fit.json').write_text(json.dumps(result,indent=2)+'\n')
    if not brief:
        assert not any(result['cluster'][k]['overlaps'] for k in ('steering','speed')), 'Instrument clearance'
        assert result['wheels']['collisions']==0, 'Tyre strikes a hard part'
        assert not any(h['atRest'] or h['inMotion'] for h in result['hinges'].values()), 'Panel sweep failed'
