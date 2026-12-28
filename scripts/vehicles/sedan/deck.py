"""Crowned hood and luggage lid. Underside returns remain visible when open."""
from layout import *
from body import F_START,R_END,waist
from glasshouse import screen

def width(t,front):
    return mix(.741,.774,t) if front else mix(.596,.647,t)

def surface(u,t,front):
    x=width(t,front)*u
    ax=abs(x)
    if front:
        z=mix(-2.45+.047*u*u,-1.245+.115*u*u,t)
        h=belt(z)+.029*(1.-(x/.875)**2)*sin(t*pi)
        h-=.008*t*t
        h=mix(.874-.008*u*u,h,ramp(0,.203,t)*.7+t*.3)
        h+=.016*sin(t*pi)**.48*(1-t)**6
        # Two pressed flutes move outwards as they approach the windshield.
        offset=ax-mix(.394,.621,t)
        h+=.016*(1-ramp(-.023,.042,offset))*ramp(0,.16,t)*(1-ramp(.85,1,t))
        h+=.005*exp(-(offset/.024)**2)*sin(pi*t)
        h-=.004*exp(-((offset-.043)/.021)**2)*sin(pi*t)
    else:
        z=mix(2.446-.034*u*u,1.722-.117*u*u,t)
        h=belt(z)+.014*(1-u*u)
        h-=.002*(1-t)**8
        h+=.004*ramp(0,.28,t)*(1-t)*exp(-((ax-.448)/.03)**2)
    return V((x,h,z))

def rolled_rim(pts,direction):
    offset=Y*.006
    grid('jamb',[pts,[q-offset+direction*.0006 for q in pts],
                 [q-Y*.013-direction*.003 for q in pts]],direction)
    trim('sterling',pts,Y,.0012,.0018,6)
    trim('seal',[q-Y*.006 for q in pts],direction,.0034,.0033,6)

def cover(front):
    near=-Z if front else Z
    asset('hood' if front else 'trunk')
    section('Rolled hood' if front else 'Trunk crown')
    us=sample(-1,1,76);ts=sample(0,1,40)
    skin=[[surface(u,t,front) for u in us]for t in ts]
    grid('sterling',skin,Y,uv=lambda x,y,z:(x*3,z*3))
    grid('jamb',[[p-.013*Y for p in row]for row in skin],-Y)
    rolled_rim(skin[-1],-near)
    if front:rolled_rim(skin[0],near)
    for s in sides:
        rolled_rim([surface(s,t,front)for t in ts],X*s)
    section('Inner stamping  /  hood liner' if front else 'Luggage lid  /  felt liner')
    for j in [1,-1]:
        trim('jamb',[surface(j*.846,t,front)-.021*Y for t in sample(.044,.95,31)],Y,.017,.027,8)
        trim('jamb',[surface(.43*cos(t*pi)+.389,t,front)-.021*Y for t in sample(.06,.93,29)]
             if j==1 else [surface(-.43*cos(t*pi)-.389,t,front)-.021*Y for t in sample(.06,.93,29)],-Y,.012,.015,7)
        for t in sample(.146,.863,6):
            fastener(surface(j*.908,t,front)-Y*.028,-Y,.0065,True,'frame')
    for t in [.056,.934]:
        trim('jamb',[surface(.825*u,t,front)-Y*.022 for u in us],Y,.013,.028,8)
    def liner(u,t):
        return surface(.87*(2*u-1)*(1-.073*abs(2*t-1)**12),.112+.755*t,front)-Y*.038
    patch('foam' if front else 'flock',liner,38,22,-Y,lambda x,y,z:(x*4,z*4))
    for u in [0.,1.]:
        for v in [0.,1.]:
            trim('seal',[liner(t,v) if u else liner(v,t)for t in ts],-Y,.006,.007,7)
    for u in [.048,.286,.5,.714,.952]:
        for t in [.073,.935]:
            q=liner(u,t)
            rod('seal',q,q-Y*.006,.011,10,.0012)
    q=surface(0,.049,front)
    # The bonnet striker drops into the opening ahead of the release lever.
    if front:q-=Z*.015
    path('zinc',[q+X*x-Y*y for x,y in [(-.042,.021),(-.032,.072),(.032,.072),(.042,.021)]],.005,.008,8)

