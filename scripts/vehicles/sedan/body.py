"""Stamped longitudinal panels, wheel openings, edge rolls and door shuts."""
from math import asin
from layout import *

F_START=-2.034
R_END=2.311
# Body top meets a rolling shoulder rather than a vertical crease.
def waist(z):
    return skin(z,belt(z))

def rim_center(z):
    return FRONT if z<0 else REAR

def moulding(s,z0,z1,shutlines=None,name='Bodyside protection'):
    section(name)
    # A waterline crease with a modest convex lower rubbing strip.
    zz=sample(z0,z1,max(8,round((z1-z0)*24)))
    rows=[]
    for y,h in [(.311,.0005),(.314,.004),(.32,.006),(.354,.009),(.402,.008),
                (.422,.0048),(.429,.0037),(.432,.002),(.433,-.002)]:
        row_z=zz if shutlines is None else sample(shut(shutlines,y)+.005,shut(shutlines+1,y)-.005,len(zz)-1)
        rows.append([point(s,z,y,h) for z in row_z])
    grid('sterling',rows,X*s)
    trim('seal',[point(s,z,.434,-.001) for z in zz],s*X,.0012,.0012,6)
    trim('chrome',[point(s,z,.437,.0002) for z in zz],s*X,.001,.0008,6)

def jamb(finish,row,s,dir,reach=.10,visible=True,rolled=False,hinge=None):
    p=[V(r) for r in row]
    axis=-s*X
    out=V(dir)
    def off(r,h):
        return [v+r*(1-.572*ramp(1.001,1.079,v.y))*axis+
                h*out-Y*(.033*ramp(1.031,1.079,v.y)*ramp(.001,.03,r)) for v in p]
    if hinge is not None:
        # Wrap the door skin around the angled leading return. Leave pressed
        # pockets for the two hinge forks, with a drain below each station.
        def recess(r,h):
            row=off(r,h)
            for q in row:
                depth=ramp(.004,.012,r)*ramp(.128,.083,r)
                fold=max(ramp(.067,.034,abs(q.y-y))for y in STATIONS)
                q.z+=depth*fold*max(0,hinge.z+.029-q.z)
            return row
        grid(finish,[p,off(.001,.0008),off(.002,.0005),off(.004,0)],out)
        grid('jamb',[recess(r,h)for r,h in [(.004,0),(.008,-.001),(.012,-.003),(.039,-.013),
             (.083,-.035),(.097,-.041),(.121,-.049),(.138,-.051)]],out)
        trim('seal',recess(.113,-.046),out,.004,.0045,7)
        return
    if rolled:
        grid(finish,[p,off(.001,-.0004),off(.003,-.002),off(.008,-.007),off(.014,-.014)],out)
        grid('jamb',[off(.014,-.014),off(.036,-.031),off(reach*.68,-.048),off(reach,-.053)],out)
        trim('seal',off(.082,-.043),out,.005,.006,7)
        return
    grid(finish,[p,off(.0009,.0011),off(.0027,.00155),off(.007,.0015),off(.012,0)],out)
    grid('jamb' if visible else 'seal',[off(.011,0),off(reach*.73,-.030),off(reach,-.051)],out)
    if visible:
        trim('seal',off(.079,-.022),out,.005,.006,7)

# Steel begins above the wraparound impact cover. Use the same
# elliptical perimeter as the cover, even in a close wheel shot.
def split_height(front):
    return .646 if front else .559

def lip_z(front,y):
    center,radius,rise=(FRONT,.418,.433) if front else (REAR,.407,.415)
    return center+(-1 if front else 1)*radius*sqrt(max(0.,1.-(max(0.,y-.366)/rise)**2))

