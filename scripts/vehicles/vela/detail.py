"""Vela GT coach-built parts. The licensed base car remains in its own mesh.
Coordinates are recovered from painted surfaces by short local ray casts.
"""
from tools import *
from shell import top,panel,side
from export import export,maps
from paint import finishes
from graphics import Artwork,png,letters,relief

finishes.update({
    'berry':('8f110d',.55,.225,'clear'),
    'ebony':('22252b',.73,.237,'clear'),
    'satin':('73767a',.81,.302),
    'face':('c6c8cb',.85,.244),
    'rotor':('787672',.71,.419),
    'disc':('99958f',.64,.371),
    'brem':('fb6420',.26,.294,'clear'),
    'racing':('ffffff',.013,.71),
    'redline':('da0d0b',.34,.24,(.77,.007,.002)),
    'plate':('ffffff',.18,.42),
    'inscript':('ffffff',.66,.275,'holes'),
    'airfoil':('ffffff',.47,.291,'clear'),
})
letters.update({
    'V':[[(0,9),(1.65,9),(3,2.68),(4.35,9),(6,9),(3.92,0),(2.04,0)]],
    'C':[[(0,1.45),(0,7.55),(1.3,9),(4.7,9),(6,7.55),(6,6),(4.5,6),(4.5,6.87),
          (4,7.5),(2,7.5),(1.5,6.87),(1.5,2.1),(2,1.5),(4,1.5),(4.5,2.1),
          (4.5,3),(6,3),(6,1.45),(4.7,0),(1.3,0)]],
    'G':[[(0,1.45),(0,7.55),(1.3,9),(4.7,9),(6,7.55),(6,6.6),(4.5,6.6),(4,7.45),
         (2,7.45),(1.5,6.83),(1.5,2.1),(2,1.54),(4,1.54),(4.5,2.1),
         (4.5,3.61),(3,3.61),(3,5.13),(6,5.13),(6,1.45),(4.7,0),(1.3,0)]],
    '8':[letters['O'][0],[(1.45,7.5),(4.55,7.5),(4.55,5.27),(1.45,5.27)],
        [(1.45,3.73),(4.55,3.73),(4.55,1.5),(1.45,1.5)]],
})

def artwork():
    a=Artwork(4096,256,0,tau,.257,.385,(96,)*3)
    a.bg=(96,)*3
    for offset in (0,pi):
        for word,t,l,h,y in [('VELOCE',.81,.89,.031,.311),('SPORT  GT',2.27,1.01,.023,.317),
                        ('285-30 R21',1.55,.51,.012,.305),('LUMA',.246,.166,.011,.318)]:
            a.text(word,offset+t-l*.5,y,l,h,(236,)*3,.23,1.64)
        for i in range(7):
            x=.119+.024*i+offset
            a.poly([(x,.338),(x+.011,.338),(x+.026,.35),(x+.015,.35)],(193,)*3)
    z=a.pixels[::-1,:,0]/255.
    y=a.y[::-1,None]
    x=a.x[None,:]
    z+=(.061+.058*np.sin(x*560))*(np.abs(y-.297)<.003)
    z+=(.064+.057*np.sin(x*900))*(np.abs(y-.355)<.006)
    for r in [.276,.279,.29,.302,.347,.361]:
        z+=np.exp(-((y-r)/.0007)**2)*.16
    rng=np.random.default_rng(52)
    noise=np.tile(rng.standard_normal((32,128)),(8,32))
    z+=.013*noise
    c=np.array([42,42,43])+(z[:,:,None]-.38)*35+2.9*noise[:,:,None]
    maps('racing').update(base=png(c),normal=relief(z,1.276))
    a=Artwork(1024,256,0,1,0,1,(20,22,27))
    a.bg=(20,22,27)
    a.text('VELA',.097,.273,.45,.463,(241,241,239),.066,1.39)
    a.text('GT',.633,.273,.231,.463,(255,102,48),.066,1.41)
    maps('plate')['base']=a.done()
    a=Artwork(2048,256,0,1,0,1,(0,)*3)
    a.bg=(0,)*3
    a.text('VELA',.023,.153,.925,.701,(197,194,191),.019,8.45)
    maps('inscript')['base']=png(np.dstack([a.pixels[::-1],a.pixels[::-1,:,0]>32])*np.array([1,1,1,255]))
    maps('airfoil').update(maps('carbon'))

