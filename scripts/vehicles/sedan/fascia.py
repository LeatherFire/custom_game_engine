"""Bumper sweeps, lamp optics, badges and trim."""
from layout import *
from deck import surface
from body import F_START,R_END,waist,lip_z,split_height

def wing(a,p):
    """Finned medallion. All three emblems share the same design."""
    a=V(a)
    u=Y.cross(a)
    for s in sides:
        for i in range(3):
            b=-.012+.009*i
            w=.065+.022*i
            p0=[(.018,b),(.78*w,b),(w,b+.007),(.019,b+.007)]
            mould('chrome',rounded(p0,.0014,2),plane(p+a*.002,u*s,Y,a),.0047,.0012,a)
    for r,d,finish in [(.026,.005,'smoke'),(.0238,.009,'bright'),(.02,.010,'satin'),(.018,.011,'lead'),
                     (.015,.013,'chrome'),(.012,.014,'satin'),(.009,.0145,'bright')]:
        rod(finish,p+a*(d-.003),p+a*d,r,28,.0008)

def plate(front):
    a=-Z if front else Z
    u=Y.cross(a)
    point=V((0,.43,-2.544) if front else(0,.68,2.391))
    section('Stamped number plate')
    pad('seal',point-a*.012,.39,.19,.025,.013,.003,u)
    pad('chrome',point,.38,.181,.01,.012,.003,u)
    pad('milky',point+a*.005,.363,.174,.003,.009,.001,u)
    grid('plate',[[point+u*(t*.36)+Y*(h*.169)+a*.008 for t in [-.5,.5]]for h in [-.5,.5]],a,
         uv=[[(0,1),(1,1)],[(0,0),(1,0)]])
    for side in sides:
        for j in sides:
            q=point+u*(.117*side)+Y*(.068*j)+a*.008
            rod('zinc',q,q+a*.0024,.0051,14,.001)
            path('anodized',[q+a*.0025-u*.0026,q+a*.0025+u*.0026],.00065,.0012,5)

covers={
    True:fair_profile([(0,0,-2.535),(.34,.408,-2.519),(.56,.665,-2.478),(.68,.802,-2.437),
          (.764,.89,-2.373),(.844,.936,-2.287),(.924,.951,-2.158),(1.,.963,-2.023)],(1.21,0),(.11,1.76)),
    False:fair_profile([(0,0,2.535),(.352,.43,2.523),(.582,.708,2.491),(.722,.851,2.444),
          (.809,.912,2.381),(.886,.954,2.268),(.947,.971,2.114),(1.,.981,1.851)],(1.21,0),(.18,-5.28)),
}

def bumper_point(u,y,front,dist=0.):
    """Keep the waistline equidistant around the radius of each corner."""
    (x,z),(dx,dz)=covers[front](abs(u))
    k=dist/hypot(dx,dz)
    return V(((-1 if u<0 else 1)*(x+k*abs(dz)),y,z+(-1 if front else 1)*k*dx*ramp(.991,.813,abs(u))))

