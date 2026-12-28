"""Regent LX · Metric hard points. X right, Y up, Z towards the rear.
One shell for the rolling chassis, cutaway, studio and gameplay exports.
"""
from tools import *
from functools import lru_cache

FRONT,REAR=-1.582,1.411
AXLES=FRONT,REAR
HALF_TRACK=.806
RADIUS=.371
WIDTH=.228
RIDE=.626
SILL=.307
SEAM=.0028
# The deck skin, gooseneck, bearing and exported pivot share one axis.
HOOD_PIN=V((0,1.055,-1.104))
LID_PIN=V((0,1.072,1.507))
LID_ARM=.376
DOOR=("front-left","front-right","rear-left","rear-right")

def door(i,s):
    return DOOR[i*2+int(s>0)]

STATIONS=(.569,.827)
# Station at the glass waist shared by the centre pillar, front door
# closure, belt reel, rear hinges and both halves of the window frame.
B_POST=.194

def door_pin(i,s):
    return V((s*(.936 if i==0 else .93),.777,-.994 if i==0 else B_POST+.091))

# Group, pivot in the design frame, opening axis, travel, duration, cutaway.
# Doors include a separate upper sash which follows the same joint.
def panel_specs():
    rows=[('shell',O,Y,0,0,False),('interior',O,Y,0,0,False),
          ('roof',O,Y,0,0,True),('hood',HOOD_PIN,X,57,.93,True),
          ('trunk',LID_PIN,X,-76,.84,True)]
    for i in range(2):
        for s in sides:
            rows.append((door(i,s),door_pin(i,s),Y,s*(65 if i==0 else 63),.68,False))
    return rows

def sample(a,b,n):
    return [a+(b-a)*i/n for i in range(n+1)]

# The mould lines for the flanks, light buckets and fender returns are
# evaluated from the same set of splines. Do not approximate them separately.
@lru_cache(4096)
def belt(z):
    return knots([(-2.476,.83),(-2.286,.911),(-2.137,.953),(-1.955,.995),(-1.64,1.046),
        (-1.26,1.076),(-.905,1.085),(-.1,1.086),(.654,1.089),(1.17,1.094),
        (1.54,1.099),(1.853,1.101),(2.204,1.082),(2.39,1.032),(2.448,1.012)],z)

def beam(z):
    return knots([(-2.395,.859),(-2.21,.913),(-2.045,.936),(-1.565,.951),(-1.148,.954),
                  (-.48,.958),(.742,.96),(1.514,.956),(2.029,.945),(2.294,.919),(2.471,.86)],z)

def shut(c,y):
    if c==0:
        return knots([(.282,-1.005),(.361,-1.017),(.639,-1.028),(.804,-1.033),(1.,-1.06),(1.09,-1.074)],y)
    if c==1:
        return B_POST+knots([(.28,.016),(.43,.03),(.62,.044),(.95,.02),(1.09,0.)],y)
    return knots([(.28,.916),(.365,.94),(.508,.955),(.69,1.008),(.782,1.075),(.94,1.156),(1.094,1.165)],y)

def edge(c):return shut(c,1.088)
def nearest(z):return FRONT if z<0 else REAR

# Tension lines across the flanks. A shoulder which rolls into the belt,
# a slight waist below the rub strip, and a tight lip around each arch.
def skin(z,y):
    w=beam(z)
    h=belt(z)
    v=h-y
    x=w-knots([(0,.086),(.004,.07),(.012,.05),(.027,.033),(.057,.019),
               (.086,.0085),(.134,.002),(.207,-.003),(.286,-.0048),(.382,.0009),(.445,-.0009),(.606,.002),
               (.652,.003),(.732,.016),(.814,.043),(.89,.074)],v)
    x-=.0055*ramp(.303,.346,y)*(1-ramp(.372,.403,y))
    r=hypot((z-nearest(z))/(.418 if z<0 else .407),max(y-.366,0.)/(.433 if z<0 else .415))
    return x+.0165*exp(-((r-1.036)/.108)**2)-.0028*exp(-((r-.978)/.021)**2)

def point(s,z,y,d=0):
    return V((s*(skin(z,y)+d),y,z))

def longitudinal(a,b,n):
    return np.array(sample(a,b,n))

