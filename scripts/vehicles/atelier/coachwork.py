"""Kora T1 fastback. Section lines are in metres, taken at the laden ride height.
Body panels are lofts sharing the same fender lip, beltline and cowl curves.
"""
from functools import lru_cache
from tools import *

bow=-2.225
stern=1.864
# Longitudinal station, outer width, shoulder height, fender crown, centreline.
ribs=[
    (bow,1.022,1.037,1.111,.911),
    (-2.127,1.069,1.106,1.148,.978),
    (-1.951,1.103,1.155,1.211,1.052),
    (-1.751,1.125,1.196,1.244,1.125),
    (-1.515,1.132,1.199,1.26,1.18),
    (-1.253,1.123,1.187,1.254,1.218),
    (-1.051,1.082,1.157,1.239,1.227),
    (-.886,.978,1.128,1.211,1.23),
    (-.667,.858,1.114,1.191,1.238),
    (-.431,.822,1.109,1.186,1.23),
    (-.104,.821,1.126,1.192,1.241),
    (.291,.84,1.147,1.211,1.269),
    (.507,.894,1.162,1.249,1.303),
    (.793,1.007,1.184,1.304,1.364),
    (.986,1.076,1.202,1.354,1.416),
    (1.249,1.107,1.208,1.39,1.436),
    (1.495,1.106,1.203,1.389,1.428),
    (1.712,1.083,1.161,1.362,1.408),
    (stern,1.034,1.142,1.324,1.371),
]
arch=[
    (-1.934,.896),(-1.811,1.007),(-1.692,1.104),(-1.545,1.156),
    (-1.361,1.164),(-1.191,1.154),(-1.102,1.14),(-1.032,1.087),
    (-.975,.984),(-.921,.824),(-.866,.643),(-.798,.437),(-.756,.49),
    (-.706,.54),(-.649,.552),(.332,.666),(.403,.67),(.456,.655),
    (.685,.552),(.722,.552),(.758,.618),(.825,.845),(.902,1.035),
    (.964,1.109),(1.08,1.153),(1.28,1.167),(1.459,1.163),(1.544,1.147),
    (1.608,1.112),(1.662,1.058),(1.724,1.046),(1.811,1.13),
]

def sweep(q,u):
    # Fascia ends wrap around the tyre line.
    return q+.307*u**2.12*ramp(-1.32,bow,q)-.156*u**3.2*ramp(1.113,stern,q)

@lru_cache(None)
def rib(q):
    return knots(ribs,q)

@lru_cache(None)
def curb(z):
    return knots(arch,z)

@lru_cache(None)
def station(z):
    q=z
    for i in range(9):
        q+=z-sweep(q,1.)
    return q

def port(z,y,back):
    if back:
        t=clamp((y-.803)/.309)
        return (z-mix(.608,.711,t))/mix(.103,.195,t), (y-(.789+.024*ramp(.595,.705,z)))/.315
    t=clamp((y-.865)/.236)
    return (z-mix(-.858,-.973,t))/mix(.056,.214,t),(y-.856)/.246

def side_x(z,y):
    q=station(z) if z< -1.32 or z>1.113 else z
    w,b,_,_=rib(q)
    door=ramp(-1.09,-.659,z)*ramp(1.,.486,z)
    edge=curb(z)
    t=clamp((b-y)/(b-edge))
    # Sculpt the door with a high shoulder, a concave waist and a lower return.
    x=w-(b-y)*(.222+.058*door)
    x+=.026*sin(pi*t)*door-.018*door*exp(-((t-.828)/.106)**2)
    x+=.009*exp(-((y-edge-.019)/.024)**2)*(1-door)*ramp(0.,.05,b-y)
    for back in [False,True]:
        if ((.518<z<.971) if back else (-1.062<z<-.671)):
            u,v=port(z,y,back)
            inset=ramp(-.14,.17,u)*ramp(1.13,.85,u)*ramp(-.069,.086,v)*ramp(1.074,.928,v)
            x-=inset*(.054 if back else .031)
    return x