def wings(front):
    near=-Z if front else Z
    asset('shell')
    section('Hood rail' if front else 'Rear shoulder')
    for s in sides:
        edge_a=F_START if front else R_END
        edge_b=edge(0 if front else 2)
        def outer(t):
            z=mix(edge_a,edge_b,t)
            return V((s*waist(z),belt(z),z))
        def inner(t):return surface(s,t,front)+X*(s*.004)
        def wing(u,v):
            q=mix(inner(v),outer(v),u)
            q.y+=.008*sin(pi*u)*(.56+.44*sin(pi*v))
            q.z+=(-.034 if front else .041)*sin(pi*u)*(1-v)**4
            return q
        patch('sterling',wing,13,42,Y,lambda x,y,z:(x*3,z*3))
        ts=sample(0,1,38)
        grid('jamb',[[inner(t)+V((s*d,-h,0))*(.082+.918*ramp(.009,.091,t) if front else 1)for t in ts]for d,h in
             [(0,0),(.003,.007),(.006,.034),(.04,.039),(.041,.071)]],-X*s)
        trim('seal',[inner(t)-Y*.023+X*(.014*s)for t in ts[2:-2]],Y,.007,.009,7)
        for t in sample(.089,.9,6):
            fastener(inner(t)-Y*.037+X*(.029*s),Y,.008,True,'zinc')
        # Surround between glass foot, rain gutter and the rear of the deck.
        a=inner(1)
        b=outer(1)
        def seam(u):
            return wing(u,1)
        def join(u):
            return screen(s*mix(.95 if front else .872,1,u),0,front)
        patch('sterling',lambda u,v:mix(seam(u),join(u),v),14,8,Y)
        trim('seal',[seam(u)-Y*.008+(Z*.004*(1-2*u) if front else Z*(.007*u-.006))for u in sample(0,1,15)],Y,.005,.005 if front else .008,6)
    # Leave clearance for each hinge in the scuttle's folded flange.
    uu=sample(-1,1,50)
    if front:uu=sorted(uu+[s*x for s in sides for x in [.869,.879,.945,.95]])
    a=[surface(u,1,front)-near*(.013+.029*ramp(.869,.879,abs(u))*ramp(.95,.945,abs(u)) if front else .011)for u in uu]
    b=[screen(u*(.95 if front else .872),0,front)for u in uu]
    mat='acetal' if front else 'sterling'
    grid(mat,[a,[mix(p,q,.5)-.005*Y for p,q in zip(a,b)],b],Y)
    trim('seal',[q-Y*.002 for q in a],Y,.003,.005,6)
    if front:
        section('Scuttle  /  drains and wipers')
        for x in [i*.019 for i in range(-33,34)if abs(i)<6 or 14<abs(i)<29]:
            a=surface(x/.774,1,True)
            b=screen(x/.813,0,True)
            rail('socket',[mix(a,b,t)+Y*.0004 for t in [.42,.85]],.005,6)
        for u in [-.665,.172]:
            # The rubber follows the bend of the windshield. The two steel
            # yokes sit above it with their feet on the blade backing.
            def blade(t,h=0):
                a=mix(u-.121,u+.634,t)
                b=.067+.027*t-.018*sin(t*pi)+(.017 if u>0 else 0.)
                p=screen(a,b,True)
                normal=(screen(a,b+.001,True)-p).cross(screen(a+.001,b,True)-p).normalized()
                return p+normal*h
            section('Wiper  /  blade and articulated yokes')
            trim('seal',[blade(t,.0043) for t in sample(0,1,28)],Y-Z,.004,.0045,7)
            trim('acetal',[blade(t,.0091)for t in sample(0,1,28)],Y-Z,.003,.0065,7)
            for q in [.26,.74]:
                for side in sides:
                    path('acetal',[blade(q,.019),blade(q+side*.149,.017),
                                   blade(q+side*.183,.009)],.003,.013,6)
                path('anodized',[blade(.5,.026),blade(q,.024),blade(q,.016)],.0045,.015,7)
            section('Wiper  /  sprung link and spindle')
            a=screen(u,0,True)-Z*.016+Y*.005
            b=a+Y*.022+Z*.013
            rod('seal',a-Y*.016,b,.0088,16,.0018)
            rod('bay',b-Y*.005,b+Y*.008,.0105,16,.002)
            def arm(t):
                return mix(b,blade(.5,.029),t)+Y*(.008*sin(pi*t))-Z*(.007*sin(pi*t))
            trim('acetal',[arm(t)for t in sample(0,1,10)],Y,.0055,.008,8)
            trim('bay',[arm(t)for t in sample(0,.245,5)],Y,.007,.01,8)
            pad('acetal',blade(.5,.027),.044,.016,.017,.004,.002)
            rod('gunmetal',blade(.5,.027)-Z*.01,blade(.5,.027)+Z*.01,.005,10,.001)
        section('Scuttle')

def build():
    for front in [True,False]:
        cover(front)
        wings(front)
