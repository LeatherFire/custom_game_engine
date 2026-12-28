"""Touring tyre, three-layer lace wheel and service brakes. Local outward is -X."""
from layout import *
A=-X

def radial(a):
    return Y*cos(a)+Z*sin(a)

def tyre():
    section('Touring  /  four rain channels')
    lathe('ridge',O,X,[(-.102,.214),(-.111,.282),(-.099,.337),(-.091,.35),
          (-.081,.358),(-.061,.362),(-.04,.363),(0,.364),(.04,.363),
          (.061,.362),(.081,.358),(.091,.35),(.099,.337),(.111,.282),(.102,.214)],96)
    # Crown, shoulder and a staggered sipe on each block.
    def crown(x):
        return .371-.004*(x/.091)**2-.018*ramp(.081,.112,abs(x))
    count=64
    for k in range(count):
        a=tau*k/count
        for j,(x0,x1) in enumerate([(-.107,-.064),(-.057,-.024),(-.017,.017),(.024,.057),(.064,.107)]):
            sign=1 if j<2 else -1
            shoulder=j==0 or j==4
            delta=(-sign*.012 if shoulder else sign*.006 if j!=2 else .009)
            u=sample(x0,x1,5 if shoulder else 3)
            # Push the shoulder lugs across the seam to meet the fluted wall.
            def tread(x,v,h=0):
                sweep=(x-x0)/(x1-x0)
                angle=a+(v+(sweep-.5)*delta+.004*j+.0013*sin(pi*sweep*2))/.37
                return x*X+radial(angle)*(crown(x)+h)
            rows=[[tread(x,v,h)for x in u]for v,h in [
                (-.018,-.009),(-.0175,-.0013),(-.0164,0),(.0156,0),(.0168,-.0013),(.0177,-.009)]]
            grid('tyre',rows,radial(a))
            for col in [0,-1]:
                grid('ridge',[[r[col],r[col]-radial(a)*.0082] for r in rows[1:-1]],X*(1 if col else -1))
            if j!=2:
                v=.001*(-1)**k
                grid('ridge',[[tread(x,v+.002*sin(122*x)+.0011*d,.00021)for x in u] for d in [-.5,.5]],radial(a))
    for s in sides:
        profile=[(.095,.222),(.106,.235),(.11,.243),(.114,.246),(.111,.254),
           (.113,.267),(.114,.284),(.113,.297),(.111,.316),(.107,.333),(.102,.343),(.095,.35)]
        rows=[[s*X*x+radial(s*t)*r for t in np.linspace(0,tau,115)] for x,r in profile]
        uv=[[(1-t,1-(r-.23)/.12)for t in np.linspace(0,1,115)]for _,r in profile]
        grid('touring',rows,uv=uv,close=True)
        for x,r,wire in [(.111,.252,.0023),(.112,.256,.0013),(.111,.316,.0013),
                          (.108,.328,.001),(.105,.337,.0012)]:
            ring('ridge',X*x*s,X,r,wire,92,5)
        for a in np.linspace(0,tau,96,endpoint=False):
            pt=s*X*.1117+radial(a)*.313
            rod('ridge',pt,pt-X*s*.003+radial(a+.002)*.012,.00064,4,caps=False)

