"""Three-band lamp buckets, recessed plate pressing, boot floor and hinges."""
from layout import *
from deck import surface
from body import R_END
from fascia import plate,wing

def lamp(s):
    asset('shell')
    section('Rear  /  fluted signal assembly')
    # Continuous quarter skin. Follow the top of the bumper up to the
    # lamp apex, then roll it into the deck. The two lens boundaries are
    # paths in this surface, so the painted return cannot open a gap.
    def inner(v):
        return knots([(0,.025),(.4,.057),(.69,.124),(.86,.219),(.967,.326),(1,.407)],v)
    def outer(v):
        return knots([(0,.968),(.31,.971),(.55,.928),(.744,.86),(.867,.75),(.961,.61),(1,.49)],v)
    def quarter(t,v):
        y=.557+.398*v
        start=V((s*(.605-.004*v),y,2.421+.006*sin(pi*v)-.005*v))
        end=point(s,R_END,y)
        a=t*(1.56-.56*t)
        b=t**3.68
        p=mix(start,end,a)
        p.z=mix(start.z,end.z,b)
        return p
    def lamp_face(u,v,d=0):
        t=mix(inner(v),outer(v),u)
        phase=ramp(.29,1,t)*pi*.5
        normal=X*(s*sin(phase))+Z*cos(phase)
        return quarter(t,v)+normal*(d+.003*sin(pi*u))
    us=sample(0,1,25)
    vv=sample(0,1,24)
    outline=([lamp_face(u,0)for u in us]+[lamp_face(1,v)for v in vv[1:]]+
          [lamp_face(u,1) for u in us[-2::-1]]+[lamp_face(0,v)for v in vv[-2:0:-1]])
    rail('seal',outline,.0074,8,loop=True)
    grid('seal',[[lamp_face(u,v,-.009)for u in us]for v in vv],s*X+Z)
    for mat,a,b in [('blinker',.004,.208),('back-up',.224,.39),('stop',.399,.995)]:
        section('Optics  /  '+mat)
        rows=[]
        for j in range(29):
            u0,u1=j/29,(j+1)/29
            for t,h in [(u0,0),(mix(u0,u1,.38),.00174)]:
                rows.append([lamp_face(t,v,h+.0021) for v in sample(a,b,18 if mat=='stop' else 6)])
        rows.append([lamp_face(1,v,.002)for v in sample(a,b,18 if mat=='stop' else 6)])
        grid(mat,rows,s*X+Z)
        for v in np.arange(a,b,.03):
            rail('crimson' if mat=='stop' else ('amber' if mat=='blinker' else 'bright'),
                 [lamp_face(u,v,.0034)for u in us],.00061,5,False)
        rail('chrome' if mat!='stop' else 'crimson',[lamp_face(u,b,.0029) for u in us],.0029,6)
    # Shoulder blend and seam into the side.
    section('Tail wing  /  rear return')
    for j,edge in [(0,inner),(1,outer)]:
        rows=[]
        for v in vv:
            usx=sample(float(j),edge(v),12)
            rows.append([quarter(t,v)for t in usx])
        grid('sterling',rows,Z+X*s,uv=lambda x,y,z:((x+z)*3,y*3))
    def rail_edge(t):
        p=surface(s,0,False)+X*s*.004
        q=point(s,R_END,belt(R_END))
        return mix(p,q,t)+V((0,.00448,.041))*sin(pi*t)
    def top(t,v):
        a=quarter(t,1)
        b=rail_edge(t)
        p=mix(a,b,v)
        p.y+=(belt(R_END)-.955)*v*(1-v)*t*t
        p.x+=s*.014*sin(v*pi)*t
        p.z+=.006*sin(v*pi)*(1-t)
        # Boundary on the end of the fluted quarter panel.
        return mix(p,point(s,R_END,p.y),ramp(.944,1,t))
    rows=[[top(t,u)for t in sample(0,1,35)]for u in sample(0,1,16)]
    grid('sterling',rows,Z+Y+s*X,uv=lambda x,y,z:(x*3,(y-z)*3))
    strip=[quarter(0,v)for v in vv]+[r[0]for r in rows[1:]]
    grid('jamb',[strip,[p-Z*.026+X*s*.003 for p in strip]],-s*X)
    rail('seal',[p-Z*.006+X*s*.0026 for p in strip],.0022,6)
    # Thin bright sill and black weatherstrip under the lens pod.
    bottom=[quarter(u,0)for u in us]
    grid('sterling',[bottom,[p-Y*.019 for p in bottom]],Z)
    rail('seal',[p-Y*.019 for p in bottom],.004,6)
    rail('chrome',[p-Y*.005 for p in bottom],.0045,6)