def pressing(rows,s):
    # Above the arch and around it the same stamped surface is sampled
    # on different grids. Its slope is continuous even at a patch boundary.
    # Take the derivatives in physical space so a long, thin quad on the
    # wing cannot pull the highlight away from an adjacent short one.
    p=np.asarray(rows,dtype=float)
    h,w=p.shape[:2]
    cols=p.reshape(-1,3)
    delta=.0004
    n=norm(np.array([(s*2*delta,skin(z,y-delta)-skin(z,y+delta),
                     skin(z-delta,y)-skin(z+delta,y)) for _,y,z in cols]))
    a=np.arange(h*w).reshape(h,w)[:-1,:-1].ravel()
    idx=(a[:,None]+[0,1,w+1,0,w+1,w]).reshape(-1,3)
    q=cols[idx]
    if s*np.cross(q[:,1]-q[:,0],q[:,2]-q[:,0])[:,0].sum()<0:idx=idx[:,::-1]
    emit('sterling',cols,n,cols[:,[2,1]]*3,idx)

def filler(rows):
    """A flush round door in the left quarter. Form the metal back inside the
    opening so the cut is visible at grazing angles without a surface decal.
    The four patches use the original wing vertices along their boundaries.
    """
    s=-1
    z,y=1.847,.889
    lo,hi,top=25,31,10
    sq=rows[:top+1]
    pressing([p[:lo+1] for p in sq],s)
    pressing([p[hi:] for p in sq],s)
    pressing(rows[top:],s)
    section('Fuel filler  /  folded recess')
    border=(sq[0][lo:hi]+[p[hi] for p in sq[:-1]]
            +sq[-1][hi:lo:-1]+[p[lo] for p in sq[:0:-1]])
    border.append(border[0])
    # Sweep counterclockwise in the z,y plane. The middle of each long
    # segment splits in two near the lip while the outer boundary stays put.
    run=[mix(a,b,t) for a,b in zip(border,border[1:]) for t in [0.,.5]]+border[:1]
    angles=[atan2(p.y-y,p.z-z) for p in run]
    def circle(r,d=0.):
        return [point(s,z+r*cos(t),y+r*sin(t),d)for t in angles]
    target=circle(.094)
    outside=[run]
    for t in [.33,.67,1.]:
        outside.append([point(s,mix(a.z,b.z,t),mix(a.y,b.y,t)) for a,b in zip(run,target)])
    pressing(outside,s)
    grid('sterling',[target,circle(.092),circle(.091,-.0006),circle(.0905,-.002),
                     circle(.0905,-.006)],-X,close=True)
    grid('seal',[circle(.0905,-.006),circle(.085,-.006)],-X,close=True)
    section('Fuel filler  /  pressed flap')
    grid('sterling',[circle(.086,-.006),circle(.086,-.0016),circle(.0855,-.0009),
                     circle(.084,-.0004),circle(.082,-.0004)],-X,close=True)
    pressing([circle(r,-.0004) for r in [.082,.066,.041,.023,.0]],s)
    section('Wing  /  rolled wheel lip')