def plane_at(s,z,y,d=0):
    return lambda u,v,h: point(s,z+u,y+v,d+h)

def oval(finish,c,u,v,a,b,depth,r=.001,n=28):
    outline=[(a*cos(t),b*sin(t))for t in np.linspace(0,tau,n,endpoint=False)]
    mould(finish,outline,plane(c,u,v),depth,r)

def curve(pts,n=12):
    """Bezier in the authored space. Include both endpoints."""
    def f(t):
        p=list(map(V,pts))
        while len(p)>1:p=[mix(a,b,t)for a,b in zip(p,p[1:])]
        return p[0]
    return [f(t)for t in sample(0.,1.,n)]

def edges(p,r=.006,steps=5):
    v=rounded(p,r,steps)
    return [V(p[0])]+v[steps+1:-steps-1]+[V(p[-1])]

def trim(finish,pts,normal,h=.005,w=.009,n=4,loop=False):
    """Sweep an oval bead along panel seams and gasket lips."""
    p=list(map(V,pts))
    if loop and (p[0]-p[-1]).length<1e-6:p.pop()
    rows=[]
    for i,q in enumerate(p):
        a=p[i-1] if i or loop else q
        b=p[(i+1)%len(p)] if i+1<len(p) or loop else q
        t=((q-a).normalized()+(b-q).normalized()).normalized()
        d=V(normal(q) if callable(normal) else normal)
        up=t.cross(d).normalized()
        right=up.cross(t)
        rows.append([q+right*(h*cos(a))+up*(w*sin(a)) for a in np.linspace(0,tau,n+1)])
    grid(finish,rows+rows[:int(loop)],close=True,loop=loop)

def joggle(finish,row,inset,drop,out):
    """Two rolled steps and a return on an exposed edge."""
    pts=list(map(V,row))
    grid(finish,[pts,[p+inset*.22+drop*.04 for p in pts],[p+inset*.68+drop*.21 for p in pts],
                 [p+inset+drop for p in pts]],out)

def lid_bays(outer):
    # The parcel shelf and the luggage trim close on the same slotted wells.
    return [(-outer,-LID_ARM-.031),(-LID_ARM+.031,LID_ARM-.031),(LID_ARM+.031,outer)]

def deck_pin(q,direction):
    """Fixed clevis, captive spindle and the two retainer heads."""
    rod('zinc',q-X*.027,q+X*.027,.004,18,.0007)
    for s in sides:
        p=q+X*(s*.019)
        pad('frame',p-direction*.019,.058,.021,.006,.009,.0013,direction,Y,5)
        rod('anodized',p-X*.004,p+X*.004,.0105,18,.0012)
        fastener(p+X*(s*.004),X*s,.0055,True,'zinc')

def deck_bearing(q):
    # A true bore leaves 0.6 mm radial clearance around the fixed pin.
    lathe('satin',q,X,[(-.013,.0046),(-.013,.008),(-.011,.010),(.011,.010),
                        (.013,.008),(.013,.0046),(-.013,.0046)],24)

def fair_profile(points,start,end):
    """Clamped cubic spline for specular sweep lines. Return position and
    tangent, matching both slopes and curvature at the shape stations."""
    pts=np.array(points,dtype=float)
    steps=np.diff(pts[:,0])
    slope=np.diff(pts[:,1:],axis=0)/steps[:,None]
    a=np.eye(len(pts))
    b=np.empty_like(pts[:,1:])
    b[0],b[-1]=start,end
    for j in range(1,len(pts)-1):
        left,right=steps[j-1:j+1]
        a[j,j-1:j+2]=[right,2*(left+right),left]
        b[j]=3*(right*slope[j-1]+left*slope[j])
    v=np.linalg.solve(a,b)
    @lru_cache(1024)
    def value(x):
        k=max(0,min(len(pts)-2,np.searchsorted(pts[:,0],x)-1))
        t=clamp((x-pts[k,0])/steps[k])
        delta=slope[k]
        q=delta*(3-2*t)*t+(1-t)**2*v[k]-t*(1-t)*v[k+1]
        tangent=6*t*(1-t)*delta+(1-4*t+3*t*t)*v[k]+(3*t*t-2*t)*v[k+1]
        return tuple(pts[k,1:]+q*(t*steps[k])),tuple(tangent)
    return value