def flank(s,z,y,depth=0):
    return V((s*(side_x(z,y)+depth),y,z))

def deck(s,q,u):
    w,b,peak,mid=rib(q)
    z=sweep(q,u)
    # Recessed bonnet and distinct chamfers: the highlights flow through
    # the fenders into the rising quarter panel, not through the door shut.
    y=mix(mid,peak,ramp(.268,.814,u))
    y-=.012*u*u
    y-=.014*exp(-((u-.476)/.046)**2)*ramp(-.621,-1.79,q)
    y+=.009*exp(-((u-.685)/.054)**2)*ramp(-.345,-1.323,q)
    f=clamp((u-.807)/.193)
    y-= (peak-.012-b)*(1-sqrt(max(0.,1-f*f)))
    return V((s*w*u,y,z))

def side_uv(s):
    return lambda x,y,z: (clamp((z+1.18)/2.8), (.5 if s>0 else 0)+.5*clamp(1-(y-.265)/1.4))
def hood_uv(x,y,z):
    return (clamp((x+1.2)/2.4),clamp(1-(z+2.51)/2.4))

def side_segment(s,q,t):
    z=sweep(q,1.)
    y=mix(curb(z),rib(q)[1],t)
    return flank(s,z,y)

def columns(start,end,count):
    return list(np.linspace(start,end,count+1))

def curve_lines(s):
    # Close the arch with a folded return. The left and right ends have
    # identical tangents where the clamshell meets the doors and sill.
    values=sorted(set(columns(bow,stern,130)+[r[0] for r in ribs]+
        [station(z) for z,_ in arch if sweep(bow,1)<z<sweep(stern,1)]+
        columns(-1.039,-.673,36)+columns(.52,.974,42)+[-.96,1.32]))
    rows=[0,.012,.033]+columns(.057,.948,37)+[.973,.99,1.]
    patch("sideprint",lambda q,t:side_segment(s,q,t),values,rows,s*X,side_uv(s))
    line=[side_segment(s,q,0) for q in values]
    # Lip thickness at the leading, trailing and lower edges.
    def line_row(dx,dy):
        return [p+X*dx*s+Y*dy for p in line]
    grid("sideprint",[line,line_row(-.003,-.004),line_row(-.008,-.006),
        line_row(-.024,-.006)],-Y,side_uv(s))
    grid("graphite",[line_row(-.02,-.004),line_row(-.026,.004),line_row(-.062,.012),
        [V((min(.565,abs(p.x)-.092)*s,p.y+.018,p.z)) for p in line]],-Y)
    grid("socket",[[V((min(.565,abs(p.x)-.092)*s,p.y+.018,p.z)) for p in line],
        [V((min(.565,abs(p.x)-.092)*s,max(p.y+.046,rib(q)[3]-.04),p.z)) for p,q in zip(line,values)]],s*X)

    # Trim the deck to the *actual* windscreen, sill and backlight. A
    # rectangular hole would leave white fragments inside the safety cell.
    def cut(z):
        if z<-.708:
            x=.736*clamp((z+1.113)/.405)**(1/2.63)
        elif z>1.381:
            x=.712*sqrt(clamp((1.428-z)/.047))
        else:
            t=(z+.708)/2.089
            x=mix(.736,.712,t)+.038*sin(t*pi)
        return max(0,(x-.0035)/rib(z)[0])
    extra=[-1.113+.405*u**2.63 for u in np.linspace(0,1,27)]+[1.428-.047*u*u for u in np.linspace(0,1,19)]
    values=sorted(set(values+extra+[-.708,1.381]))
    limits=[(bow,-.708,'bonnet',hood_uv),(-.708,1.381,'sideprint',side_uv(s)),
            (1.381,stern,'chalk',None)]
    for a,b,mat,uv in limits:
        qs=[q for q in values if a<=q<=b]
        def panel(u,q):
            start=cut(q)
            return deck(s,q,mix(start,1,u))
        us=columns(0,.85,33 if a==bow else 18)+[.882,.912,.94,.96,.978,.989,.996,.999,1.]
        patch(mat,panel,us,qs,Y,uv)
    inner=[deck(s,q,cut(q)) for q in values if -1.113<=q<=1.428]
    grid("graphite",[inner,[p-s*X*.016-Y*.019 for p in inner],
        [p-s*X*.048-Y*.093 for p in inner]],-s*X)
    rail("pvd",inner,.008,7)