def side_face(s,axle):
    front=axle==0
    center=AXLES[axle]
    section('Wing  /  rolled wheel lip')
    # Use equal angular spacing around the arch; the vertical drops never
    # collapse to one point. Keep the metal and liner as separate surfaces.
    width=.418 if front else .407
    right=center+width
    # Follow the cut line horizontally under the rear door. A vertical
    # loft would fold where its trailing edge curls over the wheel.
    base=.366
    crown=.799 if front else .781
    cut=0 if front else 2
    end=F_START if front else R_END
    def limits(j):
        outer=j==int(not front)
        return (lambda y:end) if outer else lambda y:shut(cut,y)+SEAM*(1 if cut else -1)
    seam=[]
    arch=[]
    for j in range(2):
        d=2*j-1
        boundary=limits(j)
        inner=j==int(front)
        outer_lip=center+width*d
        rows=[]
        profile=[]
        if inner:
            for y in sample(SILL,base,5)[:-1]:
                rows.append([point(s,z,y) for z in sample(boundary(y),outer_lip,19)])
            start=0.
        else:
            start=asin((split_height(front)-base)/(crown-base))
        for t in sample(start,pi*.5,30 if inner else 19):
            y=base+(crown-base)*sin(t)
            z=center+d*width*cos(t)
            profile.append((z,y))
            rows.append([point(s,mix(boundary(y),z,u),y) for u in sample(0,1,19)])
        pressing(rows,s)
        grid('jamb',[rows[0],[p-X*s*.08-Y*.004 for p in rows[0]]],-Y)
        if inner: seam.extend(row[0]for row in rows)
        arch.extend(profile if not j else list(reversed(profile[:-1])))
        if inner:
            edge_row=[row[-1]for row in rows[:6]]
            grid('insulator',[edge_row,[p-X*s*.425 for p in edge_row]],Z*(-d))
        else:
            trim('seal',[p-X*s*.002-Y*.0007 for p in rows[0]],X*s,.002,.0015,6)
    rows=[]
    for t in [*sample(0,.74,10),.812,.86,.9,.938,.969,.987,.998,1.]:
        col=[]
        for j in range(2):
            fn=limits(j)
            z=fn(mix(crown,belt(fn(1.09)),t))
            pp=[point(s,zz,mix(crown,belt(zz),t))for zz in sample(z,center,19)]
            col.extend(pp if not j else list(reversed(pp[:-1])))
        rows.append(col)
    if not front and s<0:filler(rows)
    else:pressing(rows,s)
    seam.extend(row[-1 if front else 0] for row in rows[1:])
    jamb('sterling',seam,s,Z if front else -Z,rolled=front)
    lip=[point(s,z,y)for z,y in arch]
    grid('jamb',[lip,[p-X*s*.0035-Y*.002 for p in lip],
                 [p-X*s*.008+Y*.001 for p in lip]],reverse=s<0)
    trim('sterling',lip,X*s,.0025,.0035,8)
    # Full working envelope is checked with the articulated wheels, at lock.
    rows=[]
    # The rear crown is lower. Retain its full travel allowance at the
    # shoulders, even when the wheel is pressed to the bump stop.
    drop=.041 if front else 0.
    for xoff in [0,.008,.024,.052,.096,.22,.36,.487]:
        rows.append([V((s*(abs(p.x)-.008-xoff),
                     p.y+.001+(.063-drop*ramp(.162,.26,abs(p.z-center)))*ramp(.0,.045,xoff),
                     p.z)) for p in lip])
    grid('insulator',rows,reverse=s<0,uv=lambda x,y,z:(z*3,y*3))
    lower=[row[-1 if front else 0] for row in rows]
    grid('insulator',[lower,[V((q.x,.292,q.z)) for q in lower]],-Z if front else Z)
    # Close the outboard end over the bumper return. The crown arches
    # upwards on the inside, so a flat vertical flap left a slot straight
    # through to the luggage floor when seen along the side of the car.
    corner=[row[0 if front else -1] for row in rows]
    sign=-1 if front else 1
    collar=[]
    for u in [0.,.12,.33,.55,.8,1.]:
        collar.append([V((p.x-s*(.008+.023*u)*u,mix(p.y,split_height(front)-.112,u),
                       mix(p.z,center+sign*.451,u)))for p in corner])
    grid('insulator',collar,-sign*Z,uv=lambda x,y,z:((y-z)*4,x*4))
    trim('seal',rows[1],X*s,.004,.004,6)
    grid('insulator',[rows[-1],[V((s*.475,.22,p.z)) for p in rows[-1]]],X*s)
    for p in rows[3][3::9]:
        fastener(p,-Y,.005,True,'frame')
    if front:
        moulding(s,right+.04,shut(0,.404)-.006)
    # Liner and vertical seal cover the inner walls of the front and rear arches.
    # The wrap below the lamp face lands on the same fender surface.
    end=F_START if front else R_END
    low=.65 if front else .564
    section('Corner  /  lamp return')
    strip=[point(s,end,y) for y in sample(low,belt(end),20)]
    # Roll the liner *down* inside the wing. At the upper crown the
    # painted surface drops away toward the hood as well as the lamp.
    grid('seal',[strip,[p-X*s*.056-Y*.032 for p in strip]],-Z if front else Z)