def boot():
    asset('trunk')
    section('Number plate pressing')
    # Keep the closing skin continuous around the 70 mm deep plate recess.
    def face(u,v):
        x=u*(.598-.002*v)
        dx=abs(x)
        q=surface(u,0,False)
        y=mix(.551,q.y,v)
        f=max((dx-.254-.018*(y-.69))/.032,(abs(y-.69)-.093)/.024)
        d=.075*(1-ramp(0,1,f))
        z=mix(2.448-.026*u*u,q.z,v)+.008*sin(pi*v)-d
        return V((x,y,z))
    uu=sorted(set(sample(-1,1,90)+[s*x for s in sides for x in sample(.396,.506,10)]))
    vv=sample(0,1,61)
    grid('sterling',[[face(u,v) for u in uu]for v in vv],Z,uv=lambda x,y,z:(x*3,y*3))
    grid('jamb',[[face(u,v)-Z*.018 for u in uu]for v in vv],-Z)
    for s in sides:
        r=[face(s,v) for v in vv]
        grid('jamb',[r,[q-Z*.026-s*X*.011 for q in r]],X*s)
        rail('seal',[q-Z*.009-s*X*.004 for q in r],.0036,6)
    r=[face(u,0)for u in uu]
    grid('jamb',[r,[q-Z*.024+Y*.002 for q in r]],-Y)
    rail('seal',[q-Z*.008-Y*.003 for q in r],.0042,6)
    grid('flock',[[face(u,v)-Z*.028 for u in sample(-.934,.934,30)]for v in sample(.071,.837,18)],-Z,
         uv=lambda x,y,z:(x*4,y*4))
    for s in sides:
        for dx in [.077,.776]:
            for v in [.135,.789]:
                fastener(face(s*dx,v)-Z*.028,-Z,.006,False,'seal')
    section('Badge and lid lock')
    wing(Z,face(0,.751))
    trim('jamb',[face(x,.565)+Z*.0008 for x in uu],Z,.0018,.003,7)
    trim('chrome',[face(x,.571)+Z*.0007 for x in uu],Z,.0012,.0014,6)
    k=face(.702,.321)
    rod('chrome',k,k+Z*.009,.018,24,.0025)
    rod('seal',k+Z*.009,k+Z*.01,.014,18)
    rod('inox',k+Z*.01,k+Z*.011,.012,16)
    rail('socket',[k+Z*.012+Y*h for h in [-.007,.007]],.0015,5)
    cap0=face(0,.56)
    pad('acetal',cap0-Y*.024,.236,.011,.018,.005,.0015)
    plate(False)

