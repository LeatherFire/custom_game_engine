"""Period analogue instrument binnacle, column shifter, climate control and radio."""
from layout import *
from surfaces import Artwork,letters

U=X
VUP=V((0,.984,-.178)).normalized()
FACE=U.cross(VUP)
WORDS=['1','2','3','4','5','6','SEEK','TUNE','ON','OFF','RES','SET','COAST','AM','FM','H','M','RND','OFF','VOL','AC','AUTO','PUSH','LX']
letters.update({
    'W': [[(0,9),(1.33,9),(1.77,3.2),(2.52,6.8),(3.48,6.8),(4.23,3.2),(4.67,9),(6,9),(5.42,0),(4.01,0),(3,4.14),(1.99,0),(.58,0)]],
    '+': [[(.8,3.8),(.8,5.2),(2.3,5.2),(2.3,6.7),(3.7,6.7),(3.7,5.2),(5.2,5.2),
           (5.2,3.8),(3.7,3.8),(3.7,2.3),(2.3,2.3),(2.3,3.8)]]
})
def art(key):
    # Instrument units are metres in the plane of the dial. Type and
    # needles remain crisp when the photographer moves inside the car.
    chalk=(236,233,224)
    if key=='gauges':
        a=Artwork(1536,576,-.176,.176,-.066,.066,(25,25,26))
        def line(c,t,r,l,width,color):
            u=V((cos(t),sin(t)))
            z=V((-sin(t),cos(t)))
            a.poly([tuple(V(c)+u*d+z*k)for d,k in [(r,-width),(r,width),(r-l,width),(r-l,-width)]],color)
        def digit(value,x,y,w,h,ink=chalk):
            a.text(value,x-w/2,y-h/2,w,h,ink,slant=0,spacing=1.56)
        for i in range(61):
            t=pi*(1.143-1.286*i/60)
            line((0,.001),t,.057,.006 if not i%5 else .003,.00059 if not i%5 else .00033,chalk)
            if not i%10:
                s=str(i*2)
                digit(s,.043*cos(t),.001+.043*sin(t),.0055*len(s),.007)
        for s in sides:
            x=.112*s
            for d in [-1,1]:
                for j in range(9):
                    t=pi*(.416+.312*(j/8)+(.54 if d<0 else -.527))
                    line((x,.0),t,.036,.006 if not j%4 else .003,.00062,
                         (255,67,33) if j in (7,8) and d>0 else chalk)
            digit('E' if s<0 else 'C',x-.031,-.018,.004,.006)
            digit('F' if s<0 else 'H',x+.03,.021,.004,.006)
            digit('FUEL' if s<0 else 'TEMP',x,-.022,.021,.005)
        a.poly([(-.024,.013),(.024,.013),(.024,.021),(-.024,.021)],(10,11,10))
        digit('000002',0,.017,.037,.0057)
        digit('MPH',0,-.016,.014,.0048,(187,184,180))
        digit('P R N D 2 1',0,-.034,.065,.007)
        return {'base':a.done()}
    a=Artwork(512,1024,0,1,0,len(WORDS),(31,31,33))
    for i,w in enumerate(WORDS):
        a.text(w,.081,i+.132,.838,.735,chalk,slant=0,spacing=2)
    return {'base':a.done()}

def label(c,word,width=.018,height=.005,t=X,up=VUP):
    i=WORDS.index(word)
    v0=1.-(i+1)/len(WORDS);v1=1.-i/len(WORDS)
    grid('front',[[c+t*x+up*y for x in [-width*.5,width*.5]] for y in [-height*.5,height*.5]],
        t.cross(up),uv=[[(0.,v1),(1.,v1)],[(0.,v0),(1.,v0)]])

def plane_point(x,y,d=0):
    return V((x,y,-.775-.181*(y-.9)))+FACE*d

def dashpad(mat,x,y,d,w,h,t,r=.009,b=.002):
    pad(mat,plane_point(x,y,d),w,h,t,r,b,X,VUP,5)