def lace():
    section('18 inch alloy  /  turned rim')
    lathe('smoke',O,A,[(-.098,.222),(-.097,.232),(-.091,.236),(-.084,.232),(-.075,.219),(.04,.216),
                         (.084,.221),(.091,.227)],96)
    lathe('chrome',O,A,[(.083,.219),(.088,.239),(.093,.241),(.097,.239),(.098,.233),(.095,.226),
                         (.091,.219),(.084,.211),(.071,.203),(.057,.201),(.049,.197),(.038,.198)],112)
    for x,r,w in [(.098,.228,.00145),(.085,.212,.0024),(.068,.203,.0026),(.099,.239,.0012)]:
        ring('bright',A*x,A,r,w,96,6)
    section('Cross lace  /  48 pairs')
    # Tapered radial spokes in two layers. Each nipple has a separate seat
    # on the turned barrel. Opposing chords produce the diamond openings.
    for a in np.linspace(0,tau,24,endpoint=False):
        for k in sides:
            def end(r,q,x):
                return radial(a+k*q)*r+A*x
            path0=[end(.067,-.073,.084),end(.082,0,.086),end(.158,.159,.078),
                   end(.191,.219,.068),end(.208,.238,.07)]
            rail('chrome',path0,[.0051,.00465,.00345,.00351,.0048],7,False)
            # Second fan lands halfway between the outer lugs.
            rail('satin',[end(.074,.024,.063),end(.11,.227,.065),end(.189,.415,.058),end(.206,.444,.059)],
                 [.0041,.0037,.00245,.004],6,False)
            rod('bright',end(.195,.222,.068),end(.207,.238,.069),.0053,7,.0007,False)
    section('Convex hub cap and air valve')
    lathe('smoke',O,A,[(.014,.069),(.045,.074),(.078,.082),(.084,.08),(.087,.076)],52,True)
    lathe('chrome',O,A,[(.078,.073),(.084,.079),(.091,.079),(.093,.076),(.094,.071)],64)
    lathe('satin',O,A,[(.092,.075),(.096,.073),(.099,.061),(.101,.04),(.102,.014),(.102,.002)],68,True)
    ring('bright',A*.102,A,.013,.001,40,6)
    rod('chrome',A*.102,A*.103,.011,36,.0003)
    for j in range(3):
        x=.0115-j*.0026
        for k in sides:
            rod('satin',A*.1034+Y*(.003-.003*j),A*.1034+Z*x*k+Y*(.003-.002*j),.00077,5)
    pos=radial(1.14)*.207
    rod('seal',pos+A*.068,pos+A*.089,.0041)
    rod('zinc',pos+A*.086,pos+A*.09,.0039)
    rod('seal',pos+A*.09,pos+A*.097,.004,8)
    section('Vented iron rotor')
    lathe('cast',O,A,[(-.016,.083),(-.013,.152),(-.007,.152),(-.006,.147),(.003,.147),
                         (.004,.152),(.012,.152),(.014,.145),(.014,.068),(.027,.063)],60,True)
    for r in [.088,.112,.13,.142,.147,.151]:
        ring('lead',A*.0143,X,r,.00056,52,4)
    for t in np.linspace(0,tau,32,endpoint=False):
        rail('gunmetal',[radial(t)*.143,radial(t+.068)*.151],.0039,5,False)
    for a in np.linspace(0,tau,5,endpoint=False):fastener(A*.026+radial(a)*.052,A,.009)

def knuckle():
    section('Upright  /  carrier')
    rod('lead',X*.184,X*.012,.044,28,.004)
    ring('seal',X*.139,X,.045,.005)
    pad('cast',X*.116,.091,.222,.061,.019,.008,Z,Y)
    for h in [-.115,.119]:
        fastener(X*.118+Y*h,Y*np.sign(h),.012,True)
    section('Floating caliper')
    for mat,width,offset in [('anodized',.068,.014),('cast',.05,.028)]:
        face=plane(A*offset,Z,Y)
        outline=[]
        for r,side in [(.111,1),(.18,-1)]:
            outline.extend([(r*cos(t),r*sin(t))for t in np.linspace(-.49*side,.49*side,12)])
        mould(mat,rounded(outline,.004,1),face,width*.33,.002,concave=True)
    for y in [-.047,.047]:
        fastener(A*.044+Y*y+Z*.136,A,.008)
    path('seal',[X*.125+Y*.065,X*.115+Y*.064+Z*.091,X*.044+Z*.144,
                 -X*.028+Z*.151],.011,.012,8)
    pad('cast',(.019,0,.16),.074,.108,.024,.006,.003)
    for y in [-.024,.024]:
        rod('satin',X*.043+Z*.121+Y*y,X*.069+Z*.121+Y*y,.021,18,.002)

def build():
    asset('wheel')
    tyre()
    lace()
    asset('hub')
    knuckle()
