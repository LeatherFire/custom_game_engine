"""Glazing, safety cell, driver controls and navigation station."""
from tools import *
from coachwork import deck,rib,columns,side_uv,flank

def wind(u,v,back=False):
    # Bottom rail follows the deck, roof rail follows the glass.
    t=abs(u)
    if back:
        q=1.428-.047*t*t
        x=.712*u
        top=V((.576*u,1.647-.054*t**3,.521+.112*t*t))
    else:
        q=-1.113+.405*t**2.63
        x=.736*u
        top=V((.583*u,1.633-.053*t**3,-.26+.094*t*t))
    base=deck(1 if u>=0 else -1,q,abs(x)/rib(q)[0])
    p=mix(base,top,v)
    p.x+=.017*u*sin(pi*v)
    p.y+=.023*sin(pi*v)
    p.z+=(.029 if back else -.026)*sin(pi*v)
    return p

def roof(u,t):
    p=mix(wind(u,1),wind(u,1,True),t)
    p.y+=.022*sin(pi*t)
    p.x+=.016*u*sin(pi*t)
    return p

def side(s,t,v):
    a=wind(s,v)
    b=wind(s,v,True)
    p=mix(a,b,t)
    p.x+=s*.038*sin(pi*t)*(1-v)
    # Pull the bottom edge onto the belt line, with the strongest curvature
    # over the driver door and a smooth return to the windscreen at both ends.
    if v<1:
        c=mix(wind(s,0),wind(s,0,True),t)
        c.x+=s*.038*sin(pi*t)
        h=deck(s,c.z,min(.996,abs(c.x)/rib(c.z)[0])).y
        p.y+=(h-c.y)*(1-v)
    p.y+=.022*sin(pi*t)*v
    p.x+=s*.016*sin(pi*t)*v
    return p

def seam(finish,fn,thick,n=24):
    rail(finish,[fn(t) for t in np.linspace(0,1,n)],thick,8)

def windscreens():
    section("Solar laminate")
    for back in (False,True):
        up=Y+(Z if back else -Z)
        fn=lambda u,v:wind(u,v,back)
        sig=1 if back else -1
        w=.872 if back else .922
        a=.134 if back else .071
        b=.892 if back else .914
        patch("canopy",fn,columns(-w,w,44),columns(a,b,22),up)
        for l,h in [(0,a),(b,1)]:
            patch("space",fn,columns(-1,1,48),columns(l,h,4),up)
        for s in sides:
            patch("space",fn,columns(s*w,s,7),columns(a,b,20),up)
            seam("graphite",lambda v:fn(s*w,mix(a,b,v)),.006)
            seam("pvd",lambda v:fn(s*.974,v),.006)
            # The dark cowl closes the gap above the dash / engine deck.
            def cowl(u,v):
                p=fn(u*s,0)
                return V((p.x,p.y-.015-.063*v,mix(p.z,1.266 if back else -.807,v)))
            patch("graphite",cowl,32,5,Y)
        for v,r,key in [(0,.011,"pvd"),(a,.006,"graphite"),(b,.0045,"socket"),(1,.012,"pvd")]:
            seam(key,lambda t:fn(2*t-1,v),r,52)
    section("Roof skin")
    patch("chalk",roof,columns(-1,1,40),24,Y)
    patch("weave",lambda u,t:roof(2*u-1,t)-Y*.021,25,9,-Y)
    for s in sides:
        seam("chalk",lambda t:roof(s,t),.018)
        seam("pvd",lambda t:roof(s*.938,t)+Y*.002,.0031)
    section("Single arm wiper")
    base=wind(.407,.009)
    joint=wind(.153,.098)+Y*.018
    end=wind(-.249,.146)+Y*.019
    rod("pvd",base,base+Y*.024,.021)
    fastener(base+Y*.022,Y,.011,True,"cast")
    rail("pvd",[base+Y*.021,joint,end],.0092,8)
    rail("graphite",[wind(u,.132-u*.048)+Y*.01 for u in np.linspace(-.755,.205,31)],.009,8)
    for u in [-.724,-.584,-.321,-.134,.064]:
        v=.132-u*.048
        a,b=wind(u,v),wind(u+.108,v-.004)
        rail("pvd",[a+Y*.015,(a+b)*.5+Y*.028,b+Y*.015],.004,6)