def bumper(front):
    asset('shell')
    section('Impact cover   /   '+('front'if front else 'rear'))
    d=-Z if front else Z
    profile=[(.233,-.105),(.241,-.061),(.252,-.034),(.264,-.022),
             (.27,-.016),(.28,-.015),(.298,-.014),(.321,-.011),(.326,-.01),
             (.333,-.009),(.34,-.006),(.352,-.004),(.418,.001),(.497,.0),
             (.507,-.001),(.511,-.005),(.515,-.005),(.519,-.001),
             (.552,0),(.577,-.004),(.597,-.012),(.612,-.023),(.623,-.041),
             (.626,-.058),(.63,-.127)] if front else [
             (.218,-.143),(.226,-.104),(.239,-.078),(.263,-.059),(.301,-.037),
             (.369,-.012),(.394,-.006),(.448,0),(.452,-.001),(.455,-.005),
             (.459,-.005),(.464,0),(.483,0),(.498,-.003),(.512,-.012),(.526,-.028),
             (.536,-.056),(.54,-.081),(.541,-.111)]
    def at(t,y,depth):
        u=abs(t)
        offset=depth
        h=y
        if front:
            # Chrome trim passes in front of this shallow depression.
            h-=.04*ramp(.54,.633,y)*ramp(.386,.262,u)
            h+=.018*ramp(.535,.99,u)
            depth-=.012*ramp(.486,.238,y)*ramp(.45,.812,u)*ramp(1.023,.817,u)
        else:
            h+=.022*ramp(.65,.788,u)*ramp(.407,.536,y)
            h+=(.062-.033*ramp(.843,.995,u))*ramp(.442,.224,y)
        # Carry a single cover surface to the wheel opening. The former
        # short extension lay across a second full-height wing, which broke
        # the highlight and left a triangular opening below the tyre well.
        tip=bumper_point(t,h,front,depth)
        if u<.714:return tip
        sign=1 if t>0 else -1
        edge=lip_z(front,h)
        fend=FRONT-.441 if front else REAR+.440
        tip.z+=(edge-fend)*ramp(.817,1,u)
        # Don't let a return vertex protrude through the top or side.
        # The last 20 mm turns inward under the shadow line at the split.
        if front:
            inset=knots([(.251,-.047),(.259,-.027),(.27,-.014),(.298,-.004),
                (.428,.005),(.514,.005),(.581,.004),(.61,.003),(.632,.0005),(.641,-.002),(.644,-.011),(.648,-.053)],h)
        else:
            inset=knots([(.244,-.053),(.267,-.022),(.297,-.008),(.41,.003),(.517,.004),
                (.534,.001),(.546,-.002),(.557,-.014),(.565,-.053)],h)
        # Keep both the rubbing bead and the narrow waist depression.
        taper=(.0036*(ramp(.521,.529,h)*ramp(.537,.531,h) if front else
            ramp(.45,.454,h)*ramp(.463,.46,h)))
        # Anchor only the end section to the metal. Projecting every
        # station onto the curved fender used to dent the bumper shoulder.
        # Blend the difference in width and then roll the last 68 mm up
        # to the tyre lip, leaving one continuous reflection on the corner.
        difference=skin(edge,h)+inset-taper-abs(bumper_point(1,h,front,offset).x)
        flare=.013 if front else .016
        tip.x+=sign*((difference-flare)*ramp(.714,1,u)
                    +flare*ramp(.068,0.,abs(edge-tip.z)))
        return tip
    uv=lambda x,y,z:((x+z)*3,y*3)
    # Split the face at the true opening, joining the left/right covers to
    # the re-entrant lip with aligned vertices. No decal across the intake.
    def rim(y):
        return knots([(.27,.479),(.28,.498),(.298,.517),(.321,.529),(.326,.527),(.333,.516)],y)
    def strip(first,last):
        rows=[]
        for y,depth in profile[first:last]:
            u=rim(y) if front else .5
            tt=sample(-1,-u,38)[:-1]+sample(-u,u,44)[:-1]+sample(u,1,38)
            rows.append([at(t,y,depth)for t in tt])
        grid('sterling',rows,d,uv=uv)
        return rows
    if front:
        before,after=strip(0,5),strip(9,None)
        for s in sides:
            wing=[[at(s*u,y,r)for u in sample(rim(y),1.,38)]for y,r in profile[4:10]]
            grid('sterling',wing,d,uv=uv)
        loop=(before[-1][38:83]+[at(rim(y),y,r)for y,r in profile[5:9]]+
              after[0][38:83][::-1]+[at(-rim(y),y,r)for y,r in profile[8:4:-1]])
        planes=[]
        for j,k in [(.0,.0005),(.16,.0043),(.53,.008),(1,.009)]:
            planes.append([V((p.x*(1-.033*j),p.y+(.301-p.y)*(k/.033),p.z+j*.024))for p in loop])
        grid('sterling',[r+r[:1]for r in planes],-Z,close=True)
        row=planes[-1]
        grid('seal',[row+row[:1],[p+Z*.083 for p in row+row[:1]]],-Z,close=True)
        pad('socket',(0,.303,-2.369),1.32,.108,.027,.025,.005)
        for x in sample(-.54,.54,7):
            pad('acetal',(x,.304,-2.418+.09*x*x),.013,.094,.077,.005,.002)
        for y in [.288,.306,.324]:
            trim('anodized',[V((x,y,-2.448+.11*x*x))for x in sample(-.615,.615,42)],d,.006,.0035,6)
        plate(True)
        top=after[-1]
        row=after[6]
        low=before[0]
    else:
        wrap=strip(0,None)
        top,row,low=wrap[-1],wrap[9],wrap[0]
    section('Impact cover  /  valance & wheelhouse')
    trim('smoke',row,Y,.0014,.0031,6)
    trim('seal',top,Y,.0044,.012,7)
    grid('seal',[low,[p-d*(.21*ramp(.872,.685,abs(p.x))*ramp(2.135,2.33,abs(p.z)))-X*(p.x*.073)-Y*.004 for p in low]],-Y)
    for j in [-1,1]:
        edge=[at(j,y,depth)for y,depth in profile]
        # Rounded lip, dark composite liner and a continuous inner return.
        lip=[q-j*X*.003-d*.002 for q in edge]
        grid('sterling',[edge,lip,[p-j*X*.006+d*.003 for p in lip]],-d)
        liner=[p-j*X*.008+d*.006 for p in lip]
        grid('insulator',[liner,[q-j*X*.04+d*.034 for q in liner],
                [q-j*X*.155+d*.075 for q in liner],[q-j*X*.477+d*.061 for q in liner]],-d)
        grid('insulator',[[p-j*X*.006+d*.003 for p in lip],liner],-d)
        # Flat lower splash shield returning to the stamped frame.
        top=split_height(front)
        outer=[p-j*X*.047+d*.036 for p in liner if p.y<top]
        centre=FRONT if front else REAR
        grid('insulator',[outer,[V((j*.506,p.y,centre+d.z*.433)) for p in outer],
             [V((j*.465,p.y,centre+d.z*.303)) for p in outer]],-d)
        for height in [.315,.408,.491]:
            q=min(liner,key=lambda p:abs(p.y-height))
            fastener(q-j*X*.026,-d,.005,True,'frame')