def luggage():
    asset('shell')
    section('Trunk pan')
    pad('jamb',(0,.462,2.009),1.199,.803,.037,.079,.008,X,Z)
    pad('flock',(0,.482,2.01),1.145,.78,.019,.073,.006,X,Z)
    for s in sides:
        pad('jamb',(s*.596,.753,1.996),.036,.486,.771,.012,.003)
        pad('flock',(s*.575,.742,1.993),.021,.485,.752,.008,.002)
        section('Fitted carpet  /  side pocket')
        for z in [2.051,2.302]:
            pad('frame',(s*.537,.498,z),.055,.015,.039,.004,.002)
            ring('chrome',(s*.54,.514,z),Z,.017,.0027,16,6)
        # Fold the carpet back across the parcel shelf and wheel tub.
        # A vertical board ends below the gasket and exposes the outer skin.
        ts=sample(.062,.895,34)
        top=[surface(s,t,False) for t in ts]
        gasket=[p+V((s*.013,-.039,0)) for p in top]
        wall=[V((s*.564,.974,p.z)) for p in top]
        grid('flock',[wall,[V((s*.573,.986,p.z))for p in top],
             [mix(a,b,.72)-Y*.006 for a,b in zip(wall,gasket)],gasket],
             -X*s+Y,uv=lambda x,y,z:(z*5,(y-x)*3))
        trim('seal',gasket,Y,.009,.015,10)
        trim('acetal',[q-X*s*.003 for q in wall],X,.003,.007,7)
        zs=sample(1.66,2.07,28)
        rows=[]
        for x in sample(.294,.573,18):
            rows.append([V((s*x,.484+.39*ramp(.304,.468,x)*ramp(2.045,1.783,z),z)) for z in zs])
        grid('flock',rows,Y-X*s,uv=lambda x,y,z:(z*4,(x+y)*3))
        trim('insulator',[V((s*.559,.484+.39*ramp(2.045,1.783,z),z)) for z in zs],-X*s,.004,.004,7)
        # Quarter access cover with an inset pull and a pair of retainers.
        axis=Z*s
        q=V((s*.562,.732,2.174))
        pad('seal',q,.317,.272,.009,.034,.003,axis,Y,5)
        pad('flock',q-X*s*.006,.309,.264,.012,.029,.004,axis,Y,5)
        pad('frame',q+Y*.091-X*s*.013,.079,.034,.009,.013,.003,axis,Y,5)
        pad('socket',q+Y*.091-X*s*.018,.067,.023,.006,.009,.002,axis,Y,4)
        for z in [-.113,.113]:
            fastener(q+Z*z-Y*.097-X*s*.012,-X*s,.006,False,'acetal')
        section('Trunk pan')
    # Removable floor with a bound edge and a recessed lifting handle.
    # A gridded mat follows the tub. Short-range occlusion at the edges
    # should not be interpolated over a single large triangle fan.
    mat=[]
    for z in sample(1.742,2.311,21):
        w=.303+.209*ramp(1.868,2.064,z)-.019*ramp(2.278,2.311,z)
        mat.append([V((x,.502,z)) for x in sample(-w,w,34)])
    grid('flock',mat,Y,uv=lambda x,y,z:(x*5,z*5))
    seam=mat[0]+[r[-1] for r in mat[1:-1]]+mat[-1][::-1]+[r[0]for r in mat[-2:0:-1]]
    grid('flock',[seam+seam[:1],[p-Y*.016 for p in seam+seam[:1]]],close=True)
    trim('seal',seam,Y,.002,.003,8,True)
    for finish,h,w,d in [('acetal',.504,.118,.058),('socket',.507,.098,.042)]:
        pad(finish,(0,h,2.221),w,d,.006,.014,.002,X,Z)
    pad('frame',(0,.512,2.214),.112,.014,.012,.004,.002,X,Z)
    pad('flock',(0,.643,1.667),1.19,.31,.088,.018,.007)
    for start,end in lid_bays(.595):
        pad('flock',((start+end)*.5,.91,1.667),end-start,.235,.088,.012,.006)
        pad('insulator',((start+end)*.5,1.047,1.606),end-start,.069,.05,.008,.003)
        trim('seal',[(u,1.079,1.606) for u in sample(start,end,8)],Y,.005,.008,8)
    for s in sides:
        # Recessed wells behind the carpet. The vertical part of the arm
        # drops into the well when closed, then swings out with the lid.
        q=LID_PIN+X*(s*LID_ARM)
        pad('frame',(q.x,.922,1.464),.062,.301,.017,.006,.002)
        pad('frame',(q.x,.783,1.563),.062,.019,.219,.005,.002)
        for j in sides:
            pad('frame',(q.x+j*.027,.926,1.569),.282,.207,.005,.011,.002,Y,Z)
            pad('acetal',(q.x+j*.028,.913,1.71),.009,.237,.015,.003,.002)
        section('Boot  /  hinge carrier')
        deck_pin(q,Z)
        asset('trunk')
        section('Gooseneck  /  pressed channel and bearing')
        deck_bearing(q)
        # The return must clear the lip of the rear window throughout the
        # stroke. Keep the turn below the lock plate when the lid is shut.
        arc=edges([q-Y*.009,q-Y*.235,q-Y*.235+Z*.261,q-Y*.014+Z*.261,q-Y*.014+Z*.343],.059,9)
        trim('frame',arc,X,.011,.014,10)
        for j in sides:
            trim('gunmetal',[p+X*j*.0095 for p in arc],X,.0024,.008,7)
        pad('jamb',q+Y*.008+Z*.294,.051,.118,.032,.009,.003,X,Z)
        pad('frame',q-Y*.009+Z*.294,.056,.125,.015,.009,.003,X,Z)
        for z in [.25,.336]:
            fastener(q-Y*.016+Z*z,-Y,.0071,True,'zinc')
        asset('shell')
        section('Trunk pan')
    pad('jamb',(0,.496,2.374),1.25,.096,.084,.027,.009)
    pad('acetal',(0,.539,2.362),1.15,.019,.058,.006,.003)
    pad('socket',(0,.553,2.369),.098,.023,.062,.004,.001)
    for x in [.024,-.024]:fastener((x,.564,2.372),Y,.005)
    for s in sides:
        for j in range(10):
            pad('frame',(s*(.089+j*.047),.549,2.365),.027,.043,.004,.003,.001,X,Z)
    path('zinc',[(-.013,.564,2.355),(-.013,.58,2.355),(.013,.58,2.355),(.013,.564,2.355)],.0035,.006,8)