def radial(a):
    return Y*cos(a)+Z*sin(a)

def tire():
    section("Road casing  /  directional tread")
    for s in sides:
        profile=[(.121,.257),(.128,.268),(.132,.274),(.133,.293),
             (.139,.311),(.14,.326),(.137,.349),(.132,.361),(.121,.374),
             (.109,.38),(.101,.382)]
        n=96
        rings=[[X*s*x+radial(a)*r for a in np.linspace(0,tau,n+1)] for x,r in profile]
        uv=[[(j/n,1-(r-.257)/.128) for j in range(n+1)] for x,r in profile]
        grid("racing" if s<0 else "bead",rings,uv=uv,close=True,reverse=(s>0))
        for r,x in [(.276,.133),(.299,.135),(.35,.137)]:
            ring("rubber",X*s*x,X,r,.00137,86,5)
    width=[-.102,-.061,-.019,.019,.061,.102]
    def radius(x):
        return .384-.00208*(x/.103)**2
    lathe("socket",O,X,[(-.118,.374),(-.014,.376),(.014,.376),(.118,.374)],96)
    for j,(a,b) in enumerate(zip(width,width[1:])):
        l=a+.004 if j!=0 else a
        h=b-.004 if j!=4 else b
        profile=[(l-.0005,.375),(l,radius(l)-.002),(l+.0017,radius(l)),(h-.0017,radius(h)),
            (h,radius(h)-.002),(h+.0005,.375)]
        lathe("rubber",O,X,profile,96)
        for k in range(58):
            t=tau*(k+.5*(j%2))/58
            def slash(u,v):
                x=mix(l,h,u)
                return X*x+radial(t+.026*(1-abs(x/.104))+.008*v+.016*u*u)*(.00058+radius(x))
            patch("socket",slash,4,1,radial(t))
    for s in sides:
        for j in range(58):
            t=tau*(j+.5)/58
            p=[(X*s*x+radial(t+k)*r) for x,r,k in [(.137,.35,0),(.133,.362,.005),(.122,.375,.012),(.101,.382,.017)]]
            rail("socket",p,.00126,4,ends=False)
    section("21 inch  /  forged barrel")
    lathe("ebony",O,X,[(-.136,.256),(-.135,.269),(-.131,.274),(-.113,.273),(-.101,.266),
        (.095,.266),(.112,.274),(.12,.274),(.124,.269),(.123,.252),(.094,.246),
        (.02,.242),(-.09,.239),(-.127,.247),(-.136,.256)],88)
    lathe("satin",O,X,[(-.125,.231),(-.138,.245),(-.139,.261),(-.137,.266),(-.128,.268),
            (-.12,.264),(-.118,.246)],90)
    ring("face",-.139*X,X,.264,.002,96,5)
    ring("ebony",-.139*X,X,.255,.0033,96,5)
    ring("brem",-.136*X,X,.244,.0016,96,5)
    section("Ten spoke  /  machined flanks")
    for j in range(5):
        a=tau*j/5+.113
        for s in sides:
            # A concave face flows into twin swept branches with machined edges.
            def spoke(u,t,d=0):
                h=t*t*(3-2*t)
                theta=a+.151*h+s*(.085+.184*h)
                r=mix(.052,.258,t)
                tangent=radial(theta+pi/2)
                return (-X*(.069+.051*h+.014*sin(t*pi)+d)+
                       radial(theta)*r+tangent*(u*(.015-.004*sin(t*pi)+.012*h)))
            boundary=[(-1,0),(-1,.029),(-.82,.044),(.72,.044),(1,.037),(1,0),(.77,-.008),(-.85,-.008),(-1,0)]
            profiles=[[spoke(u,t,d) for u,d in boundary] for t in np.linspace(0,1,14)]
            grid("ebony",profiles,close=True)
            patch("satin",lambda u,t:spoke((u-.5)*1.24,t,.0443),2,15,-X)
            patch("face",lambda u,t:spoke(-.84+u*.378,t,.0448),1,15,-X)
            patch("gunmetal",lambda u,t:spoke(.177+u*.189,t,.045),1,15,-X)
        def centre(u,v,h):
            return u*radial(a+pi/2)+v*radial(a)-X*(.071+h)
        mould("gunmetal",rounded([(-.033,.052),(-.019,.121),(.017,.121),(.032,.052)],.008,2),
            centre,.038,.004,-X)
        fastener(centre(0,.081,.04),-X,.008,False,"inox")
    lathe("ebony",O,X,[(-.112,.035),(-.118,.049),(-.117,.065),(-.108,.076),
        (-.081,.083),(-.064,.078),(-.038,.069)],45,caps=True)
    ring("face",-.118*X,X,.049,.0022,45,5)
    lathe("satin",O,-X,[(.114,.041),(.124,.042),(.126,.039)],32,True)
    lathe("ebony",O,-X,[(.123,.038),(.129,.038),(.131,.032)],36,True)
    # Bespoke angular hub mark.
    for s in sides:
        rail("face",[-.133*X+Y*.014+Z*s*.022,-.133*X-Y*.016],.002,5)
    for i in range(5):
        c=radial(tau*(i+.5)/5+.113)*.061-X*.117
        rod("socket",c+X*.005,c-X*.004,.011,12)
        fastener(c-X*.003,-X,.007,False,'satin')