def windows(s):
    section("Safety glass & sliding panels")
    def at(t,v): return side(s,t,v)
    right=X*s
    # A-pillar, sliding window, B-pillar, triangular quarter light, C-pillar.
    def edge(i,v):
        return [0,.053,.25+.06*v,.264+.06*v,.546+.151*v,.578+.162*v,
             .735+.171*v+.034*sin(v*pi),.818+.167*v,1.][i]
    def region(i,v0,v1,mat):
        def at0(u,v):
            t=mix(v0,v1,v)
            return at(mix(edge(i,t),edge(i+1,t),u),t)
        patch(mat,at0,12,15,right,side_uv(s) if mat=='sideprint' else None)
    for i in range(8):
        clear=i in (1,3,5)
        paint='chalk' if i>=6 else 'space'
        if clear:
            for a,b,k in [(0,.096,"space"),(.096,.9,"canopy"),(.9,1,"space")]:
                region(i,a,b,k)
        else:
            region(i,0,1,paint)
        if i in (0,1,2,4,5,6):
            seam("graphite" if i!=6 else "pvd",lambda v:at(edge(i,v),v),.0075 if i<6 else .013)
    for v in [0,.095,.9]:
        seam("graphite",lambda t:at(t*edge(6,v),v),.009 if v==0 else .0058,47)
    def pillar(i):
        seam("graphite",lambda v:at(edge(i,v),v)-s*X*.012,.025)
    pillar(0)
    pillar(4)
    # Thin transition onto the body sides, continuing the door perimeter.
    for front in (True,False):
        p=at(.042 if front else .553,0)
        z=-.619 if front else .478
        w=rib(z)[0]
        seam("socket",lambda t:deck(s,mix(z,p.z,t),mix(1.,abs(p.x)/w,t)),.0029)
    seam("chalk",lambda v:at(edge(6,v)+.018,v),.011)
    seam("chalk",lambda t:at(.766+.234*t,0),.01)
    seam("space",lambda t:at(.554+.143*t,t),.0067)
    for y in [.173,.483,.841]:
        fastener(at(.554+.146*y,y),right,.004,False,'cast')
    section("Door mirrors")
    a=deck(s,-.502,.92)
    p=V((s*.948,1.331,-.457))
    rod("pvd",a-Y*.011,a+Y*.036,.028,12,.003)
    path("carbon",[a,p-X*s*.053-Y*.036,p-X*s*.039],.015,.022,10)
    u=V((s*.969,.022,.245))
    v=V((0,1,-.019))
    n=V((-s*.245,0,.969))
    def shell(width,height,offset):
        c=p+n*offset
        return [c+u*x+v*y for x,y in rounded([(-width*.52,-height*.27),(-width*.387,height*.47),
            (width*.39,height*.521),(width*.56,height*.33),(width*.47,-height*.424),
            (-width*.251,-height*.515)],.028,4)]
    rows=[shell(*q) for q in [(.055,.041,-.081),(.134,.074,-.072),(.201,.101,-.041),
        (.222,.107,.021),(.218,.103,.033),(.197,.087,.033)]]
    cap("carbon",rows[0],-n)
    grid("carbon",[r+[r[0]] for r in rows],close=True,reverse=(s>0))
    rail("space",rows[-1],.0062,7,loop=True)
    cap("mirror",rows[-1],n)

def scoop():
    section("Roof air scoop")
    def point(u,t):
        p=roof(.518*u,.281+.719*t) if t<1 else wind(.518*u,1-.539*(t-1),True)
        top=.086*(1-ramp(.396,1.88,t))
        p.y+=.008+top*(1-.136*u*u-.233*ramp(.735,1,abs(u)))
        p.x*=1-.472*ramp(.711,1.961,t)
        return p
    patch("chalk",lambda u,v:point(2*u-1,1.94*v),32,24,Y)
    for s in sides:
        patch("chalk",lambda t,v:point(s,t*1.94)+s*X*(.034*v)-Y*v*(.014+.075*(1-ramp(.396,1.88,t*1.94))),20,4,X*s)
    patch("socket",lambda u,v:mix(roof(1.036*(u-.5),.281),point(2*u-1,0),v),32,6,-Z)
    seam("chalk",lambda u:point(2*u-1,0),.008)
    for v in [.145,.37,.595]:
        seam("pvd",lambda u:mix(roof(1.036*(u-.5),.281),point(2*u-1,0),v)-Z*.004,.003)
    section("Auxiliary light bar")
    p=V((0,1.629,-.308))
    pad("pvd",p,1.038,.078,.089,.016,.007)
    pad("graphite",p-Z*.043,.966,.057,.011,.011,.003)
    for i in range(32):
        a=p+X*(i-15.5)*.0292-Z*.051
        pad("gunmetal",a,.027,.039,.014,.004,.002,n=1)
        pad("led",a-Z*.008,.019,.028,.01,.004,.001,n=1)
    for s in sides:
        rod("pvd",p+X*.496*s,wind(.842*s,.892),.018,12)
        fastener(p+X*.517*s,X*s,.014)
    for i in range(4):
        pad("gunmetal",p+Y*(i-1.5)*.016+Z*.036,.96,.005,.042,.002)

