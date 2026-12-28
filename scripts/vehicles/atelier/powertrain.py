"""Front and rear cradles, cooling pack, transaxle, exhaust and wing."""
from tools import *
from suspension import front,rear,points
from coachwork import deck
from export import HEIGHT

def axle(z):
    sign=-1 if z<0 else 1
    end=sign*Z
    section("Rear transaxle" if sign>0 else "Front torque tube")
    c=V((0,.488,z))
    lathe("cast",c,X,[(-.221,.052),(-.166,.109),(-.111,.12),(-.079,.147),
        (.069,.145),(.129,.112),(.193,.091),(.22,.049)],36,True)
    for s in sides:
        axis=s*X
        for a,r,w,key in [(.058,.15,.013,'titanium'),(.072,.154,.012,'cast'),
            (.126,.118,.014,'gunmetal'),(.161,.109,.024,'cast'),(.185,.098,.02,'pvd')]:
            rod(key,c+axis*a,c+axis*(a+w),r,30,.003)
        for a in np.linspace(0,tau,13)[:-1]:
            p=Z*sin(a)+Y*cos(a)
            fastener(c+p*.139+axis*.084,axis,.008,False)
            fastener(c+p*.085+axis*.205,axis,.0065,False)
        for a in np.linspace(.36,2.6,6):
            q=c+Y*cos(a)*.141+end*sin(a)*.141
            rail("cast",[q,q+axis*.08,c+(q-c)*.698+axis*.147],.006,6)
    lathe("gunmetal",c,-end,[(.074,.093),(.101,.135),(.196,.131),(.242,.105),
          (.26,.076),(.281,.076),(.311,.052),(.823,.047)],24)
    for d in [.182,.215,.277,.476,.797]:
        rod("cast" if d<.4 else "pvd",c-end*d,c-end*(d+.019),.133 if d<.26 else .081,20,.003)
    section("Suspension pick-ups")
    for s in sides:
        hub=points(1 if sign>0 else 0,s)
        for link in hub['links']:
            name=link['model'].split('-')[-1].split('.')[0]
            if name in ('spring','piston','cv'): continue
            p=V(link['chassis'])+Y*HEIGHT
            # Bolted pickup plates terminate at the very same hard points
            # as the separate moving arms and damper.
            if name=='damper':
                for d in sides:
                    pad("cast",p+Z*d*.043+Y*.006,.075,.084,.014,.02,.002)
                    fastener(p+Z*d*.051,d*Z,.0125)
                continue
            pad("gunmetal",p-s*X*.04,.113,.095,.099,.024,.007)
            for d in sides:
                pad("pvd",p+d*Z*.042,.081,.079,.012,.024,.003)
                fastener(p+Z*d*.0485,d*Z,.013)
        low=V((s*.18,.366,z+.214*sign))
        high=V((s*.241,.63,z+.237*sign))
        damper=V(next(l for l in hub["links"] if l.get("mount")=="chassis")["chassis"])+Y*HEIGHT
        rod("pvd",low,high,.034,14)
        pad("gunmetal",high-Y*.074+end*.026,.098,.223,.017,.03,.004)
        for t in [.19,.53,.74]:
            fastener(mix(low,high,t)+end*.042,end,.012)
        rail("gunmetal",[high,damper-X*s*.126,damper],.027,14)
        lift=.072 if sign>0 else .047
        path("strut",[damper,damper+Y*lift-end*.014,damper+Y*lift-X*s*.207-end*.055],.025,.047)
        for h in [.37,.628]:
            x=.18 if h<.44 else .237
            rod("pvd",V((x*s,h,z-.255)),V((x*s,h,z+.255)),.033,14)
        pad("cast",V((s*.225,.478,z-.203*sign)),.072,.236,.047,.012,.006)
        path("gunmetal",[low,V((s*.169,.312,z-sign*.137)),V((s*.381,.368,.74*sign))],.034,.14)
        rod("pvd",low,V((.205*s,.363,z-.236*sign)),.031,10)
        rod("gunmetal",high,V((s*.262,.625,z-.237*sign)),.026,12)
        rod("pvd",V((s*.276,.644,z-.243*sign)),V((s*.479,1.042,.757*sign)),.031,12)
        path("strut",[V((s*.25,.645,z-.253*sign)),V((s*.336,1.041,z-.356*sign)),
              damper-X*s*.143,damper],.023,.078)
        path("pvd",[low,V((.129*s,.31,z+.28*sign)),V((-.129*s,.31,z+.28*sign))],.019,.026)
        path("gunmetal",[(.367*s,1.019,z-.139*sign),(.381*s,.726,z+.03*sign),
              (.276*s,.597,z-.11*sign)],.009,.051)
    rod("pvd",V((-.277,.646,z+.226*sign)),V((.277,.646,z+.226*sign)),.022)
    height=1.196 if sign>0 else 1.023
    rod("pvd",V((-.308,height,z+.111*sign)),V((.308,height,z+.111*sign)),.028)
    rod("gunmetal",V((-.184,.325,z+.26*sign)),V((.184,.325,z+.26*sign)),.028)
    # Centre skid protects the sump. Its outer flanges sit behind the frame.
    if sign>0:
        face=V((0,.306,z+.303))
        pts=rounded([(-.196,.056),(.196,.056),(.159,-.049),(-.161,-.049)],.021)
        mould("titanium",pts,plane(face,X,Y+Z*.33),.017,.003,Z)
        for s in sides:
            fastener(face+X*s*.113+Z*.018,Z,.012)
        pad("cast",V((0,.258,z+.044)),.293,.542,.026,.025,.005,X,Z)
    else:
        pad("cast",V((0,.298,z)),.481,.643,.035,.02,.006,X,Z)