# The printed scale, the mesh pivots and the gameplay calibration share
# one set of hard points. Positive speed sweeps clockwise, in mph.
WHEEL_CENTER=V((-.392,.888,-.541))
WHEEL_AXIS=V((0,.374,.927)).normalized()
DIAL=plane_point(-.391,.944,.043)
SPEED_CENTER=DIAL+VUP*.001
FULL_MPH=120.
AGAINST_STOP=-1.286*pi
RIGHT_LOCK=-3*pi
MARKER=DIAL-VUP*.04+FACE*.0017
PITCH=.065*2*(6+1.56)/(11*(6+1.56)-1.56)
def marker(gear):return MARKER+X*((gear-.5)*PITCH)

def instrument_slots():
    return {'steering':(WHEEL_CENTER,WHEEL_AXIS,RIGHT_LOCK),
            'speed':(SPEED_CENTER,FACE,AGAINST_STOP)}

def gauge(c,r,angle,len_factor=.799,movable=False):
    ring('lead',c,FACE,r,.0019,42,6)
    ring('seal',c+FACE*.0015,FACE,r+.003,.0035,42,6)
    a=X*cos(angle)+VUP*sin(angle)
    b=VUP*cos(angle)-X*sin(angle)
    outline=[(-.009,-.0027),(r*len_factor,-.00081),(r*len_factor,.00081),(-.009,.0027)]
    if movable:
        asset('speed');section('Speedometer  /  pivot & hand')
    mould('needle',outline,plane(c+FACE*.004,a,b),.002)
    rod('acetal',c+FACE*.0003,c+FACE*.011,.0071,18,.0014)
    ring('gunmetal',c+FACE*.011,FACE,.0048,.0006,16,5)

def cluster():
    section('Cluster  /  gauges and odometer')
    x=-.391
    y=.944
    dashpad('matt',x,y,.001,.407,.173,.056,.036,.009)
    dashpad('acetal',x,y,.025,.396,.166,.021,.037,.004)
    dashpad('seal',x,y,.032,.381,.149,.019,.034,.004)
    p=DIAL
    grid('gauges',[[p+X*i+VUP*j for i in [-.176,.176]]for j in [-.066,.066]],
         FACE,uv=[[(0.,1.),(1.,1.)],[(0.,0.),(1.,0.)]])
    gauge(SPEED_CENTER,.06,1.143*pi,.889,True)
    asset('selector');section('Selector  /  indicator strip')
    pad('needle',marker(1),.009,.002,.0009,.0004,.00012,X,VUP)
    asset('interior');section('Cluster  /  fuel and coolant')
    for s in sides:
        q=p+X*(s*.112)
        gauge(q,.04,pi*(.227 if s<0 else .46))
        for i in [-1,1]:
            rod('lead',q+X*.048*i,q+X*.048*i+FACE*.013,.0024,8)
    # The binnacle has a projecting visor above the dials.
    outline=[(-.215,-.066),(-.21,.041),(-.184,.069),(-.116,.084),(.113,.084),
             (.189,.068),(.207,.041),(.212,-.056)]
    trim('dash',[p+X*v.x+VUP*v.y+FACE*.013 for v in edges(outline,.026,6)],FACE,.021,.008,8)

def diffuser(x,y,w=.078):
    section('Louver  /  fascia')
    dashpad('acetal',x,y,.018,w+.016,.139,.024,.017,.003)
    dashpad('socket',x,y,.024,w,.125,.023,.011,.003)
    for t in sample(-.36,.36,4):
        dashpad('bay',x+w*t,y,.037,.0025,.117,.005,.001,.0004)
    for h in sample(-.049,.049,7):
        dashpad('cold',x,y+h,.042,w*.94,.0034,.012,.0015,.00064)
    dashpad('acetal',x,y+.003,.051,.022,.012,.01,.004,.002)
    dashpad('lead',x,y+.003,.056,.019,.0028,.003,.001,.0006)

def button(x,y,w,h,word,ft=.006):
    dashpad('socket',x,y,.045,w+.002,h+.002,.012,.006,.001)
    dashpad('bay',x,y,.052,w,h,.012,.004,.001)
    label(plane_point(x,y,.0583),word,min(w*.775,.005*len(word)+.001),ft)