def mirrors():
    for s in sides:
        asset(door(0,s))
        section('Remote mirror  /  pedestal')
        # A rubber shoe, tapered ball joint and die line separate the
        # foldable housing from the fixed door mount.
        shoe=[(.851,1.086,-.88,.028,.084),(.87,1.086,-.88,.027,.084),
              (.889,1.086,-.895,.022,.069),(.918,1.09,-.922,.017,.048),
              (.957,1.098,-.931,.015,.043),(.98,1.102,-.934,.016,.041)]
        rows=[arc(V((s*x,y,z)),Y*h,Z*w,n=32) for x,y,z,h,w in shoe]
        grid('seal',rows[:3],reverse=s<0,close=True)
        grid('bay',rows[2:],reverse=s<0,close=True)
        cap('bay',rows[-1][:-1],s*X)
        rod('seal',(s*.966,1.089,-.931),(s*.966,1.122,-.931),.036,28,.004)
        rod('bay',(s*.966,1.103,-.931),(s*.966,1.151,-.931),.038,28,.004)
        section('Remote mirror  /  satin cap and glass')
        u=V((s*.956,0,.294))
        v=Y;axis=V((-s*.294,0,.956))
        c=V((s*1.003,1.169,-.897))
        # A rounded leading dome with a dished upper edge, thin bezel
        # and a separate recessed reflector on the driver's side.
        # Superelliptic sections progressively round into the leading
        # edge. A uniform corner radius all the way to the cap pinches
        # the highlight into a star.
        def shape(k):
            e=mix(1.,.49,ramp(.28,1.,k))
            def f(t):
                return (1. if t>=0 else -1.)*abs(t)**e
            return [(.103*f(cos(t))+.004,.071*f(sin(t))+.004+.004*f(cos(t)))
                    for t in np.linspace(0,tau,52,endpoint=False)]
        shell=shape(1)
        profiles=[(.043,-.1086),(.23,-.107),(.418,-.101),(.62,-.089),(.806,-.069),(.919,-.046),
                  (.986,-.019),(1,.009),(1,.035),(.993,.04),(.975,.043),
                  (.946,.043),(.926,.041),(.918,.033)]
        rows=[]
        for k,h in profiles:
            rows.append([c+(u*x+v*y)*k+axis*(h+.119*x*k*max(0,-h/.109)) for x,y in shape(k)])
        grid('bay',[row+row[:1] for row in rows],close=True,reverse=s<0)
        cap('bay',rows[0],-axis)
        cap('seal',rows[-1],axis)
        mould('mirror',[(x*.889,y*.878)for x,y in shell],plane(c+axis*.033,u,v,axis),.003,.001,axis)
        trim('seal',rows[6],axis,.0016,.0014,6,True)

def build():
    for s in sides:lamp(s)
    boot()
    luggage()
    mirrors()
    asset('shell')
