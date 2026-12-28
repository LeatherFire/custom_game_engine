"""37 inch all-terrain casing, two-piece beadlock, drive flange and upright."""
from tools import *

def radial(a):
    return Y*cos(a)+Z*sin(a)

def tire():
    section("37 × 14  /  carcass")
    # Profile in half width and unloaded radius. Outer face looks towards -X.
    lathe("rubber",O,X,[(-.15,.23),(-.151,.31),(-.135,.401),(-.121,.427),(-.103,.44),
        (-.075,.444),(0,.446),(.075,.444),(.103,.44),(.121,.427),(.135,.401),
        (.153,.316),(.144,.261),(.129,.226),(.108,.214)],80)
    for s in sides:
        axis=-s*X
        profile=[(-.179,.221),(-.177,.234),(-.17,.24),(-.164,.257),(-.168,.29),
            (-.171,.316),(-.172,.337),(-.169,.366),(-.165,.383),(-.152,.402),
            (-.135,.422),(-.114,.433),(-.098,.438)]
        # The local generator of lathe() starts on its frame X. Unwrap along
        # the outside reading direction so the lettering rotates with the tyre.
        n=96
        rings=[]
        uv=[]
        for x,r in profile:
            rings.append([axis*x+radial(a*s)*r for a in np.linspace(0,tau,n+1)])
            uv.append([(1-j/n,1-(r-.195)/.256) for j in range(n+1)])
        grid("sidewall" if s==-1 else "bead",rings,uv=uv,close=True,reverse=True)
        for r,x,h in [(.234,.176,.002),(.263,.167,.0021),(.372,.168,.0015)]:
            ring("bead",s*X*x,X,r,h,84,5)
    section("Alternating shoulder & tread")
    # Alternating rock ejectors and stepped shoulders. Sipes are gaps
    # between blocks, not an image on a smooth tyre.
    for j in range(40):
        a=j*tau/40
        alt=(-1)**j
        for s in sides:
            phase=a+(s+1)*.014
            def lay(x,y,h):
                angle=phase+s*y/.46
                fac=ramp(.095,.169,x)
                return s*X*x+radial(angle)*(.439+h-.006*x/.14-.034*fac)
            if alt*s>0:
                p=[(.062,-.025),(.103,-.027),(.113,-.016),(.147,-.016),(.158,.019),
                   (.135,.025),(.109,.023),(.097,.014),(.066,.019)]
            else:
                p=[(.072,-.022),(.098,-.027),(.14,-.024),(.157,-.013),(.151,.019),
                    (.102,.028),(.091,.018),(.063,.02),(.057,.003)]
            mould("tread",rounded(p,.0065,1),lay,.036,.0036,radial(phase),base=False,concave=True)
            # Zig-zag sipes split the load-bearing face of each shoulder.
            # They drop out naturally as the camera retreats.
            def siping(t,u):
                x=.072+.055*t
                y=.001+(.002+sin(t*6.92)*.003)*alt+u*.0019
                return lay(x,y,.0368)
            patch("rubber",siping,7,1,radial(phase))
            # A stepped sidewall block extends down from each shoulder.
            depth=.036 if s*alt>0 else .052
            def scuff(x,y,h):
                d=x/depth
                return s*X*(.143+.022*d+h*(1-.31*d))+radial(phase+s*y/.43)*(.434-x)
            p=[(-.002,-.016),(depth*.6,-.023),(depth,-.012),(depth,.014),(depth*.53,.020),(0,.018)]
            mould("bead",rounded(p,.005,1),scuff,.013,.002,s*X,base=False)
        def tread(x,y,h):
            return alt*X*x+radial(a+(y+alt*.01)/.47)*(.443+h-.002*(x/.066)**2)
        zig=[(-.058,-.016),(-.025,-.019),(-.006,-.029),(.021,-.027),(.037,-.009),
             (.053,-.008),(.052,.016),(.008,.014),(-.008,.029),(-.039,.023),(-.04,.012),(-.059,.01)]
        mould("tread",rounded(zig,.005,1),tread,.029,.003,radial(a),base=False,concave=True)
        for off in [-.022,.022]:
            def center_cut(t,u):
                return tread(off+(t-.5)*.012+u*.002+(t-.5)**2*.01,(t-.5)*.027,.0296)
            patch("rubber",center_cut,5,1,radial(a))
        if not j%2:
            for s in sides:
                rod("mark",s*X*.167+radial(a+.061)*.372,
                     s*X*.169+radial(a+.061)*.372,.0031,6,caps=True)