def grille(mesh=False):
    asset('grille' if not mesh else 'honeycomb')
    section('Touring grille  /  vanes' if not mesh else 'Sport grille  /  honeycomb')
    # Slightly underslung trapezoid, closed chrome rolled edge over a black rebate.
    def frame(x,y,h):
        return V((x,y,-2.442-.025*ramp(.858,.587,y)+.148*x*x-h))
    def contour(k):
        return rounded([(-.384+k,.592+k),(.384-k,.592+k),(.438-k,.854-k),(-.438+k,.854-k)],[.042,.042,.034,.034],7)
    # Curve the backing as well, ensuring the vanes never disappear inside a planar cap.
    grid('socket',[[frame(x,y,0)for x in sample(-w,w,32)]for w,y in [(.386,.592),(.442,.854)]],-Z)
    for stripe in [['seal',0,.012,.003,.011],['bright',.003,.027,.019,.026],['smoke',.024,.03,.019,.006]]:
        mat,k,h,d,t=stripe
        loops=[[frame(x,y,dist) for x,y in contour(offset)]for offset,dist in
               [(k,.004),(k,h-.003),(k+.003,h),(k+t-.003,h),(k+t,h-.003),(k+t,.003)]]
        grid(mat,[q+[q[0]]for q in loops],-Z,close=True)
    if mesh:
        rows=[[frame(x,y,.009)for x in sample(-w,w,24)] for y,w in [(.608,.364),(.834,.417)]]
        grid('screen',rows,-Z,uv=lambda x,y,z:(x*6,y*4.6))
    else:
        for y in sample(.625,.822,10):
            w=mix(.367,.416,(y-.61)/.2)
            arc=[frame(x,y,.014) for x in sample(-w,w,20)]
            trim('acetal',arc,-Z,.008,.0046,7)
            trim('smoke',[q-Z*.006+Y*.003 for q in arc],-Z,.002,.0014,6)
        for x in [-.233,-.058,.058,.233]:
            rail('acetal',[frame(x,y,.005)for y in [.611,.815]],.0055,6)
    wing(-Z,frame(0,.708,.03))

