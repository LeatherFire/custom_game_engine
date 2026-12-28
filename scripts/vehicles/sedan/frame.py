"""Boxed frame rails, rear carrier, propeller shaft and exhaust."""
from layout import *

# Bend the two rails over the rear axle and around the steering gear.
PROFILE=[(-2.31,.381,.366),(-2.196,.378,.374),(-1.929,.362,.388),
         (-1.641,.349,.411),(-1.367,.355,.39),(-1.169,.381,.314),
         (-.945,.485,.269),(-.681,.542,.268),(.535,.542,.268),
         (.764,.516,.277),(.966,.429,.341),(1.208,.368,.478),
         (1.448,.353,.519),(1.669,.365,.475),(1.867,.455,.357),
         (2.087,.514,.351),(2.305,.514,.352)]

def runner(s,z):
    x,y=knots(PROFILE,z)
    return V((s*x,y,z))

def beam(s):
    section('Box rail  /  formed lip & mounts')
    zz=sorted(set([z for z,*_ in PROFILE]+sample(-2.31,2.305,90)))
    cut=rectangle(.079,.118,.009,4)
    rows=[[runner(s,z)+X*x+Y*y for x,y in cut]for z in zz]
    grid('frame',[row+row[:1]for row in rows],uv=lambda x,y,z:((x+y)*4,z*3),close=True)
    for r,side in [(rows[0],-1),(rows[-1],1)]:cap('frame',r,side*Z)
    for j in sides:
        trim('anodized',[runner(s,z)+X*(s*.039)+j*Y*.043 for z in zz],s*X,.002,.003,5)
    for z0 in [-2.25,-1.96,-1.05,-.79,.22,.665,.953,1.09,1.697,1.88,2.209]:
        c=runner(s,z0)
        for d in [-.043,.023]:
            p=runner(s,z0+d)
            n=(p-runner(s,z0+d-.001)).cross(X).normalized()
            p+=Y*.059
            rod('socket',p-n*.003,p+n*.0006,.011 if d>0 else .015,16)
            ring('lead',p,n,.011 if d>0 else .015,.0013,16,5)
        q=c+X*(.04*s)
        fastener(q,s*X,.011,True,'faded')
        for dz in [-.076,.076]:
            q=runner(s,z0+dz)+X*.039*s
            rod('socket',q-X*s*.004,q+X*s*.001,.008,10)
    for z in [-2.127,-1.028,-.714,.448,.841,1.891,2.22]:
        q=runner(s,z)
        pad('frame',q,.088,.129,.061,.012,.003)
        pad('frame',q+X*s*.063+Y*.014,.124,.051,.076,.011,.003)
        rod('seal',q+X*s*.091,q+X*s*.091+Y*.057,.03,14,.002)
        fastener(q+X*s*.091+Y*.057,Y,.01,True,'faded')

def crossmembers():
    section('Crossmembers  /  drop centre')
    for z in [-2.292,-1.874,-1.403,-.945,.175,1.034,1.627,2.279]:
        x,y=knots(PROFILE,z)
        drop=knots([(-2.31,.037),(-1.874,.191),(-1.403,.193),(-.945,.072),
                    (.175,-.066),(1.034,-.065),(1.627,.041),(2.279,0)],z)
        row=rectangle(.078,.069,.006,3)
        def origin(t):return V((t*x,y-ramp(1.,.49,abs(t))*drop,z))
        grid('frame',[[origin(t)+Y*u+Z*v for u,v in row+row[:1]]for t in sample(-1,1,24)],close=True)
        for s in sides:
            pad('anodized',origin(s)+Z*.034,.095,.106,.018,.007,.002)
            for k in sides:
                fastener(origin(s)+Z*.044+Y*k*.033,Z,.008,True,'faded')
            if z in [-2.292,2.279]:
                for j in range(3):
                    p=origin(s*(.58+.139*j))-Z*.035
                    rod('socket',p,p-Z*.001,.009,12)
    section('Tank cradle and front towing eye')
    for s in sides:
        p=runner(s,2.235)
        pad('frame',p+Y*.063,.093,.116,.058,.015,.004)
        rod('faded',p+Y*.086-X*.056,p+Y*.086+X*.056,.009,10)
        q=runner(s,-2.277)
        pad('frame',q-X*s*.018,.108,.135,.067,.016,.004)
        path('frame',[q+s*X*x+Y*y-Z*.032 for x,y in [(0,0),(.036,-.08),(.115,-.07),(.142,.015)]],
             .014,.029,10)