def banks():
    section("V6  /  charge plumbing")
    pad("gunmetal",V((0,.823,1.159)),.643,.425,.801,.075,.033)
    for s in sides:
        c=V((.232*s,1.05,1.071))
        up=V((.536*s,.844,0))
        t=V((.844,-.536*s,0))
        pad("cast",c,.281,.614,.185,.033,.012,t,Z)
        pad("pvd",c+.092*up,.256,.567,.057,.021,.008,t,Z)
        for j in range(4):
            pad("cast",c+up*.122+t*(j-1.5)*.032,.013,.487,.012,.005,.002,t,Z)
        for j in range(3):
            z=.931+j*.196
            path("titanium",[(.288*s,.913,z),(.412*s,.898,z),(.423*s,.787,z+.041),
                (.419*s,.78,1.536+j*.02)],.031,.071,12)
            fastener(c+up*.127+t*.084+Z*(j-1)*.191,up,.009)
        path("gunmetal",[(s*.302,1.139,1.172),(s*.206,1.197,1.241),
            (s*.056,1.201,1.251),(s*.05,1.116,.836)],.059,.089,16)
        rod("brake",V((s*.056,1.163,.91)),V((s*.056,1.194,1.02)),.064,14,.005)
        end=V((.411*s,.776,1.979))
        path("cast",[(.396*s,.782,1.262),(.409*s,.767,1.504),(.413*s,.776,1.579),
            end-Z*.242],.054,.06,16)
        lathe("titanium",end,-Z,[(0,.073),(.005,.076),(.026,.076),(.056,.075),
               (.076,.081),(.228,.078),(.262,.061),(.312,.055)],32,False)
        for z,r,mat in [(.009,.076,"inox"),(.062,.078,"copper"),(.093,.081,"cast"),
                        (.16,.081,"titanium"),(.216,.08,"cast")]:
            ring(mat,end-Z*z,Z,r,.0032,30,6)
        lathe("socket",end,Z,[(-.234,.062),(-.036,.066),(-.008,.067),(-.002,.07)],30,reverse=True)
        rod("socket",end-Z*.225,end-Z*.219,.065,21)
        ring("inox",end,Z,.071,.004,32,7)
        # High-pressure hose, clips and corrugated heat shields.
        path("rubber",[(s*.31,.631,1.398),(s*.431,.745,1.325),
             (s*.344,.935,1.564),(s*.373,1.021,1.637)],.012,.07,9)
        for j in range(5):
            x=.358+j*.008
            h=.704+j*.012
            p=V((s*x,h,1.298+j*.005))
            ring("cast",p,Y,.018,.0035,12,5)
        p=V((s*.326,.688,1.558))
        rod("gunmetal",p-Z*.19,p+Z*.086,.042,18,.004)
        fastener(p+Z*.087,Z,.014)
    for j in range(4):
        y=.707+.044*j
        path("pvd",[(-.388,y+.023,1.526),(-.28,y,1.607),(.242,y,1.607),(.384,y+.009,1.542)],.014,.049,10)
        for s in sides:
            p=V((s*.196,y,1.607))
            rod("cast",p-X*.007,p+X*.007,.016,10)