def side_detail(s):
    section("Door shut & quarter inlets")
    # A black inlet lies at the bottom of a real depression in the panel.
    for back in [False,True]:
        def intake(u,v,h=0):
            y=.8+.296*v if back else .862+.231*v
            if back:
                z=mix(.608,.711,v)+u*mix(.103,.195,v)
                y+=.017*u-.012*v
            else:
                z=mix(-.858,-.973,v)+u*mix(.056,.214,v)
            return flank(s,z,y,h)
        opening=rounded([(.063,.068),(.887,.068),(.96,.866),(.884,.953),(.067,.953)],.084)
        for i,(k,d,c) in enumerate([(1.,.008,"pvd"),(.904,.011,"socket")]):
            pts=[intake(.5+(u-.5)*k,.5+(v-.5)*k,d) for u,v in opening]
            rail(c,pts,.0068 if i==0 else .004,7,loop=True)
        def duct(u,v):
            return intake(.055+.86*u,.065+.87*v,.009)
        patch("socket",duct,10,22,s*X)
        patch("screen",lambda u,v:duct(u,v)+s*X*.003,10,22,s*X,
              lambda x,y,z:(z*10.,y*5.85))
    for path2 in [
        [(-.71,.529),(-.748,.626),(-.779,.717),(-.748,.82),(-.652,1.042),(-.619,1.106)],
        [(.402,.676),(.469,.935),(.491,1.09),(.478,1.16)],
    ]:
        c=rounded(path2,.043,4)
        pts=[V(path2[0])]+c[5:-5]+[V(path2[-1])]
        full=[]
        for a,b in zip(pts,pts[1:]):
            full.extend(flank(s,*mix(a,b,t),.001) for t in np.linspace(0,1,6,endpoint=False))
        full.append(flank(s,*pts[-1],.001))
        rail("socket",full,.0034,6)
    p=flank(s,.345,1.121,.008)
    pad("pvd",p,.119,.033,.012,.016,.002,s*Z,Y)
    pad("chalk",p+s*X*.008+Y*.006,.094,.031,.019,.014,.003,s*Z,Y)
    for d in sides:
        rod("inox",p+Z*d*.046,p+Z*d*.041+s*X*.016,.008,10)
    # Dzus catches secure the quarter panels either side of the door.
    for z,h in [(-.912,.851),(.742,.703),(.931,1.075)]:
        c=flank(s,z,h)
        rod("cast",c-X*s*.002,c+X*s*.004,.0096,12)
        rod("pvd",c+X*s*.004,c+X*s*.005,.006,10)
        rail("inox",[c+X*s*.005+Z*.004,c+X*s*.005-Z*.004],.001,5)
    section("Underbody rocker")
    qs=columns(-.792,.709,40)+[-.708,.403,.445,.668]
    qs.sort()
    def rocker(z,t):
        yp=curb(z)
        b=side_x(z,yp)
        return V((s*(b-.006-.021*t-.116*ramp(.426,1,t)),mix(yp,.383,t),z))
    patch("graphite",rocker,qs,[0,.036,.427,.462,.5,.938,1],s*X)
    rail("gunmetal",[rocker(q,.435) for q in qs],.004,6)
    rail("socket",[rocker(q,.046) for q in qs],.0055,6)
    rail("pvd",[rocker(q,1.) for q in qs],.015,10)
    for z in [-.681,-.391,.005,.292,.444,.636]:
        for t in ([.185,.63] if z in [.444,-.681] else [.534]):
            fastener(rocker(z,t),X*s,.007,True,'cast')