def brake():
    section("Carbon ceramic  /  410 mm")
    lathe("pvd",O,X,[(-.051,.048),(-.057,.055),(-.056,.088),(-.033,.114),(-.031,.145),
         (-.005,.143),(.018,.098),(.017,.029)],56,caps=True)
    for x in [-.036,-.005]:
        lathe("rotor",O,X,[(x-.005,.119),(x-.009,.124),(x-.009,.201),
            (x-.006,.205),(x+.006,.205),(x+.007,.119)],72)
        for r in [.135,.138,.184,.196,.201]:
            ring("disc",X*(x-.0092),X,r,.00052,64,4)
    for j in range(42):
        a=j*tau/42
        p=radial(a)
        rail("cast",[-X*.032+p*.184,-X*.006+radial(a+.05)*.193],.006,6,ends=False)
        for k in range(4):
            c=radial(a+k*.036)*(.142+k*.016)-X*.0458
            cap("socket",[c+radial(t)*.00348 for t in np.linspace(0,tau,8)[:-1]],-X)
    for i in range(12):
        p=radial(tau*i/12)
        fastener(-X*.049+p*.107,-X,.0065,False)
        rod("ebony",p*.126-X*.034,p*.126-X*.05,.0091,8)
    asset("vela-caliper")
    section("Opposed pistons")
    # Segment the curved body to avoid shortcuts across the rotor.
    for s in sides:
        xs=-.079 if s<0 else .028
        def piston(u,v,d):
            return radial(pi*.46+u)*v+X*(xs+s*d)
        for t in [-.354,-.001,.358]:
            p=piston(t,.179,.001)
            rod("brem",p-X*s*.019,p+X*s*.018,.031,18,.004)
            fastener(p+X*s*.019,s*X,.0065,False,"pvd")
        for k in range(7):
            a,b=mix(-.587,.587,k/7),mix(-.587,.587,(k+1)/7)
            pts=[(a,.142),(a,.204),(b,.204),(b,.142)]
            mould("brem",pts,lambda u,v,d:piston(u,v,d-.023),.032,.003,s*X)
    for a in [-.371,0,.371]:
        point=radial(pi*.46+a)
        pad("brem",point*.208-X*.021,.127,.049,.03,.013,.004,X,radial(pi*.46+a+pi/2))
    p=radial(pi*.46)*.171-X*.101
    pad("pvd",p,.113,.022,.008,.007,.001,Y,-Z)
    for j in range(4):
        pad("chalk",p-X*.005+(j-1.5)*Y*.017,.01,.011,.004,.002,.0007,Y,-Z)