def radio():
    section('AM FM and cassette')
    x=.035
    y=.925
    dashpad('bay',x,y,.016,.297,.155,.044,.012,.004)
    dashpad('seal',x,y,.026,.286,.144,.029,.009,.003)
    dashpad('acetal',x,y,.031,.28,.139,.021,.007,.003)
    for k in range(6):button(x+(k-2.5)*.0445,y-.046,.04,.024,str(1+k),.009)
    for j in [-1,1]:
        cx=x+j*.089
        button(cx,y-.011,.086,.025,'SEEK' if j<0 else 'TUNE',.007)
        for k in [-1,1]:
            c=plane_point(cx+.032*k,y-.011,.0586)
            cap('dial',[c+X*k*a+VUP*b for a,b in [(-.003,-.004),(.003,0),(-.003,.004)]],FACE)
    dashpad('socket',x,y-.01,.043,.079,.025,.014,.004,.002)
    dashpad('cold',x,y-.007,.047,.068,.012,.009,.003,.002)
    dashpad('socket',x-.008,y+.034,.043,.148,.046,.012,.006,.002)
    dashpad('bay',x-.008,y+.035,.048,.135,.034,.011,.004,.002)
    dashpad('socket',x-.008,y+.031,.052,.129,.011,.012,.002,.001)
    for j,name in enumerate(['AM','FM','H','M']):
        button(x+.091+(j%2)*.029,y+.024+(j//2)*.025,.024,.022,name,.005)
    p=plane_point(x-.11,y+.035,.04)
    rod('acetal',p,p+FACE*.028,.018,20,.004)
    ring('lead',p+FACE*.027,FACE,.016,.0016,18,6)
    label(p+FACE*.0285,'VOL',.018,.006)

def climate():
    section('Climate  /  temperature, fan and blend door')
    x=.018
    dashpad('denim',x,.68,.003,.391,.134,.044,.04,.009)
    dashpad('matt',x,.683,.022,.307,.107,.023,.021,.004)
    for k in range(3):
        c=plane_point(x+(k-1)*.094,.678,.031)
        rod('seal',c,c+FACE*.009,.032,24,.002)
        rod('bay',c,c+FACE*.02,.022,24,.003)
        t=[1.43,1.15,.904][k]
        a=X*cos(t)+VUP*sin(t)
        b=VUP*cos(t)-X*sin(t)
        pad('acetal',c+FACE*.024,.049,.018,.018,.006,.003,a,b,4)
        pad('dial',c+FACE*.0335+a*.016,.008,.003,.001,.001,.0002,a,b)
        if k==1:
            for j,finish in enumerate(['brake','blue']):
                trim(finish,[c+FACE*.009+(X*cos(t)+VUP*sin(t))*.034
                    for t in sample(-.59+2.161*j,1.57+2.161*j,17)],FACE,.0021,.0025,5)
        else:
            for j,t in enumerate(sample(.35,2.807,5)):
                p=c+FACE*.006+.039*(X*cos(t)+VUP*sin(t))
                if k==0:rod('dial',p,p+FACE*.0014,.002,6)
                else:
                    rail('dial',[p+X*u+VUP*v for u,v in [(-.004,.003),(-.003,-.003),(.002,-.003),(.004,.001)]],.00068,5,False)
            if k==0:label(c-X*.042+FACE*.005,'OFF',.014,.005)
    dashpad('acetal',x-.175,.687,.028,.035,.057,.031,.007,.003)
    label(plane_point(x-.175,.687,.044),'AC',.015,.007)

def wheel():
    section('Column, turn signal and range selector')
    center=WHEEL_CENTER
    n=WHEEL_AXIS
    up=n.cross(X)
    back=center-n*.236
    lathe('acetal',back,n,[(-.047,.082),(.108,.067),(.123,.061),(.145,.058),
         (.151,.048),(.176,.047),(.182,.058),(.188,.06)],28,True)
    lever=V((-.169,1.028,-.646))
    p=back+n*.145
    path('bay',[p,p+X*.068,p+X*.127+up*.076,lever],.009,.036,12)
    stem=(X+.835*up).normalized()
    rod('matt',lever-stem*.05,lever+stem*.014,.02,18,.005)
    ring('satin',lever+stem*.011,stem,.019,.0015,19,6)
    rod('acetal',p-X*.022,p-X*.202,.011,12)
    rod('bay',p-X*.139,p-X*.218,.021,16,.004)
    for i in range(5):
        ring('matt',p-X*(.172+i*.007),X,.021,.0015,16,5)
    asset('steering')
    section('Wheel  /  stitched rim')
    def radial(a):return X*cos(a)+up*sin(a)
    # Oval cross-section, padded thumb rests, welt along the inner arc.
    rows=[]
    for t in sample(0,tau,100):
        a=radial(t)
        b=.0172+.004*exp(-((sin(t)-.17)/.102)**2)
        rows.append([center+a*(.183+b*cos(k))+n*(.0187*sin(k))for k in sample(0,tau,16)])
    # One wrap around the padded cross-section, ten along the wheel.
    tex=np.stack(np.meshgrid(np.linspace(0,1,17),np.linspace(0,10,len(rows))),axis=-1)
    grid('nappa',rows,close=True,loop=True,reverse=True,uv=tex)
    for i in sides:
        trim('matt',[center+radial(t)*.167+n*.007*i for t in sample(0,tau,112)],
             n,.0011,.0015,5,True)
    # Cross stitches pass over the inside of the rim and tuck into the welt.
    for t in np.linspace(0,tau,162,endpoint=False):
        if -.53<sin(t)<.13:continue
        thread=[]
        for j in [-1,0,1]:
            a=t+.011*j
            k=.0172+.004*exp(-((sin(a)-.17)/.102)**2)
            thread.append(center+radial(a)*(.18245-k*(1-.063*j*j))+n*(j*.0076))
        trim('welt',thread,n,.00049,.00056,5)
    section('Wheel  /  horn pad and cruise controls')
    rod('lead',center-n*.0477,center-n*.041,.048,32,.0007)
    base=plane(center-n*.046,X,up)
    line=[(-.131,-.102),(-.172,-.041),(-.183,.017),(-.117,.007),(-.081,.054),
          (.082,.054),(.121,.004),(.182,.017),(.172,-.045),(.13,-.102)]
    mould('matt',rounded(line,.026,4),base,.053,.007,n,concave=True)
    outline=[(-.098,-.093),(.097,-.093),(.092,.011),(.069,.056),(.041,.064),(-.039,.064),
              (-.074,.055),(-.093,.014)]
    for mat,d,k,h in [('bay',.01,1.02,.027),('dash',.021,.986,.034)]:
        mould(mat,rounded([(x*k,y*k)for x,y in outline],.031,6),plane(center+n*(d-h),X,up),h,.009,n)
    trim('matt',[center+X*d-up*.062+n*.021 for d in [-.067,.067]],n,.001,.0011,5)
    for j,words in [(-1,['ON','OFF']),(1,['RES','SET','COAST'])]:
        c=center+j*X*.117-up*.043+n*.009
        pad('bay',c,.044,.078,.017,.017,.004,X,up,5)
        for k,w in enumerate(words):
            pitch=.064/len(words)
            q=c+up*(pitch*(len(words)*.5-k-.5))+n*.009
            pad('acetal',q,.034,pitch-.003,.009,.006,.002,X,up,4)
            label(q+n*.0048,w,min(.028,len(w)*.0055),.0057,X,up)
    c=center+up*.011+n*.021
    for j in sides:
        for k in range(3):
            a=c+up*(k*.003-.003)
            trim('chrome',[a+X*j*u for u in [.007,.021+.006*k]],n,.00094,.0012,6)
    rod('chrome',c,c+n*.004,.008,20,.001)
    ring('lead',c+n*.004,n,.005,.00087,18,5)

def lower():
    section('Lower dash  /  glove box & kick panels')
    dashpad('vinyl',0,.725,-.122,1.42,.222,.255,.058,.016)
    dashpad('vinyl',0,.8,-.024,1.45,.096,.102,.032,.012)
    dashpad('denim',.457,.684,-.002,.462,.138,.04,.03,.008)
    dashpad('vinyl',.457,.682,.015,.449,.124,.022,.029,.005)
    dashpad('denim',.45,.704,.026,.118,.038,.012,.012,.003)
    dashpad('carpet',.45,.704,.029,.108,.029,.012,.009,.002)
    dashpad('piping',.45,.716,.032,.108,.02,.015,.004,.002)
    p=plane_point(.45,.718,.041)
    rod('satin',p,p+FACE*.004,.007,14,.001)
    rail('bay',[p+FACE*.0041+X*i for i in [-.004,.004]],.00086,5)
    dashpad('vinyl',-.425,.703,-.029,.422,.159,.078,.036,.011)
    dashpad('vinyl',.019,.685,-.035,.43,.198,.093,.066,.016)
    section('Parking brake, brake pedal and accelerator')
    for x,y,z,w,h in [(-.274,.513,-.883,.054,.133),(-.398,.519,-.847,.111,.078),(-.662,.501,-.936,.046,.055)]:
        p=V((x,y,z))
        path('anodized',[(x,.669,-1.011),(x,.581,z-.021),p],.014,.023,7)
        pad('seal',p,w,h,.026,.012,.003,X,VUP)
        for k in range(round(w/.007)):
            pad('cold',p+FACE*.014+X*(k*.0066-w*.418),.0024,h-.014,.002,.001,.0004,X,VUP)
    for s in sides:
        pad('vinyl',(s*.709,.544,-1.057),.103,.347,.117,.047,.015,Z,Y,5)

def build():
    asset('interior')
    section('Soft pad  /  defrost vents')
    profile=[(-1.182,1.028),(-1.065,1.057),(-.963,1.064),(-.876,1.062),
         (-.811,1.056),(-.772,1.043),(-.756,1.031),(-.745,1.018),
         (-.741,1.012),(-.749,1.004),(-.765,.995),(-.802,.993)]
    def pad_point(x,y,z):
        r=abs(x)/.8
        arch=.024*exp(-((x+.395)/.213)**4)
        # The upper dash wraps down under the outer hinge pockets.
        relief=.036*ramp(.648,.692,abs(x))*ramp(-1.029,-1.105,z)
        return V((x,y+arch-.018*r*r-.038*r**16-relief,z-.048*r**9))
    xx=sample(-.772,.772,76)
    grid('dash',[[pad_point(x,y,z)for x in xx]for z,y in profile],Y+Z,uv=lambda x,y,z:(x*4,z*4))
    # Domed dash end caps exposed when either front door is open.
    for s in sides:
        edge=[pad_point(s*.772,y,z) for z,y in profile]
        grid('dash',[edge,[q-X*(s*.009)-Y*.008 for q in edge],
            [V((s*.751,.973,q.z)) for q in edge]],s*X)
        pad('dash',(s*.75,.922,-.921),.285,.174,.027,.05,.007,Z,Y,6)
    for s in sides:
        for k in range(4):
            z=-1.072+k*.013
            trim('bay',[pad_point(s*x,1.058+.0007*k,z)for x in sample(.056,.648,28)],Y,.0028,.004,6)
    dashpad('dash',0,.928,-.107,1.506,.179,.253,.052,.011)
    dashpad('bay',.459,.922,.023,.369,.148,.022,.026,.005)
    dashpad('dash',.459,.923,.031,.36,.139,.019,.022,.004)
    for x in [-.622,-.161,.229,.706]:
        diffuser(x,.921,.071 if x<-.6 or x>.56 else .077)
    section('Exterior light switch')
    dashpad('bay',-.709,.924,.024,.071,.116,.029,.009,.003)
    c=plane_point(-.709,.907,.043)
    rod('acetal',c,c+FACE*.024,.023,18,.004)
    trim('lead',[c+FACE*.024+VUP*t+X*(t*.69)for t in [-.017,.017]],FACE,.002,.004,5)
    dashpad('acetal',-.709,.957,.047,.038,.018,.016,.003,.001)
    for j in range(4):
        a=VUP*cos(j-.988)+X*sin(j-.988)
        q=c+a*.031
        ring('frost',q,FACE,.0027,.00057,9,4)
    section('Burl walnut ribbon')
    dashpad('seal',0,.824,.016,1.525,.048,.072,.02,.007)
    # Continuous UVs across both doors and the radio bezel.
    def surface(x,t):
        return plane_point(x,.825+.02*sin(t),.051+.006*cos(t)-.021*(x/.767)**16)
    grid('burr',[[surface(x,t)for x in sample(-.751,.751,46)]for t in sample(-pi*.5,pi*.5,13)],
         FACE,uv=lambda x,y,z:(x*.91,(y-.805)*8.6))
    for t in [-1,1]:
        trim('satin',[surface(x,t*1.51)for x in sample(-.752,.752,46)],FACE,.0018,.0019,6)
    cluster()
    lower()
    climate()
    radio()
    wheel()