def shaft():
    section('Final drive  /  carrier')
    c=V((0,.371,REAR))
    lathe('cast',c,Z,[(-.221,.041),(-.178,.05),(-.114,.075),(-.077,.108),
          (-.031,.136),(.029,.136),(.042,.148),(.058,.148),(.068,.126),(.086,.123),
          (.112,.095),(.124,.048)],38,True)
    lathe('titanium',c,X,[(-.145,.065),(-.117,.089),(-.065,.102),(.071,.102),
          (.12,.083),(.148,.065)],30,True)
    ring('zinc',c+Z*.043,Z,.145,.006,42,6)
    for t in np.linspace(0,tau,12,endpoint=False):
        r=cos(t)*X+sin(t)*Y
        fastener(c+r*.136+Z*.061,Z,.0075)
        if abs(r.x)>.78:
            path('cast',[c-Z*.151+r*.048,c-Z*.074+r*.108,c+Z*.036+r*.144],.008,.021,6)
    for s in sides:
        q=c+X*s*.126
        ring('anodized',q,X,.071,.008,24,5)
        for j in range(4):
            t=j*pi*.5
            fastener(q+Z*(cos(t)*.07)+Y*(sin(t)*.07)+X*s*.006,X*s,.006,True,'faded')
        path('frame',[q,c+X*s*.191+Y*.069,c+X*s*.309+Y*.129],.024,.039,12)
    section('Two-piece propeller shaft')
    points=[V((0,.307,-.804)),V((0,.291,.153)),c-Z*.196]
    for a,b in zip(points,points[1:]):
        n=(b-a).normalized()
        rod('titanium',a,b,.04,28,.004)
        for p,d in [(a,1),(b,-1)]:
            lathe('gunmetal',p,n*d,[(-.032,.041),(-.026,.052),(.027,.052),(.035,.044),(.063,.042)],20,True)
            for t in [.034,.095]:ring('satin',p+n*d*t,n,.041,.003,24,6)
    for p in points:
        rod('cast',p-X*.059,p+X*.059,.024,16,.003)
        for s in sides:fastener(p+X*.059*s,X*s,.012,False,'faded')
    ring('seal',points[1],Z,.065,.016,20,8)
    pad('frame',points[1]+Y*.073,.195,.028,.071,.006,.004)

def exhaust(s):
    section('Dual exhaust  /  catalyst, resonator and muffler')
    # Header, catalytic converter, split crossover, rear axle kick and tip.
    spine=[(.198,.51,-1.733),(.247,.415,-1.484),(.245,.228,-1.211),(.241,.217,-.789),
           (.286,.217,-.644),(.286,.217,.061),(.29,.217,.721),(.282,.231,.854),
           (.255,.357,1.104),(.235,.51,1.264),(.235,.523,1.576),(.298,.294,1.869),
           (.309,.31,2.037),(.365,.331,2.159),(.407,.323,2.299)]
    path('titanium',[(x*s,y,z)for x,y,z in spine],.028,.092,16,6)
    for x,y,z,l,w,h in [(.242,.226,-1.025,.264,.133,.091),
                       (.286,.249,.406,.436,.184,.127),(.345,.332,2.095,.276,.217,.114)]:
        c=V((s*x,y,z))
        pad('titanium',c,w,h,l,h*.46,.016,n=6)
        for j in sides:
            p=c+j*Z*(l*.5)
            ring('cast',p,Z,.032,.005,18,6)
            trim('satin',[p+x*X+y*Y for x,y in rectangle(w-.012,h-.009,(h-.012)*.45,6)],
                 Z,.0057,.0057,6,True)
            q=runner(s,z)
            path('lead',[c+Y*(h*.5),c+Y*.095+X*s*.071,q+.018*Y],.006,.021,6)
    for x,y,z in [(s*.24,.22,-.84),(s*.286,.217,-.204),(s*.29,.217,.707),
                  (s*.235,.519,1.394),(s*.407,.323,2.294)]:
        q=V((x,y,z))
        rod('cast',q-Z*.01,q+Z*.01,.033,14,.002)
        fastener(q+Y*.033,Y,.006)
    # Rolled-down factory outlets stay behind the rear valance.
    d=(Z-Y*.394).normalized()
    p=V((s*.407,.298,2.355))
    lathe('satin',p,d,[(-.072,.03),(-.064,.032),(.002,.032),(.006,.031),
                     (.004,.029),(-.06,.028)],26)
    rod('socket',p-d*.039,p-d*.037,.029,22)
    ring('anodized',p,d,.031,.0015,24,5)

def build():
    asset('chassis')
    for s in sides:beam(s)
    crossmembers()
    shaft()
    for s in sides:exhaust(s)