def vent(outline,project,axis):
    """Molded carbon surround, recessed honeycomb and the return lip.
    Interpolate before projecting so the bezel stays in contact with the paint."""
    boundary=rounded(outline,.023,3)
    centre=sum(boundary,V((0,0)))/len(boundary)
    ring=[]
    for a,b in zip(boundary,boundary[1:]+boundary[:1]):
        ring.extend(mix(a,b,t) for t in np.linspace(0,1,max(1,ceil((b-a).length/.023)),endpoint=False))
    def loop(k,h):
        return [project(*mix(centre,p,k),h) for p in ring]
    def line(k,h):
        g=loop(k,h)
        return g+[g[0]]
    grid("ebony",[line(1,-.009),line(1,.005),line(.97,.015),line(.924,.018)],axis,close=True)
    carbon=lambda x,y,z:((z if abs(axis.x)>.5 else x)*18.,(z if abs(axis.y)>.5 else y)*18.)
    grid("airfoil",[line(.924,.018),line(.811,.038),line(.764,.032)],axis,carbon,close=True)
    grid("pvd",[line(.764,.032),line(.731,.013)],axis,close=True)
    grid("socket",[line(k,.006) for k in np.linspace(.746,.001,26)],axis,close=True)
    uv=lambda x,y,z:((z if abs(axis.x)>.5 else x)*7.65,(z if abs(axis.y)>.5 else y)*4.378)
    grid("screen",[line(k,.013) for k in np.linspace(.733,.001,28)],axis,uv,close=True)
    return centre

def projection(s):
    def body(x,y,h):
        z=panel(x,y,s)
        if z is None: raise ValueError(('bumper',x,y,s))
        return V((x,y,z+s*h))
    return body