def door_knuckles(i,s):
    # Two fixed forks and one bored rotating knuckle per station. The pin
    # centre is also the axis used by Blender and the runtime panel.
    name=door(i,s)
    a=X*s
    centre=door_pin(i,s)
    for y in STATIONS:
        q=V((centre.x,y,centre.z))
        base=V((s*.791,y,shut(i,y)))
        asset('shell')
        section(('B' if i else 'A')+' post  /  hinge carrier')
        pad('jamb',base+X*s*.006,.042,.094,.012,.006,.002,Z,Y)
        for h in [-.038,.038]:
            fastener(base+Y*h+a*.013,a,.0054,True,'zinc')
        rod('zinc',q-Y*.032,q+Y*.032,.0036,14,.0006)
        for j in sides:
            p=q+Y*(.022*j)
            fastener(p+Y*(.005*j),Y*j,.0057,True,'zinc')
            rod('frame',p-Y*.004,p+Y*.004,.0096,16,.0016)
            start=base+a*.009+Y*(.022*j)
            axis=(p-start).normalized()
            pad('jamb',mix(start,p,.5),(p-start).length,.016,.007,.004,.001,axis,axis.cross(Y))
        asset(name)
        section('Door  /  recessed hinge leaf')
        # Axial and radial running fits. The two leaves never share faces.
        lathe('zinc',q,Y,[(-.016,.0043),(-.016,.006),(-.015,.0082),(.015,.0082),
                          (.016,.006),(.016,.0043),(-.016,.0043)],18)
        pad('satin',q+Z*.017,.023,.027,.01,.003,.001,Z,Y)
        pad('jamb',q+Z*.026-a*.026,.071,.028,.008,.004,.001)
        for r in [.013,.048]:
            fastener(q+Z*.022-a*r,-Z,.0043,True,'inox')
    asset(name)

def door_skin(i,s):
    asset(door(i,s));section('Outer skin')
    top0,top1=belt(edge(i)),belt(edge(i+1))
    def inner_z(j,t):
        y=mix(SILL,top0 if j==0 else top1,t)
        return shut(i+j,y)+SEAM*(1 if j==0 else -1)
    def p(t,h,d=0):
        z=mix(inner_z(0,h),inner_z(1,h),t)
        return point(s,z,mix(SILL,belt(z),h),d)
    tt=[0,.004,.014,*sample(.03,.97,28),.986,.996,1.]
    hh=[0,.003,.009,.023,*sample(.04,.84,20),.884,.91,.928,.941,.954,.969,.98,.99,.996,.999,1.]
    hh=sorted(hh+[(y-SILL+k)/(top0-SILL) for y in STATIONS for k in [-.067,-.034,.034,.067]])
    pressing([[p(t,h)for t in tt] for h in hh],s)
    section('Hemmed door edges')
    for j in [0,1]:
        jamb('sterling',[p(j,h)for h in hh],s,Z*(2*j-1),.138,
             rolled=not i and j,hinge=None if j else door_pin(i,s))
        trim('seal',[p(j,h,-.0014)+Z*(2*j-1)*.00035 for h in hh],X*s,.0017,.00127,6)
    # Top and bottom stampings and interior closeout. A slight step
    # leaves room for the trim board without extruding past the C pillar.
    lip=[p(t,0)for t in tt]
    grid('jamb',[lip,[r-X*s*.131+Y*.004+Z*.054*(1-2*t) for t,r in zip(tt,lip)]],-Y)
    lip=[p(t,1)for t in tt]
    grid('seal',[lip,[r-X*s*.061-Y*.026+Z*.059*(1-2*t) for t,r in zip(tt,lip)]],Y)
    grid('jamb',[[V((s*mix(.824,.809,h),mix(.317,belt(p(t,h).z)-.026,h),p(t,h).z+.054*(1-2*t)))
                  for t in tt]for h in hh],-s*X)
    moulding(s,shut(i,.396)+.006,shut(i+1,.396)-.006,i)
    # Body-coloured insert, chrome surround, sprung pull, barrel.
    section('Recessed pull and key')
    a=.948 if i else B_POST-.165
    center=plane_at(s,a,.943,.0007)
    for mat,w,h,r,k,d in [('seal',.211,.054,.023,.003,.001),('chrome',.207,.049,.022,.007,.002),
             ('smoke',.183,.036,.015,.010,.002)]:
        mould(mat,rectangle(w,h,r,5),center,k,d,out=s*X)
    recess=rounded([(-.075,.001),(-.064,-.045),(-.041,-.052),(.054,-.052),(.068,-.036),(.074,0)],.015,4)
    mould('jamb',recess,center,.006,.002,s*X)
    mould('sterling',[(x*.93,y*.92) for x,y in recess],center,.007,.0015,s*X)
    mould('bright',rectangle(.184,.025,.012,5),plane_at(s,a,.943,.008),.019,.005,s*X)
    rod('seal',center(-.079,0,.026),center(-.079,0,.028),.007,12)
    if i==0 and s<0:
        rod('chrome',center(-.079,0,.028),center(-.079,0,.029),.0057,12)
        rail('seal',[center(-.082,0,.029),center(-.076,0,.029)],.0012,6)
    door_knuckles(i,s)
    section('Door  /  latch')
    y=.818
    a=shut(i+1,y)-.066
    pad('seal',(s*.88,y,a),.056,.067,.032,.009,.003)
    for h in [-.019,.019]:
        fastener((s*.881,y+h,a+.019),Z,.0059)