def fascia(s,u,v,rear=False):
    q=stern if rear else bow
    c=deck(s,q,u)
    p=side_segment(s,q,0)
    if rear:
        low=knots([(0,1.326),(.273,1.322),(.359,1.293),(.455,1.165),
                  (.663,1.137),(.806,1.102),(.93,1.047),(1.,p.y)],u)
        inset=.024
    else:
        low=knots([(0,.864),(.285,.858),(.376,.81),(.429,.788),
                   (.605,.824),(.876,.88),(1.,p.y)],u)
        inset=.058
    # Tight crease around the relief at either end.
    b=V((mix(0,p.x,u),low,c.z+(-1 if rear else 1)*inset*ramp(1.,.78,u)))
    pos=mix(b,c,v)+Z*((1 if rear else -1)*.012*sin(v*pi)*ramp(1.,.81,u))
    # Match the rolling shoulder along the whole crease, not just at its ends.
    edge=side_segment(s,q,v)
    pos.x+=ramp(.89,1.,u)*(edge.x-mix(p.x,s*rib(q)[0],v))
    return pos

def lighting(s,rear):
    section("LED tail signature" if rear else "Matrix headlight")
    norm=Z if rear else -Z
    face=lambda u,v,h=0:fascia(s,u,v,rear)+norm*h
    vs=[0,.012,.033]+columns(.057,.948,37)+[.973,.99,1.]
    us=columns(0,1,54)
    patch("chalk" if rear else "bonnet",lambda u,v:face(u,v),us,vs,norm,None if rear else hood_uv)
    grid("chalk",[[face(u,0) for u in us],[face(u,0,-.023)-Y*.008 for u in us]],-Y)
    grid("graphite",[[face(u,0,-.022)-Y*.007 for u in us],[face(u,0,-.038)+Y*.047 for u in us]],-Y)
    if rear:
        edges=[(.469,.27),(.921,.396),(.924,.548),(.905,.705),(.431,.752)]
    else:
        edges=[(.391,.323),(.481,.185),(.844,.298),(.904,.395),(.954,.816),
               (.566,.782),(.496,.739)]
    a=rounded(edges,[.035]*len(edges),3)
    loops=[]
    for k,d in [(1,.005),(.988,.014),(.95,.018),(.928,.016)]:
        ringpts=[]
        for p1,p2 in zip(a,a[1:]+a[:1]):
            for t in np.linspace(0,1,max(1,ceil((p1-p2).length*69)),endpoint=False):
                u,v=mix(p1,p2,t)
                ringpts.append(face(.678+(u-.678)*k,.512+(v-.512)*k,d))
        loops.append(ringpts+[ringpts[0]])
    grid("pvd",[loops[0],loops[1]],norm,close=True)
    grid("red" if rear else "graphite",loops[1:],norm,close=True)
    # A recessed reflector follows the painted return, including its sweep.
    rows=[]
    for k in [1,.94,.81,.62,.4,.19,.01]:
        row=[]
        center=face(.678,.512,.015)
        for p in loops[-1]:
            x=mix(center,p,k)
            u=abs(x.x)/rib(stern if rear else bow)[0]
            x.z=sweep(stern if rear else bow,u)+(x.z-sweep(stern if rear else bow,u))*.157
            row.append(x+norm*(.017 if rear else .005))
        rows.append(row)
    grid("red" if rear else "socket",rows,norm,close=True)
    if rear:
        def strip(t,d,h):
            return face(.479+.422*t,.53-.015*t+d,h)
        for v,r,mat,d in [(0,.017,"red",.025),(0,.009,"tail",.036),(.069,.002,"tail",.032)]:
            rail(mat,[strip(t,v,d) for t in np.linspace(0,1,24)],r,8)
        for t in np.linspace(.03,.977,25):
            p=strip(t,0,.047)
            rod("red",p-Y*.014,p+Y*.014,.0016,4,0,False)
        # A recessed six-cell reversing strip follows the inner return. It
        # has its own glTF material, separate from the roof and the red band.
        section("Reverse lamp")
        rail("pvd",[strip(t,-.112,.031) for t in np.linspace(.029,.399,14)],.0126,8)
        for j in range(6):
            start=.051+.055*j
            rail("reverse",[strip(t,-.112,.041) for t in np.linspace(start,start+.047,4)],.0069,8)
    else:
        for u in [.579,.701,.821]:
            p=face(u,.518,.022)
            right=(face(u+.035,.518)-face(u-.035,.518)).normalized()
            up=(face(u,.641)-face(u,.399)).normalized()
            f=right.cross(up).normalized()
            if f.dot(norm)<0: right=-right
            f=right.cross(up).normalized()
            for key,width,height,d,h in [('gunmetal',.137,.081,.0,.024),('inox',.113,.064,.014,.014),
                    ('pvd',.106,.061,.023,.01),('led',.094,.046,.03,.009)]:
                pad(key,p+f*d,width,height,h,.012,.003,right,up,2)
            for j in [-1,0,1]:
                l=p+f*.035+right*j*.019
                rail("inox",[l-up*.018,l+up*.018],.00068,4)
        rail("inox",[face(u,.727,.032) for u in np.linspace(.536,.912,24)],.0044,6)