def beadlock():
    section("17 × 10  /  beadlock")
    lathe("gunmetal",O,X,[(-.171,.221),(-.166,.23),(-.155,.231),(-.145,.221),
        (-.105,.216),(.084,.218),(.101,.223),(.11,.222),(.117,.216),
        (.116,.205),(.042,.198),(-.073,.198),(-.128,.188),(-.154,.182),(-.171,.187),(-.171,.221)],72)
    lathe("bronze",O,X,[(-.126,.191),(-.159,.191),(-.168,.197),(-.173,.207),
        (-.175,.22),(-.172,.23),(-.168,.23),(-.164,.217),(-.125,.211)],84)
    lathe("bronzeEdge",O,X,[(-.174,.187),(-.179,.192),(-.18,.216),(-.177,.222),(-.173,.222),
          (-.172,.211),(-.171,.189),(-.174,.187)],84)
    for r in [.191,.218]:
        ring("bronze",-.18*X,X,r,.0017,84,5)
    for i in range(24):
        a=(i+.5)*tau/24
        p=-.18*X+radial(a)*.205
        rod("pvd",p+X*.001,p-X*.0018,.0101,10)
        fastener(p-.0013*X,-X,.0066,False)
        rod("gunmetal",p-.0074*X,p-.0081*X,.0028,6)
    section("Forged split spokes")
    # Barrel sweeps backwards between a deeply dished hub and the bead ring.
    for i in range(10):
        a=tau*i/10
        r,t=radial(a),radial(a+pi/2)
        def cast(u,v,h):
            return t*u+r*v-X*(.072+.034*ramp(.073,.17,v)+.027*ramp(.14,.212,v)+h)
        # A through pocket edged in turned bronze, including the back lip.
        outer=[(-.016,.064),(-.021,.105),(-.037,.166),(-.056,.185),(-.054,.202),
               (.054,.202),(.053,.181),(.033,.161),(.016,.105),(.016,.064)]
        inner=[(-.002,.103),(-.008,.111),(-.02,.157),(-.028,.171),(-.018,.178),
               (.018,.178),(.023,.169),(.015,.153),(.005,.111),(.001,.103)]
        a=rounded(outer,.008,2)
        b=rounded(inner,.007,2)
        def profile(k,h):
            pts=[cast(*mix(i,j,k),h) for i,j in zip(a,b)]
            return pts+[pts[0]]
        grid("bronze",[profile(d,h) for d,h in [
            (0,0),(0,.022),(.027,.028),(.132,.032),(.19,.032)]],close=True)
        grid("bronze",[profile(.19,.032),profile(.78,.032)],-X,close=True)
        grid("bronzeEdge",[profile(.78,.032),profile(.94,.031),profile(.988,.028)],-X,close=True)
        grid("bronze",[profile(.988,.028),profile(1,.022),profile(1,0)],close=True)
        grid("bronze",[profile(1,0),profile(0,0)],X,close=True)
    lathe("bronze",O,X,[(-.122,.047),(-.124,.057),(-.119,.082),
        (-.11,.089),(-.091,.094),(-.06,.079),(-.055,.056)],60,caps=True)
    ring("bronzeEdge",-.122*X,X,.049,.0028,48,6)
    lathe("pvd",O,-X,[(.105,.044),(.13,.044),(.137,.041),(.138,.026),(.145,.024)],36,True)
    ring("gunmetal",-.144*X,X,.021,.0015,36,6)
    for i in range(6):
        a=i*tau/6
        p=radial(a)*.067-X*.123
        rod("socket",p+.005*X,p-.002*X,.014,14)
        fastener(p,-X,.0094,False,"inox")
        fastener(radial(a+.25)*.034-X*.137,-X,.0038,False,"cast")
    a=pi*.215
    p=radial(a)*.183-X*.144
    rod("rubber",p,p-X*.022,.0048,10)
    rod("copper",p-X*.019,p-X*.03,.00435,6)
    rod("pvd",p-X*.027,p-X*.036,.0052,8)