def structural(s):
    asset('shell')
    section('Compression sill')
    pad('seal',(s*.847,.266,-.085),.163,.067,2.121,.018,.006)
    pad('jamb',(s*.740,.321,-.082),.063,.067,2.096,.013,.004)
    pad('anodized',(s*.747,.356,-.069),.071,.021,2.057,.007,.003)
    for i in range(3):
        section('Shut pillar '+str(i+1))
        pts=[V((s*.849,y,shut(i,y)))for y in sample(.319,1.08,28)]
        grid('seal',[[p-Z*.012-X*s*.061,p+Z*.016-X*s*.061] for p in pts],s*X)
        # Cap the folded edge below the glass line. With the upper frames
        # removed, the striker post and its welded return remain visible.
        if i>0:
            q=V((s*.782,belt(edge(i))-.047,edge(i)))
            pad('jamb',q,.065,.05,.063,.012,.004)
            pad('seal',q+Y*.024,.058,.005,.057,.009,.001)
            fastener(q+Y*.026,Y,.006,True,'lead')
        if i==1:
            # Close the folded steel section. The twin seals compress against
            # the ends of the two doors without crossing the window frame.
            loops=[]
            for x,z in [(.752,-.014),(.754,-.021),(.768,-.024),(.782,-.022),
                       (.788,-.018),(.792,-.009),(.792,.009),(.786,.019),
                       (.775,.022),(.764,.021),(.752,.014),(.752,-.014)]:
                loops.append([V((s*x,p.y,p.z+z)) for p in pts])
            grid('jamb',loops,s*X,loop=True)
            for side in sides:
                trim('seal',[p-X*s*.077+Z*(.025*side) for p in pts],s*X,.005,.005,7)
            latch=V((s*.793,.787,shut(i,.787)))
            pad('satin',latch,.037,.069,.004,.008,.001,Z,Y)
            for h in [-.023,.023]:
                fastener(latch+s*X*.002+Y*h,s*X,.0038,False,'lead')
            path('zinc',[latch+Z*z+s*X*j+Y*h for z,j,h in
                          [(0,.001,-.012),(-.001,.014,-.012),(-.001,.014,.012),(0,.001,.012)]],.003,.004,8)
            grid('jamb',[[p-Z*.022-X*s*.083,p+Z*.022-X*s*.083]for p in pts],-s*X)
            trim('seal',[p-X*s*.093 for p in pts],-X*s,.009,.018,8)
        for h in [.49,.963]:
            z=shut(i,h)
            if i>0:
                path('zinc',[(s*.777,h-.019,z+.034),(s*.777,h-.019,z-.004),
                              (s*.777,h+.019,z-.004),(s*.777,h+.019,z+.034)],.0037,.01,8)
    for axle in [0,1]:
        side_face(s,axle)
    for i in range(2):door_skin(i,s)