def build():
    windscreens()
    for s in sides: windows(s)
    scoop()
    cockpit()

def cage(s):
    section("CrMo safety cell")
    body=[
        (.539,.449,-.695),(.598,1.073,-.707),(.562,1.211,-.658),
        (.519,1.537,-.108),(.534,1.561,.417),(.562,1.457,.572),
        (.581,1.111,.544),(.536,.469,.576)]
    cagepath=[V((s*x,y,z)) for x,y,z in body]
    path("strut",cagepath,.024,.105,14,6)
    path("pvd",[cagepath[0],(.594*s,.443,.47),cagepath[-1]],.031,.063)
    rail("strut",[cagepath[1],cagepath[-1]],.018,10)
    rail("strut",[cagepath[-2],cagepath[0]],.019,10)
    rail("strut",[cagepath[-2],(-.542*s,1.511,.564)],.018,10)
    rail("strut",[(s*.545,1.415,.563),(s*.349,.79,1.184)],.026,10)
    for n in [1,2,4]:
        a,b=cagepath[n],cagepath[n+1]
        rod("graphite",mix(a,b,.258),mix(a,b,.566),.027,12)
        for t in [.271,.554]:
            rod("gunmetal",mix(a,b,t),mix(a,b,t+.022),.028,12)
    section("Inner door card")
    c=V((s*.599,.847,-.012))
    pad("graphite",c,1.308,.684,.044,.085,.012,Z,Y)
    pad("carbon",c-s*.025*X,1.07,.313,.016,.084,.004,Z,Y)
    path("pvd",[c+V((0,0,-.168)),c+V((-.054*s,.016,-.067)),c+V((-.064*s,.01,.12)),
        c+V((0,.108,.212))],.018,.044)
    pad("belt",c+V((-.039*s,.181,.121)),.138,.035,.012,.013,.003,Z,Y)

def bucket(s):
    section("Driver bucket" if s<0 else "Co-driver bucket")
    b=V((s*.313,.569,.112))
    pad("carbon",b,.477,.092,.544,.039,.01)
    pad("weave",b+Y*.062,.408,.115,.479,.049,.016)
    # Compound back curve and returned bolsters.
    def curve(t):
        return knots([(0,.21,.184,.126),(.125,.214,.184,.131),(.413,.181,.253,.073),
            (.574,.242,.281,.084),(.632,.213,.291,.077),(.677,.14,.304,.07),
            (.861,.149,.343,.124),(.914,.137,.361,.063),(.952,.087,.372,.045)],t)
    def back(u,v):
        d=v*.952
        width,z,depth=curve(d)
        return b+V((u*width,d,z-.079-depth*u**4))
    patch("weave",lambda u,v:back(u*2-1,v),22,36,-Z)
    patch("carbon",lambda u,v:back(u*2-1,v)+Z*(.043+.05*abs(2*u-1)),22,34,Z)
    for d in sides:
        patch("carbon",lambda u,v:back(d,v)+Z*u*.094,3,40,d*X)
        seam("graphite",lambda t:back(d,t),.014,48)
        seam("gunmetal",lambda t:back(d*.82,t),.0026,48)
        p=back(.47*d,.659)
        pad("graphite",p,.092,.049,.029,.018,.009)
        pad("socket",p-Z*.012,.076,.039,.016,.013,.004)
        pad("weave",b+X*.192*d+Y*.109-Z*.044,.07,.15,.464,.027,.012)
        path("pvd",[b+V((.19*d,.162,-.21)),back(d,.069),back(d,.271)],.013,.078)
        def belt(u,v):
            p=back(d*(.446-.224*(1-v)),.098+.559*v)
            return p+V((.056*u,0,-.026-.097*(1-v)**3))
        patch("belt",lambda u,v:belt(u-.5,v),4,27,-Z)
        harness=belt(0.,.786)
        for t in [-1,1]:
            seam("brake",lambda v:belt(t*.418,v)-Z*.001,.0013)
            rod("inox",harness+V((.041*t,-.032,0)),harness+V((.041*t,.031,0)),.0046,8)
        for y in [-.032,.031]:
            rod("inox",harness+V((-.041,y,0)),harness+V((.041,y,0)),.0046,8)
        rail("belt",[belt(0.,.927),p-Z*.048,p+Y*.013+Z*.022],.018,10)
    h=back(0,.829)
    pad("graphite",h,.162,.053,.013,.018,.005)
    for i in [-1,0,1]:
        pad("chalk" if i!=1 else "lava",h+X*i*.025-Z*.008,.016,.023,.006,.002,.001,
            X,V((.36,.933,0)))
    top=back(0,1.)
    pad("weave",top-Z*.014,.222,.054,.087,.024,.009)
    p=b+V((0,.111,-.023))
    rod("pvd",p+Y*.008,p+Y*.046,.044,18)
    rod("brake",p+Y*.046,p+Y*.053,.026,12)

