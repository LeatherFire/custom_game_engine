"""Longitudinal V8, accessory belt and cast four speed automatic."""
from layout import *

def flange(c,n,r,count,finish='cast'):
    rod(finish,c-n*.008,c+n*.008,r,28,.002)
    up=Y if abs(n.y)<.9 else X
    for a in np.linspace(0,tau,count,endpoint=False):
        p=c+(up*cos(a)+n.cross(up)*sin(a))*(r-.009)
        fastener(p+n*.009,n,.006,False,'zinc')

def transmission():
    section('Automatic  /  torque converter and oil pan')
    c=V((0,.381,-1.457))
    # Turned bell and longitudinal ribs taper down to the output flange.
    sections=[(0,.149),(.029,.175),(.047,.176),(.122,.169),(.165,.149),
              (.197,.123),(.246,.113),(.385,.109),(.438,.101),(.469,.072),
              (.512,.066),(.581,.064),(.616,.057),(.631,.047)]
    axis=(Z-Y*.114).normalized()
    up=axis.cross(X)
    lathe('cast',c,axis,sections,36,True)
    for angle in np.linspace(-pi*.511,pi*.511,11):
        arm=up*cos(angle)+X*sin(angle)
        strip=[c+axis*y+arm*r for y,r in sections[2:-2]]
        rail('satin',strip,.0055,6,False)
    for i in [1,4,6,7,10,12]:
        h,r=sections[i]
        ring('zinc',c+h*axis,axis,r,.006,30,6)
    flange(c+.45*axis,axis,.108,6)
    flange(c+.616*axis,axis,.068,5,'lead')
    pad('seal',(0,.222,-1.16),.268,.332,.026,.032,.007,X,Z)
    pad('cast',(0,.238,-1.16),.265,.33,.065,.033,.012,X,Z)
    for s in sides:
        for k in range(5):
            fastener((s*.119,.205,-1.296+k*.065),-Y,.008,True)
        for i in [0,2,4,6,8]:
            h,r=sections[i]
            fastener(c+axis*(h+.013)+s*X*r,axis,.009,True,'faded')
        rail('satin',[c+r*X*s+axis*d-Y*.042 for d,r in sections[1:10]],.007,8)
    q=V((.181,.444,-1.449))
    rod('bay',q-Z*.144,q+Z*.022,.051,21,.002)
    rod('cast',q-Z*.004,q+Z*.077,.047,19,.008)
    rod('frame',q+X*.035-Z*.096,q+X*.035,.023,15,.002)
    fastener(q+Z*.077,Z,.009,True,'faded')

def block():
    section('V8  /  cast crankcase, banks and sump')
    pad('cast',(0,.502,-1.715),.328,.383,.541,.052,.016,n=5)
    pad('lead',(0,.299,-1.693),.311,.481,.039,.035,.008,X,Z)
    pad('anodized',(0,.269,-1.711),.282,.442,.062,.044,.011,X,Z)
    fastener((.077,.235,-1.53),-Y,.012,True,'faded')
    pad('cast',(0,.497,-1.988),.371,.398,.063,.084,.009,n=7)
    for s in sides:
        # Individual exhaust runners head to the collector below the head.
        for j in range(4):
            z=-1.91+j*.126
            p=V((s*.216,.576,z))
            flange(p,X*s,.038,2,'cast')
            path('lead',[p,p+X*s*(.059+.018*j),p+X*s*(.099-.008*j)-Y*.052+Z*.01,
                 V((s*(.277-.013*j),.452,z+.051)),V((s*.237,.391,-1.512))],.022,.033,10)
        up=V((s*.655,.756,0)).normalized()
        u=V((.756,-s*.655,0)).normalized()
        c=V((s*.148,.667,-1.724+s*.014))
        for d,w,h,l,r,mat in [(-.04,.261,.179,.527,.036,'cast'),(.027,.246,.023,.523,.029,'lead'),
                (.055,.252,.048,.529,.037,'cast'),(.082,.23,.012,.503,.036,'seal'),
                (.103,.223,.046,.499,.037,'bay'),(.129,.201,.063,.48,.033,'bay')]:
            pad(mat,c+d*up,w,h,l,r,min(h*.31,.013),u,up,4)
        for k in range(4):
            p=c+Z*(-.194+.126*k)+up*.151
            rod('rubber',p,p+up*.017,.032,18,.002)
            pad('acetal',p+up*.02,.063,.029,.052,.007,.003,u,up)
            rod('seal',p+X*(.011*s)+up*.017,p+X*(.061*s)+up*.017,.011,12)
            fastener(p-up*.012+u*s*.094,up,.007,True,'faded')
            for j in [-1,1]:
                rail('satin',[p-up*d+u*j*.128-Z*.035 for d in [.083,.163,.241]],.005,6)
        for t in sample(-.204,.204,5):
            fastener(c+Z*t+s*u*.111+up*.076,up,.0075,True)
        for j in range(6):
            fastener((s*.14,.278,-1.89+j*.078),-Y,.006,False,'zinc')
        p=V((s*.226,.394,-1.712))
        pad('frame',p,.212,.054,.097,.016,.004,u,up)
        pad('seal',p+s*X*.077,.083,.085,.082,.013,.004)
        fastener(p+s*X*.084+Y*.045,Y,.012,True,'faded')
    pad('anodized',(0,.791,-1.635),.196,.412,.127,.039,.009,X,Z)
    for j in range(5):
        z=-1.472-.069*j
        path('bay',[(-.142,.695,z),(-.101,.821,z),(.075,.819,z),(.148,.702,z)],.028,.052,10)
        ring('satin',(0,.819,z),X,.03,.0022,16,5)