def nose():
    section("Endurance  /  front air dam")
    at=projection(-1)
    vent([(-.568,.19),(-.412,.407),(-.293,.425),(.293,.425),(.412,.407),
          (.568,.19),(.493,.156),(-.493,.156)],at,-Z)
    for j in range(-7,8):
        x=.054*j
        rail("pvd",[at(x*d,y,.016) for y,d in [(.211,1.09),(.336,1.),(.402,.963)]],.0025,5)
    for s in sides:
        points=[(.508,.392),(.71,.46),(.924,.492),(.959,.417),(.888,.211),(.704,.184),(.637,.206)]
        vent([(s*x,y) for x,y in points],at,-Z+.5*s*X)
        for i in range(3):
            y=.256+.057*i
            a=.732-i*.046
            b=.858+i*.017
            patch("ebony",lambda u,v:at(s*mix(a,b,u),y+.039*u+.004*v,.034+.026*v),14,1,Y)
            rail("satin",[at(s*mix(a,b,u),y+.039*u+.004,.06) for u in np.linspace(0,1,16)],.002,6)
        # Two rising canards. Their trailing ends blend smoothly into the
        # outer fender rather than projecting into the tyre envelope.
        for y,k in [(.207,.959),(.289,.978)]:
            def dive(u,v):
                x=mix(k,1.024,u)
                return at(x*s,y+.084*u+.042*u*u,.003)+X*s*v*(.061*sin(pi*u)**.6)-Z*v*.016
            patch("carbon",dive,19,5,Y,lambda x,y,z:(z,x))
            rail("ebony",[dive(u,1) for u in np.linspace(0,1,21)],.0048,6)
    section("Splitter and end fences")
    for s in sides:
        # Constant-depth carbon skin following a smooth plan spline.
        curve=[(0,-2.502),(.268,-2.491),(.476,-2.463),(.72,-2.378),
               (.859,-2.293),(.942,-2.213),(1.037,-2.061)]
        def end(t,d):
            x=t*1.037
            y=.113+.017*ramp(.61,.993,t)
            return V((x*s,y+.029*d,knots(curve,x)+.006*d))
        for d in (0,1):
            patch("carbon",lambda t,h:end(t,d)+Z*(.301-.154*t**3)*h+Y*.008*h,
                  55,4,Y*(2*d-1),lambda x,y,z:(x,z))
        patch("ebony",end,55,3,-Z)
        rail("satin",[end(t,.915) for t in np.linspace(0,1,57)],.0021,6)
        rail("ebony",[end(t,.018) for t in np.linspace(0,1,57)],.004,6)
        def fence(u,v,h):
            return V((s*(1.019+.049*u+h),v,-2.121+.192*u))
        mould("ebony",rounded([(0,.125),(.83,.125),(1,.212),(.76,.214),(.36,.187)],.017,3),
              fence,.012,.003,s*X)
        rail("satin",[fence(.037,.134,.012),fence(.795,.134,.012),fence(.947,.202,.012)],.0026,5)
    section("Bonnet aero channels")
    for s in sides:
        def at(x,z,h):
            return V((s*x,top(s*x,z)+h,z))
        vent([(.103,-2.116),(.285,-2.081),(.336,-1.808),(.116,-1.863)],at,Y)
        for j in range(3):
            z=-2.037+j*.046
            patch("pvd",lambda u,v:at(.144+u*.132,z+.03*u+.027*v,.018+.012*v),13,2,Y)
        # Short red side position reflector with a polished border.
        p=projection(-1)
        rail("ebony",[p(s*(.615+.248*u),.555+.042*u,.005) for u in np.linspace(0,1,18)],.007,6)
        rail("led",[p(s*(.628+.229*u),.555+.042*u,.011) for u in np.linspace(0,1,18)],.0027,5)
    c=projection(-1)
    for s in sides:
        rail("face",[c(s*.046,.524,.006),c(0,.492,.007)],.004,7)

def flank(s):
    section("Side extractors and sill")
    def fit(z,y,h):
        x=side(z,y,s)
        # Bridge the panel gap, never follow a ray into the cockpit.
        if x is None or abs(x)<1.003:
            hits=[side(z+d,y,s) for d in [-.018,-.01,.01,.018]]
            xs=[q for q in hits if q is not None and abs(q)>1.003]
            x=sum(xs)/len(xs) if xs else None
        if x is None: raise ValueError(('flank',z,y,s))
        return V((x+s*h,y,z))
    vent([(.315,.512),(.722,.688),(.846,.695),(.84,.422),(.784,.326),(.608,.339)],fit,X*s)
    for z,y in [(.647,.387),(.692,.385),(.737,.379)]:
        pts=[fit(z-.03*v,y+v*.209,.023) for v in np.linspace(0,1,9)]
        rail("gunmetal",pts,.006,6)
    def sill(u,t):
        z=mix(-.981,.861,u)
        x=1.112-.047*(abs(u-.5)*2)**8
        return V(((x-.067*t)*s,.122+.032*t+.084*ramp(.823,1,u),z))
    patch("carbon",sill,36,3,Y,lambda x,y,z:(x,z))
    patch("ebony",lambda u,v:sill(u,0)+Y*.028*v,36,1,X*s)
    rail("satin",[sill(u,0)+Y*.027 for u in np.linspace(0,1,36)],.0034,5)
    for u in np.linspace(.114,.91,8): fastener(sill(u,0)+Y*.015,X*s,.0042,False,"gunmetal")
    # V mark and twin blades behind front wheel.
    for z in [-.899,-.83]:
        rail("pvd",[fit(z-.068*u,.417+.216*u,.003) for u in np.linspace(0,1,16)],.007,6)
    for d in sides:
        rail("face",[fit(-.686,.619,.004),fit(-.686+d*.029,.648,.005)],.0029,5)