def controls():
    section("Digital instruments")
    dash=V((0,1.045,-.58))
    pad("graphite",dash,1.271,.212,.284,.086,.02)
    pad("carbon",dash+Y*.084-Z*.113,1.238,.087,.376,.039,.019)
    pad("graphite",V((0,.737,-.347)),.212,.677,.61,.038,.014)
    pad("pvd",V((0,.675,.043)),.172,.28,.555,.021,.012)
    for s in sides:
        a=V((.319*s,1.104,-.431))
        w=.259 if s<0 else .337
        pad("pvd",a,w,.154,.07,.025,.007)
        pad("space",a+Z*.038,w-.032,.113,.011,.011,.003)
        for j in range(13):
            lamp="led" if j<6 else "rev-limit" if j>10 else "coil"
            pad(lamp,a+V((.013*(j-6),.045,.045)),.009,.005,.002)
        for j in range(4):
            pos=a+V((-.093,.023-.018*j,.045))
            pad("lcd" if j==0 else "cast",pos+X*.019,.058,.005,.002)
            pad("inox",pos+X*(.136+.006*j),.069-j*.008,.004,.002)
        for u in sides:
            for v in sides: fastener(a+V((u*(w*.5-.013),v*.059,.035)),Z,.003,False)
    section("Suede wheel & quick release")
    p=V((-.319,1.057,-.181))
    n=V((0,.384,.923)).normalized()
    u=V((0,.923,-.384)).normalized()
    rod("pvd",p,p-.33*n,.042,14)
    for i in range(4):
        rod("lava" if i==1 else "gunmetal",p-n*(.07+.012*i),p-n*(.082+.012*i),.047,16)
    for a in [0,pi,pi*1.5]:
        v=X*cos(a)+u*sin(a)
        rail("carbon",[p-n*.023,p+v*.145],.019,10)
    pts=[p+X*.154*cos(a)+u*.149*max(-.858,sin(a)) for a in np.linspace(0,tau,65)]
    rail("weave",pts,.0195,11,loop=True)
    rod("coil",p+u*.149-X*.008,p+u*.149+X*.008,.020,14)
    rod("carbon",p-n*.005,p-n*.038,.061,16)
    rod("gunmetal",p-n*.008,p+n*.005,.032,12,.003)
    for s in sides:
        g=p+X*s*.084
        for j,k in enumerate(["brake","coil","graphite"]):
            h=g+u*(.027*j-.024)
            rod(k,h-n*.012,h+n*.017,.009,8)
    for i in range(6):
        t=tau*i/6
        fastener(p-n*.006+(X*cos(t)+u*sin(t))*.046,n,.0044,False,'inox')
    section("Sequencer and switches")
    for i in range(4):
        for j in range(3):
            p=V((.04*(j-1),.862+.039*i,-.037))
            rod("gunmetal",p-Z*.009,p+Z*.006,.014,10)
            rod("brake" if j==1 else "inox",p,p+V((0,.009,.025)),.005,8)
    a=V((0,.755,.079))
    rod("cast",a,a+Y*.211,.011,12)
    rod("pvd",a+Y*.19,a+Y*.258,.026,18,.008)
    for s in sides:
        p=V((-.316+.075*s,.549,-.66))
        rod("cast",p,p+V((0,.129,-.127)),.015,10)
        pad("inox",p,.09,.141,.017,.01,.004,X,V((0,.906,-.422)))
    mirror=V((.039,1.497,-.352))
    pad("pvd",mirror,.254,.073,.043,.021,.007)
    pad("mirror",mirror+Z*.022,.238,.059,.005,.016,.002)
    rod("pvd",mirror-Y*.005,mirror+Y*.081-Z*.013,.011,12)
    rod("pvd",mirror+Y*.081-Z*.013,mirror+Y*.081+Z*.216,.012,12)

def cockpit():
    section("Tub  /  firewall")
    pad("pvd",V((0,.427,-.066)),1.187,.101,1.641,.048,.012)
    pad("pvd",V((0,.837,-.713)),1.22,.75,.104,.058,.01)
    pad("carbon",V((0,.883,.697)),1.25,.995,.136,.053,.016)
    for s in sides:
        cage(s)
        bucket(s)
    for y,z in [(1.54,-.109),(1.546,.41),(1.025,.571),(.635,.481)]:
        rod("strut",V((-.529,y,z)),V((.529,y,z)),.024,14)
    controls()