def intakes(s):
    section("Bonnet  /  ejector slots")
    # Flush slot, bonded frame and nine louvres on each side.
    def at(u,v,d):
        p=deck(s,mix(-1.887,-1.209,v),.432+.166*u+.055*v)
        return p+Y*d
    pts=rounded([(0,0),(.756,0),(1,.943),(.876,1),(.012,.941)],.119,4)
    for i,d,c in [(1,.004,"graphite"),(.954,.008,"socket")]:
        curve=[]
        for a,b in zip(pts,pts[1:]+pts[:1]):
            for t in np.linspace(0,1,10,endpoint=False):
                u,v=mix(a,b,t)
                curve.append(at(.472+(u-.472)*i,.474+(v-.474)*i,d))
        rail(c,curve,.0065,8,loop=True)
    patch("socket",lambda u,v:at(.013+(.742+.205*v)*u,.02+.921*v,.005),10,21,Y)
    patch("screen",lambda u,v:at(.019+(.722+.203*v)*u,.034+.89*v,.0063),10,21,Y,
          lambda x,y,z:(x*14,z*8))
    for v in np.linspace(.111,.907,10):
        patch("pvd",lambda u,t:at(.016+(.73+.204*v)*u,v+.025*t,.009+.014*t),9,2,Y)
    rail("graphite",[deck(s,q,.713)+Y*.001 for q in np.linspace(-2.223,-.997,49)],.0022,6)
    # Flush hood pin with a captive retaining loop and split ring.
    c=deck(s,-1.629,.792)
    axis=(deck(s,-1.618,.792)-c).cross(deck(s,-1.629,.81)-c).normalized()*s
    u=axis.cross(Z).normalized()
    v=u.cross(axis)
    rod("pvd",c-axis*.002,c+axis*.004,.028,20,.001)
    ring("cast",c+axis*.004,axis,.024,.0024,18,6)
    rod("inox",c,c+axis*.011,.009,10,.002)
    ring("gunmetal",c+axis*.009+v*.012,axis,.013,.0015,14,5)
    rod("cast",c+axis*.009-v*.019,c+axis*.009+v*.003,.002,7)