def rear():
    section("Rear heat exchanger")
    body=projection(1)
    # A single long grille follows the wraparound skin. The outer shoulder
    # carries a separate set of three vertical strakes on each side.
    side=[(.391,.685),(.704,.738),(.929,.729),(.974,.702),(.965,.539),
          (.841,.49),(.593,.492),(.429,.517)]
    outline=[(0,.685)]+side+[(0,.505)]+[(-x,y) for x,y in reversed(side)]
    vent(outline,body,Z)
    for s in sides:
        for i in range(3):
            a=.663+.076*i
            rail("ebony",[body(s*(a+.058*t),.52+t*.187,.029) for t in np.linspace(0,1,13)],.0082,6)
        for i in range(2):
            rail("pvd",[body(s*x,.575+.038*i+.011*x,.021) for x in np.linspace(0,.684,34)],.003,7)
        for i in range(6):
            fastener(body(s*(.069+.151*i),.477+.033*(1-i/5),.004),Z,.005,False,'gunmetal')
    section("Rear signature")
    def signature(u,v,h):
        x=2*u-1
        return body(.947*x,.798+.037*x*x+.048*v,h)
    patch("space",lambda u,v:signature(u,v,.009),96,5,Z)
    for h in [.15,.839]:
        rail("red",[signature(u,h,.011) for u in np.linspace(0,1,72)],.009,7)
    rail("redline",[signature(u,.54,.016) for u in np.linspace(.017,.983,96)],.004,7)
    for s in sides:
        for j in range(9):
            q=.5+s*(.381+.0114*j)
            rail("tail",[signature(q-.003*s,.158,.02),signature(q+.002*s,.85,.02)],.0023,6)
    section("Reversing light pods")
    for s in sides:
        # Below the red signature, outboard of the lettering and above
        # the cooler. Body ray casts follow the radius of the rear fender.
        def pod(x,d):
            return body(s*x,.766+.021*x*x,d)
        rail("pvd",[pod(x,.012) for x in np.linspace(.496,.638,15)],.0124,8)
        for i in range(5):
            x=.505+.025*i
            rail("reverse",[pod(x,.022),pod(x+.022,.022)],.0068,8)
    section("Rear lettering")
    # The front of a rear plate is viewed along -Z. Keep right and left legible.
    patch("inscript",lambda u,v:body(.523*(u-.5),.709+v*.063,.006),
          41,5,Z,[[[u,1-v] for u in np.linspace(0,1,42)] for v in np.linspace(0,1,6)])
    section("Diffuser")
    pad("ebony",V((0,.301,1.921)),.396,.119,.044,.019,.005)
    patch("plate",lambda u,v:V(((u-.5)*.364,.258+v*.09,1.946)),
          1,1,Z,[[[0,1],[1,1]],[[0,0],[1,0]]])
    for s in sides:
        for j in [-1,1]:
            fastener(V((s*.169,.302+j*.032,1.946)),Z,.0052,False,"inox")
        x0=.737*s
        centre=body(x0,.329,.117)
        axis=V((.128*s,.035,1)).normalized()
        # Swept elliptical tips with a slash cut into the lip.
        for j in [-1,1]:
            c=centre+X*.082*j-Z*(.013*s*j)
            def tube(u,d):
                r,z=d
                return c+V((r*cos(u),r*.819*sin(u),.013*sin(u)-s*.011*cos(u)))+axis*z
            profiles=[(.059,-.23),(.072,-.129),(.073,-.012),(.072,.002),(.067,.005),(.063,-.005)]
            grid("titanium",[[tube(a,r) for a in np.linspace(0,tau,30)] for r in profiles],close=True)
            grid("socket",[[tube(a,r) for a in np.linspace(0,tau,30)] for r in [(.064,-.004),(.057,-.109)]],close=True)
            cap("socket",[tube(a,(.058,-.108)) for a in np.linspace(0,tau,30)[:-1]],Z)
            rail("inox",[tube(a,(.069,.004)) for a in np.linspace(0,tau,30)[:-1]],.002,6,loop=True)
        pad("pvd",centre-Z*.126,.422,.206,.082,.066,.01,X*s-V((0,0,.149)),Y)
        for x in [.224,.42,.576,.723]:
            def fin(z,y,d):
                return V((s*(x+.032*(z-1.34)+d),y,z))
            pts=rounded([(1.281,.129),(1.894,.14),(1.989,.196),(1.965,.233),(1.779,.237),(1.36,.174)],.019,2)
            mould("ebony",pts,fin,.019,.003,X*s)
        rail("red",[body(s*x,.42,.011) for x in np.linspace(.674,.901,19)],.008,8)
        rail("redline",[body(s*x,.421,.018) for x in np.linspace(.702,.891,19)],.0028,6)
    patch("airfoil",lambda u,v:V(((u-.5)*(1.53+.389*ramp(.72,1,v)),.122+.089*v*v,1.353+.558*v)),24,9,-Y,lambda x,y,z:(x*13,z*13))
    pad("pvd",V((0,.181,1.918)),.133,.061,.049,.011,.003)
    for i in range(5):
        for j in range(2):
            pad("redline",V(((i-2)*.021,.171+.021*j,1.943)),.015,.016,.009,.003,n=1)