def front_lamp(s):
    asset('shell');section('Front  /  dual reflectors')
    # A wraparound lens maps from the inner edge to its return on the wing.
    def surf(u,v,h=0):
        x,z=knots([(0,.399,-2.453),(.29,.57,-2.423),(.54,.738,-2.381),(.62,.784,-2.359),
                   (.724,.869,-2.30),(.817,.91,-2.219),(.929,.929,-2.11),(1,.934,F_START)],u)
        a=pi*.5*ramp(.544,1,u)
        arch=sin(pi*v)*.004+sin(pi*u)*.005+h
        x+=.046*v*(1-ramp(.39,.784,u))-.010*v*ramp(.578,.898,u)
        z+=.022*v*(1-ramp(.584,1,u))+.021*(1-v)*ramp(.66,1,u)-.007*v**8*ramp(.89,1,u)
        y=mix(.633+.015*u,.827+.006*sin(pi*u)-.044*ramp(.908,1.,u)**3,v)
        # Terminate the amber lens at the same curving seam as the steel.
        x=mix(x,skin(F_START,y)-.004,ramp(.933,1,u))
        z=mix(z,F_START-.003,ramp(.93,1,u))
        return V((s*(x+sin(a)*arch),y,z-cos(a)*arch))
    uu=sample(0,.528,27)[:-1]+sample(.528,1,31)
    vv=sample(0,1,13)
    grid('seal',[[surf(u,v,-.042)for u in uu] for v in vv],-Z+s*X)
    for i,(u0,u1)in enumerate([(.008,.233),(.239,.557),(.562,.579),(.584,.989)]):
        mat=['optic','optic','prism','signal'][i]
        w=16 if i!=2 else 5
        # Shaped silver reflector behind each clear panel.
        grid('blinker' if i==3 else 'smoke',[[surf(u,v,-.033)for u in sample(u0,u1,w)] for v in vv],-Z+X*s,
             uv=lambda x,y,z:((x+z)*4,y*4))
        if i<2:
            u=(u0+u1)/2
            q=surf(u,.5,-.008)
            axis=(s*X*mix(.087,.245,i)-Z).normalized()
            # Pressed, asymmetric silver buckets. The heel and crown curve
            # back toward the cover. Each groove has its own edge normals.
            trim_width=.033 if not i else .041
            def cup(t,v):
                # Sweep the outer flutes up the curved cheeks.
                corner=(abs(2*v-1)**4)*(.097 if i else .071)
                return mix(u0,u1,t+corner*(1-2*t))
            n=11 if not i else 14
            cuts=sample(.052,.946,18)
            for k in range(n):
                rows,chart=[],[]
                for v in cuts:
                    band,tex=[],[]
                    for j in [0,.32,.67,1]:
                        t=(k+j)/n
                        radius=((2*t-1)**2+(2*v-1)**2)
                        depth=-.023+trim_width*radius/(1+.59*radius)
                        depth-=.0039*sin(j*pi)*(1.-.36*cos(2*pi*v))
                        band.append(surf(cup(t,v),v,depth))
                        tex.append((t,v))
                    rows.append(band)
                    chart.append(tex)
                grid('reflector',rows,-Z+X*s*.16,uv=chart)
            for side in [0,1]:
                a=mix(u0,u1,side)
                # Polished vertical upstand, separated from the outboard
                # reflector by a fine return. Its border wraps under the sill.
                ridge=[surf(cup(side,v),v,.004) for v in cuts]
                grid('chrome',[ridge,[surf(a,v,-.017)for v in cuts]],(1-2*side)*s*X-Z)
                rail('bright',ridge,.0015,5)
            lathe('bright',q,axis,[(-.017,.023),(-.009,.027),
                     (-.005,.027),(-.004,.026),(-.004,.023)],30,reverse=True)
            # Polished retaining collar, radial diffuser and dipped filament cap.
            rod('smoke',q-axis*.021,q+axis*.006,.022,28,.002)
            rod('chrome',q+axis*.006,q+axis*.008,.018,28,.001)
            rod('optic',q+axis*.008,q+axis*.011,.012,20,.001)
            ring('bright',q+axis*.006,axis,.022,.0019,28,6)
            ring('lead',q+axis*.008,axis,.0155,.00185,26,6)
            x=axis.cross(Y)
            for j in range(19):
                a=tau*j/19
                trim('satin',[q+axis*.0114+(x*cos(a)+Y*sin(a))*v for v in (.005,.012)],
                     axis,.00054,.0006,4)
            # Fluted silvered facets need a distinct edge at each reflector.
            for j in [-1,1]:
                t=.5+j*.445
                trim('bright',[surf(k,t,.004) for k in sample(u0,u1,23)],-Z,.0011,.0016,5)
        # Prismatic flutes remain geometric at the sill and turn indicator.
        for j in range(22 if i!=2 else 6):
            un=22 if i!=2 else 6
            a,b=mix(u0,u1,j/un),mix(u0,u1,(j+1)/un)
            steps=[(a,-.001),(a*.62+b*.38,.0014),(b,-.0008)]
            for lo,hi in ([(.024,.063),(.942,.972)] if i<2 else [(.024,.972)]):
                rows=[[surf(u,v,h+.002) for u,h in steps] for v in sample(lo,hi,5)]
                # Use angle along the lens rather than a planar projection.
                # Both sides retain equal flute spacing around the corner.
                uv=[[(u,v) for u,h in steps] for v in sample(lo,hi,5)]
                grid(mat,rows,-Z+X*s,uv=uv)
        if i<2:
            # The stamped bezel hems into the plastic housing.
            lip=rounded([(.006,.03),(.994,.03),(.994,.965),(.006,.965)],[.067,.067,.154,.135],7)
            rail('chrome',[surf(mix(u0,u1,j),v,.007) for j,v in lip],.0025,6,loop=True)
            # A single curved lens, separated from both reflector bowls.
            grid('lens',[[surf(u,v,.014+.00055*sin((u-u0)*pi*53))for u in sample(u0,u1,32)]for v in sample(.022,.979,7)],-Z)
        if i==3:
            for v in sample(.06,.93,9):
                rail('blinker',[surf(u,v,.0041)for u in sample(u0,u1,23)],.00086,6)
        for u in [u0,u1]:
            trim('chrome',[surf(u,v,.002) for v in vv],-Z,.0028,.0024,6)
    boundary=([surf(u,0)for u in uu]+[surf(1,v)for v in vv[1:]]+
           [surf(u,1)for u in uu[::-1][1:]]+[surf(0,v) for v in vv[-2:0:-1]])
    rail('seal',boundary,.006,7,loop=True)
    rail('chrome',[surf(u,.021,.004)for u in uu],.0029,6)
    # Wing rolls down to the light bucket and connects to the upper door belt.
    inner=surface(s,0,True)
    outer=point(s,F_START,belt(F_START))
    def upper(u):
        if u<.528: return surface(s*mix(.598,1,u/.528),0,True)-Y*.016+Z*.006
        t=(u-.528)/.472
        return mix(inner+X*s*.004,outer,t)+V((0,.00448,-.034))*sin(pi*t)
    rows=[]
    for v in sample(0,1,11):
        row=[]
        for u in sorted(uu+[.5279]):
            end=upper(u)
            if u<.528:end.x+=s*.004*ramp(.482,.528,u)
            q=mix(surf(u,1),end,v)+V((s*.004*u**2,.005,-.006))*sin(pi*v)
            if u>.655:
                c=mix(surf(1,1),outer,v)+V((s*.004,.005,-.006))*sin(pi*v)
                q+=ramp(.655,1.,u)*ramp(0,.215,v)*(point(s,F_START,c.y)-c)
                # Land tangent to the adjoining side, including its curved
                # shoulder. Leave the bonnet seam and lamp gasket untouched.
                fade=ramp(.749,.967,u)*ramp(0,.22,v)*ramp(1.,.954,v)
                q.x=mix(q.x,s*skin(q.z,q.y),fade)
            row.append(q)
        rows.append(row)
    grid('sterling',rows,-Z+X*s+Y,uv=lambda x,y,z:(x*3,z*3))
    lip=[surf(1,v) for v in vv]+[r[-1]for r in rows[1:3]]
    grid('seal',[lip,[point(s,F_START,p.y)for p in lip]],X*s)
    rim=[surf(0,v) for v in vv]
    grid('sterling',[rim,[p-s*X*.036+Z*.011 for p in rim]],-Z)
    # Painted bumper step underneath the modules.
    grid('sterling',[[surf(u,0)for u in uu],
                    [q-Y*.033+Z*.013 for q in [surf(u,0) for u in uu]]],Y)

def build():
    for front in [True,False]:bumper(front)
    for s in sides:front_lamp(s)
    grille()
    grille(True)