def nose():
    section("Intercooler mouth")
    # A recessed hex core and deep perimeter boot.
    outline=rounded([(-.357,.606),(-.435,.741),(-.341,.856),(-.291,.881),
             (.291,.881),(.341,.856),(.435,.741),(.357,.606)],.044,4)
    def grille(u,v,h):
        return V((u,v,-2.172+(v-.802)**2*.71+.38*u*u-h))
    def boundary(k,d):
        return [grille(u*k,.733+(v-.733)*k,d) for u,v in outline]
    for k,d,r,metal in [(1,0,.025,"pvd"),(.949,.019,.016,"graphite"),(.878,.017,.008,"gunmetal")]:
        rail(metal,boundary(k,d),r,8,loop=True)
    rows=[boundary(.875,.014),boundary(.816,-.048),boundary(.788,-.087)]
    grid("socket",[q+[q[0]] for q in rows],close=True,reverse=True)
    patch("socket",lambda u,v:grille(.798*(u-.5),.619+v*.224,-.091),18,5,-Z)
    for y in np.linspace(.64,.835,19):
        rail("gunmetal",[grille(x,y,-.062) for x in np.linspace(-.32,.32,11)],.0022,5)
    for mat,d in [("screen",.005),("screen",-.005)]:
        patch(mat,lambda u,v:grille((u-.5)*(.719-.127*abs(v-.5)),.625+v*.23,d),19,10,-Z,
              lambda x,y,z:(x*5.7,y*3.29))
    section("Forged recovery eyes")
    for s in sides:
        a=V((.438*s,.706,-2.061))
        rod("pvd",a,a+Z*.142,.041,12)
        rod("cast",a-Y*.018-X*s*.032,a-Y*.018+X*s*.032,.03,12)
        bolt=V((.44*s,.687,-2.107))
        pad("gunmetal",bolt,.055,.118,.126,.019,.007)
        loop=rounded([(0,.016),(-.034,-.009),(-.043,-.094),
                      (-.02,-.119),(.023,-.119),(.046,-.094),(.032,-.01)],.021,4)
        rail("lava",[bolt+X*x+Y*y-Z*(.042-.36*y) for x,y in loop],.0125,10,loop=True)
        rod("inox",bolt-Z*.076,bolt+Z*.013,.018,10)
        fastener(bolt-Z*.075,-Z,.014)
    section("Brushed aluminium bash guard")
    def skid(u,t,d):
        return V(((.427-.151*t)*u,.618-.317*t+.011*t*t-.523*d+.014*u*u,
                  -2.146+.413*t+.041*u*u-d))
    patch("titanium",lambda u,t:skid(2*u-1,t,0),22,10,-Z-Y)
    rail("inox",[skid(u,0,0) for u in np.linspace(-1,1,32)],.012,8)
    for s in sides:
        grid("cast",[[skid(s,t,0) for t in np.linspace(0,1,9)],
            [skid(s,t,-.062)+Y*.036 for t in np.linspace(0,1,9)]],X*s)
        for v in [.031,.955]:
            fastener(skid(.822*s,v,.006),V((0,-.911,-.412)),.012,True,"pvd")
    for u in [-.531,0,.531]:
        for ext,d,finish in [(.067,.008,"cast"),(.054,.013,"socket")]:
            points=[skid(u+ext*cos(a),.501+.212*sin(a),d) for a in np.linspace(0,tau,22)[:-1]]
            cap(finish,points,-Y-Z)
            rail(finish,points,.0036,6,loop=True)
    for s in sides:
        rod("pvd",V((s*.21,.37,-1.04)),V((s*.269,.316,-1.742)),.036,12)

def build():
    asset("kora")
    for s in sides:
        section("Clamshell  /  " + ("driver" if s<0 else "navigator"))
        curve_lines(s)
        side_detail(s)
        lighting(s,False)
        lighting(s,True)
        intakes(s)
    nose()