def brakes():
    section("Ventilated disc")
    lathe("cast",O,X,[(-.065,.08),(-.06,.1),(-.047,.111),(-.036,.147),(-.013,.144),
        (-.014,.09),(-.018,.042),(-.059,.04)],52)
    for x in [-.044,-.015]:
        lathe("inox",X*x,X,[(-.004,.107),(-.006,.112),(-.006,.158),
            (-.004,.161),(.004,.161),(.005,.158),(.005,.106)],60)
    for i in range(40):
        a=i*tau/40
        p=radial(a)
        rod("gunmetal",p*.148-.04*X,p*.155-.016*X,.005,5)
        for j in range(2):
            v=radial(a+j*.078)*(.122+j*.022)
            # One inset with a shadowed interior on the outboard face.
            cap("gunmetal",[v-X*.05045+.0036*radial(u) for u in np.linspace(0,tau,7)[:-1]],-X)
    for i in range(10):
        fastener(radial(i*tau/10)*.096-X*.061,-X,.0048,False,"gunmetal")

def upright():
    asset("kora-upright")
    section("Six piston caliper")
    p=V((-.03,.005,.14))
    pad("brake",p,.097,.154,.045,.03,.005)
    for s in sides:
        for y in [-.048,.0,.048]:
            c=p+.044*X*s+Y*y
            rod("brake",c,c+.008*s*X,.021,12,.002)
            fastener(c+.008*s*X,X*s,.0043,False,"gunmetal")
    pad("chalk",p-X*.054,.103,.007,.002,.002,0,Y,-Z)
    section("Hub carrier")
    lathe("gunmetal",O,X,[(-.022,.041),(.028,.059),(.049,.076),(.103,.074),(.13,.045),
            (.144,.045),(.155,.038)],32,caps=True)
    for i in range(6):
        fastener(radial(i*tau/6)*.057+X*.105,X,.008)
    p=[(-.044,-.095),(-.038,-.12),(.03,-.12),(.05,-.081),(.053,.059),(.018,.137),(-.022,.137),(-.043,.045)]
    mould("cast",rounded(p,.011,2),plane(X*.123,-Z,Y),.095,.005,X)
    for y in [-.124,.129]:
        x=.2 if y<0 else .201
        rod("gunmetal",V((x,y,-.047)),V((x,y,.047)),.024,14,.003)
        for s in sides:
            fastener(V((x,y,s*.046)),Z*s,.0115)
    # The toe link and outer coilover clevis both articulate on this carrier.
    # Mirror about the hub so the joints always meet their matching pivots.
    for a,b,c,r in [((.191,.01,.016),(.213,.03,.166),(.218,.035,.294),.018),
                       ((.2,-.124,0),(.226,-.148,-.083),(.243,-.135,-.205),.024)]:
        p=V(c)
        path("cast",[a,b,c],r,.052,12)
        for k in (-1,1):
            q=p+Z*(k*r*1.37)
            rod("gunmetal",q,q+Z*(k*.013),r*1.14,12,.002)
            fastener(q+Z*(k*.014),k*Z,r*.38)
    path("gunmetal",[(.052,0,.022),(.044,0,.098),(-.028,.036,.137)],.012,.034)
    path("rubber",[(.132,.04,.01),(.12,.093,.091),(.024,.075,.15),(-.002,.061,.145)],.005,.04)

    asset("kora-upright-alt")
    for (name,finish),chunks in parts["kora-upright"].items():
        section(name)
        p,n,uv,f=merged(chunks)
        p[:,2]*=-1
        n[:,2]*=-1
        emit(finish,p,n,uv,f[:,::-1])

def build():
    asset("kora-wheel")
    tire()
    beadlock()
    brakes()
    upright()