def alternator(q):
    section('Accessories  /  ventilated alternator and windings')
    p=q+Z*.036
    n=-Z
    rod('cast',p-Z*.001,p+Z*.141,.078,32,.009)
    rod('copper',p-Z*.006,p+Z*.125,.079,32,.004)
    rod('anodized',p-Z*.005,p+Z*.113,.078,32)
    rod('zinc',p,p+Z*.003,.083,32,.001)
    for k in range(22):
        t=tau*k/22
        arm=X*cos(t)+Y*sin(t)
        wire=[p+arm*r+Z*z for r,z in [(.028,-.009),(.047,-.014),(.075,-.009),
                  (.083,.002),(.085,.024),(.084,.048)]]
        rail('zinc',wire,.005,7)
        rail('cast',[p+arm*.083+Z*z for z in [.082,.128]],.004,6)
    for z,r in [(.004,.082),(.043,.085),(.084,.085),(.12,.083)]:
        ring('zinc',p+Z*z,Z,r,.005,26,7)
    for r in [.036,.067]:ring('satin',p-Z*.01,Z,r,.0028,26,6)
    for i in sides:
        rod('cast',p+i*X*.087,p+i*X*.087+Z*.125,.016,12,.003)
        fastener(p+i*X*.087,-Z,.009,True,'faded')

def belt():
    section('Accessories  /  tensioner and compressor')
    z=-2.067
    pulleys=[(-.211,.52,.062),(-.194,.666,.038),(.0,.776,.032),
             (.191,.667,.046),(.155,.43,.051),(.0,.394,.083)]
    points=[V((x,y,z))for x,y,r in pulleys]
    def tangent(i,j):
        a,b=points[i],points[j]
        v=(b-a).normalized()
        d=(pulleys[i][2]-pulleys[j][2])/(b-a).length
        return Z.cross(v)*sqrt(1-d*d)+v*d
    centers=[]
    for j,(x,y,r)in enumerate(pulleys):
        if j==2:alternator(points[j])
        section('Accessories  /  serpentine drive')
        p=points[j]
        if j!=2:
            rod('cast',p+Z*.019,p+Z*.132,r*1.167,24,.006)
            if not j:
                for i in range(4):
                    ring('satin',p+Z*(.028+i*.028),Z,r*1.157,.0031,20,5)
        lathe('frame',p,Z,[(-.022,r*.71),(-.021,r*.95),(-.018,r+.003),(-.015,r+.003),
              (-.013,r),(.013,r),(.016,r+.003),(.02,r+.003),(.021,r*.78)],28,True)
        for d,k in [(-.024,.67),(-.026,.38)]:ring('anodized',p+Z*d,Z,r*k,.0026,22,5)
        fastener(p-Z*.024,-Z,.0105,True,'faded')
        a=tangent(j-1,j)
        b=tangent(j,(j+1)%len(points))
        left,right=atan2(a.y,a.x),atan2(b.y,b.x)
        if right>left:right-=tau
        for t in sample(left,right,8):
            centers.append((p,(X*cos(t)+Y*sin(t)),r))
    for dy in [0,.006]:
        row=[[p+n*(r+dy)+Z*d for p,n,r in centers]for d in [-.012,.012]]
        grid('seal',[q+q[:1]for q in row],close=True,reverse=not dy)
    for dz in [-.012,.012]:
        row=[[p+n*(r+d)+Z*dz for p,n,r in centers]for d in [0,.006]]
        grid('seal',[q+q[:1]for q in row],Z*dz,close=True)
    q=V((.0,.574,z))
    rod('anodized',q-Z*.019,q+Z*.071,.077,32,.005)
    for r in [.071,.054,.029]:
        ring('lead',q-Z*.019,Z,r,.003,22,6)
    for t in sample(0,1,6)[:-1]:
        fastener(q-Z*.021+(.047*X*cos(t*tau)+.047*Y*sin(t*tau)),-Z,.006,False)

def build():
    asset('chassis')
    transmission()
    block()
    belt()