def fan(s):
    section("Rear cooling fans")
    p=V((.194*s,1.105,1.774))
    pad("pvd",p-.055*Z,.389,.39,.103,.03,.007)
    def radial(a): return V((cos(a),sin(a),0))
    lathe("graphite",p,Z,[(-.004,.18),(.017,.181),(.022,.175),(.023,.169)],46)
    rod("socket",p-.011*Z,p+.002*Z,.176,40)
    for i in range(9):
        a=i*tau/9
        def blade(t,v):
            r=.041+.12*v
            theta=a+.552*t+.25*v*v
            return p+radial(theta)*r+Z*(.005+.01*t)
        patch("gunmetal",blade,3,5,Z)
    for r in [.055,.074,.093,.112,.131,.15,.169]:
        ring("gunmetal",p+Z*.027,Z,r,.0023,44,5)
    for i in range(12):
        a=tau*i/12
        rod("cast" if i%3==0 else "gunmetal",p+Z*.031,p+Z*.031+radial(a)*.179,.0029,6)
    lathe("gunmetal",p,Z,[(.016,.056),(.032,.055),(.045,.048),(.05,.043)],24,True)
    lathe("cast",p,Z,[(.042,.041),(.052,.039),(.058,.029)],20,True)
    fastener(p+Z*.058,Z,.011,True,"gunmetal")
    for x in sides:
        for y in sides:
            fastener(p+V((x*.164,y*.166,-.003)),Z,.01)
    section("Rear space frame")
    p=V((s*.476,.889,1.685))
    a=V((s*.28,1.301,1.667))
    # Deliberately visible from the follow camera.
    path("strut",[a,(s*.423,1.266,1.715),p,(s*.309,.882,1.704),
        (s*.114,.666,1.707),(-s*.003,.666,1.707)],.021,.024,13)
    path("pvd",[p,(s*.404,.876,1.417),(s*.354,1.047,1.18)],.019,.048)
    rail("strut",[p,V((s*.431,1.116,1.55))],.016,10)
    for pos in [p,a,V((s*.325,.895,1.706))]:
        rod("cast",pos-.019*Z,pos+.029*Z,.026,10,.003)
        fastener(pos+Z*.029,Z,.011)
    p=V((s*.115,.665,1.706))
    rod("gunmetal",p,p+V((s*.058,-.058,-.102)),.018,12)
    c=V((s*.433,1.037,1.547))
    lathe("cast",c,Y,[(-.043,.027),(-.03,.045),(.084,.045),(.096,.034)],16,True)
    rod("gunmetal",c+Y*.081,c+Y*.112,.045,18,.004)
    fastener(c+Y*.111,Y,.012,False)
    path("rubber",[c,(.432*s,.947,1.607),p],.011,.032)
    for y in [.922,1.289]:
        c=V((s*.245,y,1.727))
        rod("cast",c,c+X*s*.111,.015,9)
    for j in range(3):
        p=V((s*(.299+.018*j),1.285,1.651))
        path("rubber",[p,(s*.26,1.302+.006*j,1.753),(s*.018,1.304+.006*j,1.761)],.005,.03,8)