def spoiler():
    section("Variable camber tail wing")
    def surface(u,v):
        x=2*u-1
        y=1.081+.045*v-.029*sin(pi*v)-.039*x*x
        return V((1.032*x,y,1.681+.193*v-.217*x*x))
    for s in sides:
        patch("carbon",lambda u,v:surface(u,v)+s*Y*(.003+.013*sin(pi*sqrt(v))),55,11,Y*s,lambda x,y,z:(x,z))
        q=0 if s<0 else 1
        rail("ebony",[surface(u,q) for u in np.linspace(0,1,60)],.005,8)
        p=surface(q,.5)
        end=rounded([(-.119,.037),(-.052,-.023),(.057,-.021),(.124,.044),(.118,.089),(-.032,.061)],.022,2)
        mould("carbon",end,plane(p,Z,Y,s*X),.011,.003,X*s)
        for a in [-.048,.053]:
            fastener(p+s*X*.011+Z*a+Y*.014,X*s,.004,False)
        a=V((s*.392,0,1.734))
        a.y=top(a.x,a.z)
        pad("pvd",a,.096,.137,.05,.016,.004,X,V((0,-.379,.925)))
        x=.5+s*.1899
        for side in [-.026,.026]:
            d=side*X
            rail("ebony",[a+d,surface(x,.331)+d],.012,10)
            rail("ebony",[a+d-Z*.033,surface(x,.611)+d],.011,10)
        c=surface(x,.486)
        pad("pvd",c-Y*.012,.079,.124,.016,.007,.002,X,V((0,.21,.978)))
        fastener(a+Y*.026+Z*.017,Y,.0056)

def build(out,rays):
    artwork()
    asset('vela-wheel')
    tire()
    brake()
    asset('vela-gt')
    nose()
    for s in sides:
        flank(s)
    rear()
    spoiler()
    # The runtime flips one wheel on an axle by yawing it 180 degrees.
    # Mirror the opposite caliper along Z to put both on the same side.
    asset("vela-caliper-alt")
    for (name,finish),chunks in parts['vela-caliper'].items():
        section(name)
        p,n,uv,f=merged(chunks)
        p[:,2]*=-1
        n[:,2]*=-1
        emit(finish,p,n,uv,f[:,::-1])
    for key,chunks in parts.items():
        export(out/(key+'.glb'),key,chunks,rays)