def aero():
    section("Carbon wing  /  swan brackets")
    def blade(u,v):
        x=.838*u
        y=1.716-.019*u*u+.065*v-.013*sin(pi*v)
        z=1.538+.39*v+.032*u*u
        return V((x,y,z))
    def foil(u,v,t):
        return blade(2*u-1,v)+Y*t*(.003+.026*sin(pi*sqrt(v)))
    for s in sides:
        patch("carbon",lambda u,v:foil(u,v,s),27,18,s*Y,lambda x,y,z:(x,z))
        v=(s+1)/2
        rail("graphite",[blade(u,v) for u in np.linspace(-1,1,38)],.005,7)
        # Outboard fence with compound leading edge.
        def edge(u,v,w):
            return V((s*(.838+v*.24+w),1.702+v,1.716+u))
        p=rounded([(-.212,.057),(-.129,-.021),(.094,-.066),(.138,-.051),
                   (.238,.054),(.259,.134),(.137,.087)],.04,4)
        mould("carbon",p,edge,.012,.003,X*s,concave=True)
        for z in [-.09,.13]:
            fastener(edge(z,.014+z*.128,.011),X*s,.0046,False)
        a=V((s*.405,1.408,1.664))
        up=V((0,.995,-.091))
        pad("pvd",a,.106,.292,.054,.023,.004,X,V((0,-.1,.995)))
        p=V((s*.405,1.712,1.742))
        pad("pvd",p,.093,.275,.04,.017,.003,X,V((0,.16,.988)))
        for d in sides:
            base=a+X*d*.026
            for z in [-.107,.107]:
                c=base+Z*z+Y*(.018-.1*z)
                fastener(c+Y*.013,Y,.0067)
                path("pvd",[c,base+Y*.042+Z*z,
                    p+X*d*.026+Z*z+Y*.16*z],.012,.025,9)
                fastener(p+Z*z+X*d*.038+Y*.16*z,X*d,.0097)
            rail("gunmetal",[base+Z*.099,p+X*d*.026-Z*.091],.011,8)
        for z in [-.088,.087]:
            rod("cast",p+Z*z-X*.044+Y*.16*z,p+Z*z+X*.044+Y*.16*z,.014,10)
        # Countersunk fuel cap angled with the shoulder.
        c=deck(s,1.017,.79)+Y*.003
        axis=V((s*.218,.963,-.151)).normalized()
        lathe("gunmetal",c,axis,[(-.014,.067),(.002,.069),(.006,.064),(.009,.055)],26,True)
        lathe("cast",c,axis,[(.008,.055),(.014,.053),(.016,.046)],26,True)
        ring("inox",c+axis*.017,axis,.034,.0024,22,6)
        u,v,_=frame(axis)
        for a0 in np.linspace(0,tau,9)[:-1]:
            fastener(c+axis*.009+(u*cos(a0)+v*sin(a0))*.061,axis,.0033,False,"inox")
        rod("pvd",c+axis*.018-u*.024,c+axis*.018+u*.024,.008,8)

def cooling():
    section("Front bulkhead")
    pad("pvd",V((0,.788,-1.433)),.72,.443,1.048,.041,.018)
    pad("socket",V((0,.805,-1.958)),.756,.406,.167,.041,.011)
    for s in sides:
        rail("gunmetal",[(.411*s,.689,-2.091),(.238*s,.631,-1.696)],.027,11)
        rail("pvd",[(.381*s,.625,-2.079),(.225*s,.377,-1.685)],.028,10)
        path("strut",[(.441*s,.702,-2.076),(.328*s,.864,-1.941),
                (.422*s,1.017,-1.692),(.461*s,1.042,-1.338)],.021,.039,12)
        path("rubber",[(.42*s,.732,-2.057),(.353*s,.761,-1.896),
            (.324*s,.921,-1.834),(.29*s,1.014,-1.685)],.011,.06,9)
        rod("gunmetal",V((.251*s,.368,-1.708)),V((.161*s,.328,-1.284)),.036,10)
        pad("socket",V((.633*s,.96,-1.943)),.323,.074,.066,.038,.009)
    rod("pvd",V((-.427,.634,-2.077)),V((.427,.634,-2.077)),.038,14)
    for s in sides:
        rod("pvd",V((.44*s,.38,-.913)),V((.44*s,.38,.87)),.032,12)
        pad("graphite",V((.552*s,.729,-.041)),.068,.76,1.431,.019,.005)
        for d in [-.735,.683]:
            pad("pvd",V((.489*s,.796,d)),.244,.807,.045,.047,.007)

def build():
    axle(front)
    axle(rear)
    cooling()
    banks()
    for s in sides: fan(s)
    aero()
