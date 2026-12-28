"""Glasshouse, pillars, roof and upper door frames."""
from layout import *

def span(v):
    return .859-.107*v-.047*v*v

def crown(z):
    return knots([(-.63,1.47),(-.43,1.514),(-.19,1.538),(.23,1.548),(.719,1.533),
                  (.907,1.505),(1.17,1.35),(1.492,1.097)],z)

def end(v,front):
    return knots([(0.,-1.044),(.31,-.85),(.7,-.615),(.85,-.521),
                  (.94,-.457),(1.,-.377)],v) if front else knots([(0.,1.493),
                  (.32,1.328),(.69,1.103),(.88,.986),(1.,.87)],v)

def screen(u,v,front):
    w=span(v)-(.046+.003*v)
    z=end(v,front)+(1 if front else -1)*(-.168+.077*v)*(1-u*u)
    y=mix(1.088 if front else 1.102,1.493 if front else 1.484,v)
    # Seat the rubber header inside the roof channel. The centre of
    # the glass must not poke through the silhouette of the crown.
    y+=mix(-.011,.032,v)*(1-u*u)
    y-=.02*ramp(.864,1.,v)
    return V((w*u,y,z))

def p(s,z,v,d=0):
    # The laminated panes sit just inside the rain channel.
    xx=span(v)+.009*sin(pi*(z+1.05)/2.52)
    t=(z-end(1,True))/(end(1,False)-end(1,True))
    # Carry the roof's longitudinal downturn into the painted gutter.
    drop=.015*ramp(.14,0,t)+.021*ramp(.82,1.,t)
    yy=mix(belt(z),1.486+.024*sin(pi*t)-drop*ramp(.78,1,v),v)
    return V((s*(xx+d),yy,z))

def side_end(s,front,v):
    return p(s,end(v,front),v,.002)

def border(mat,outline,axis,h,w,k=8):
    trim(mat,outline,axis,h,w,k,True)

def roof():
    asset('roof')
    section('Crowned roof panel')
    def panel(u,v):
        z=mix(end(1,True)-.091*(1-u*u),end(1,False)+.091*(1-u*u),v)
        b=mix(1.493,1.484,v)
        x=(span(1)-.049+.034*sin(v*pi))*u
        # Turn the roof smoothly into the two glass rebates, leaving only
        # the gasket above the glass. Maintain a common tangent at the crown.
        turn=.012*max(0,1-v/.156)**2+.014*max(0,1-(1-v)/.176)**2
        y=b+.051*sin(pi*v)-turn+.032*(1-u*u)
        return V((x,y,z))
    uu=sample(-1,1,38)
    vv=sample(0,1,34)
    patch('sterling',lambda u,v:panel(2*u-1,v),38,34,Y,lambda x,y,z:(x*3,z*3))
    patch('cream',lambda u,v:panel(2*u-1,v)-Y*.035,32,22,-Y)
    for s in sides:
        a=[panel(s,v) for v in vv]
        b=[p(s,mix(end(1,True),end(1,False),v),1)for v in vv]
        rows=[]
        for t in sample(0,1,8):
            rows.append([mix(i,j,t)+V((s*.006,.009,0))*sin(pi*t) for i,j in zip(a,b)])
        grid('sterling',rows,X*s+Y)
        inner=[r-Y*.012-X*s*.021 for r in b]
        grid('vinyl',[[r-Y*.014 for r in a],inner,b],-Y-X*s)
        trim('seal',b,X*s,.009,.007,8)
    # Selectable hood and trunk sit outside the glazed canopy.
    for front in [True,False]:
        out=Y+(-Z if front else Z)
        section('Bonded windscreen' if front else 'Heated backlight')
        def pane(u,v):return screen(u,v,front)
        grid('canopy' if front else 'heated',[[pane(u,v)for u in uu] for v in sample(0,1,22)],out)
        lip=[pane(u,0)for u in uu]+[pane(1,v)for v in sample(0,1,22)[1:]]+[
             pane(u,1)for u in uu[::-1][1:]]+[pane(-1,v) for v in sample(1,0,22)[1:-1]]
        # Black ceramic frit and the rubber embedded in the trim. Follow the
        # curved glass into each corner and leave the middle transparent.
        for sign in sides:
            grid('seal',[[pane(sign*(1-u),v)+out*.001 for u in (0.,.049+.015*abs(2*v-1)**5)]
                        for v in vv],out)
            grid('acetal',[[pane(u,v*sign+.5-.5*sign)+out*.0017 for u in uu]
                      for v in [0.,.068 if sign>0 else .09]],out)
        border('seal',lip,out,.007,.009,10)
        border('acetal',[q+out*.002 for q in lip],out,.007,.005)
        high=[pane(u,1) for u in uu]
        deck=[panel(u,0 if front else 1)for u in uu]
        grid('sterling',[deck,[q+out*.0012-Y*.003 for q in deck],
             [q+out*.0021-Y*.009 for q in deck],[q-Y*.014 for q in deck]],out)
        # The glazing and roof share their header. The inner return faces
        # the cabin behind the black frit.
        grid('acetal',[[q-out*.002 for q in high],[q-Y*.03+out*.003 for q in high]],-out)
        trim('acetal',[q-out*.009 for q in high],out,.008,.014,8)
        for s in sides:
            section('A post' if front else 'Sail panel')
            inner=[pane(s,v)for v in vv]
            outer=[side_end(s,front,v) for v in vv]
            def outer_edge(v):
                return front_edge(v) if front else quarter(v)
            joint=[p(s,outer_edge(v)+(-.007 if front else .003),v,-.001) for v in vv]
            if front:
                for row in (outer,joint):
                    for q in row:q.y+=.009*ramp(1.145,1.095,q.y)
            arc_mid=[V((s*.008,.002,-.011 if front else .012))*sin(pi*t)for t in sample(0,1,7)]
            head=[mix(inner[-1],outer[-1],t)+arc_mid[j] for j,t in enumerate(sample(0,1,7))]
            top=deck[0 if s<0 else -1]
            rail_end=p(s,end(1,front),1)
            seam=[mix(top,rail_end,t)+V((s*.006,.009,0))*sin(pi*t) for t in sample(0,1,7)]
            grid('sterling',[head,seam],out)
            grid('sterling',[[mix(a,b,t)+arc_mid[j]for a,b in zip(inner,outer)]
                              for j,t in enumerate(sample(0,1,7))],out+X*s)
            grid('sterling',[[mix(a,b,t)+X*s*(.01*sin(t*pi))for a,b in zip(outer,joint)]
                              for t in sample(0,1,7)],X*s)
            row0=[q-.014*Y-X*s*.035 for q in inner]
            # Scallop the lower return to follow the sash when the door swings in.
            def relief(q):return ramp(1.172,1.092,q.y) if front else 0.
            row1=[q-.009*Y-X*s*(.044+.011*relief(q))-Z*(.027 if front else 0.) for q in joint]
            lip=[q-X*s*(.009+.016*relief(q))-Z*(.019+.021*relief(q) if front else 0.) for q in joint]
            grid('vinyl',[[q-.008*out for q in inner],row0,row1,lip],-X*s-out)
            trim('vinyl',[q-out*.015 for q in row0],-X*s,.009,.013 if front else .022,8)
            trim('seal',inner,out,.009,.014,8)
            if front:
                # Continue the pillar lining under the dash end cap. The
                # frit folds down behind the top pad, across the full arc.
                rim=[pane(s*t,0)-out*.003 for t in sample(0,1,26)]
                grid('acetal',[rim,[q-Y*.022+Z*.01 for q in rim],
                     [q-Y*.116+Z*.02-X*(q.x*.095) for q in rim]],Z)
                apron=[inner[0]-out*.008,row0[0],row1[0],
                       joint[0]-.05*X*s-.055*Z]
                foot=[V((s*x,.974,z)) for x,z in [
                      (.706,-1.089),(.726,-1.07),(.751,-1.052),(.774,-1.058)]]
                grid('vinyl',[apron,[mix(i,j,.33)+Z*.006 for i,j in zip(apron,foot)],foot],Z-X*s)
                grid('acetal',[[rim[-2],rim[-1],inner[0],apron[-1]],foot],Z)
                # Moulded end return seals the gap sideways to the wing.
                pad('dash',(s*.769,1.009,-1.085),.088,.067,.093,.024,.009,Z,Y,5)
                # Rounded trim where the A-pillar meets the scuttle.
                trim('vinyl',[row1[4],row1[2],row1[0],foot[2]],-X*s,.019,.014,9)
                pad('dash',(s*.769,1.049,-1.056),.092,.054,.064,.021,.007,Z,Y,5)
            else:
                # Bridge the sail down to the upper rear fender.
                zs=sample(edge(2)+.004,end(0,False),23)
                grid('sterling',[[p(s,z,0,-.004)-Y*.005 for z in zs],
                     [point(s,z,belt(z))+Y*.001 for z in zs]],Y)
    bpost()

def front_edge(v):
    return end(v,True)+.062+.016*v

def quarter(v):
    return behind(v)+.006

def middle(v):
    return B_POST+.055*v

def behind(v):
    return 1.154-.119*v-.067*v*v-.128*v**5

def bpost():
    asset('roof')
    for s in sides:
        section('Centre post  /  door seals')
        grid('seal',[[p(s,middle(v)+u,v,-.067)for u in [-.052,.052]]
            for v in sample(0,1,18)],X*s)
        grid('vinyl',[[p(s,middle(v)+u,v,-.092)for u in [-.033,.033]]
            for v in sample(0,1,18)],-X*s)
        for u in [-.037,.037]:
            path('seal',[p(s,middle(v)+u,v,-.08)for v in sample(0,1,11)],.014,.009,8)

def side_glass(s,i):
    # The small quarter light is separate from the roll-down rear glass.
    asset(door(i,s)+'-upper')
    def lead(v):
        if i:return middle(v)+.005+.003*v
        return front_edge(v)
    def trail(v):
        return behind(v) if i else middle(v)-.005-.003*v
    vv=[.5-.5*cos(t*pi) for t in sample(0,1,38)]
    def border_z(u,v):return mix(lead(v),trail(v),u)
    def frame_z(u,v):
        def corner(d,r):
            # Quarter ellipse. Keep the bottom and top tangents horizontal.
            return r*(1-sqrt(1-max(0,min(1,1-d/r))**2))
        lo,hi=(v-.049)*.402,(.913-v)*.402
        a=lead(v)+(.064 if i else .054)
        b=trail(v)-(.038 if i else .061)
        a+=corner(lo,.016 if i else .039)+corner(hi,.021 if i else .065)
        b-=corner(lo,.029 if i else .016)+corner(hi,.041 if i else .021)
        return mix(a,b,u)
    def glass(u,t,d=0):
        v=mix(.049,.913,t)
        return p(s,frame_z(u,v),v,d-.014)
    section('Tempered drop light')
    if i==0:
        patch('canopy',glass,16,vv,s*X)
    else:
        def division(t):
            # The quarter-light divider is a fixed, nearly vertical rail.
            # Do not follow the swept trailing outline of the C pillar.
            v=mix(.049,.913,t)
            a,b=frame_z(0,v),frame_z(1,v)
            return (mix(.824,.792,t)-a)/(b-a)
        patch('canopy',lambda u,v:glass(u*division(v),v),15,vv,s*X)
        patch('canopy',lambda u,v:glass(mix(division(v),1.,u),v),5,vv,s*X)
        trim('acetal',[glass(division(v),v,.007)for v in vv],s*X,.013,.018,8)
    section('Sash  /  chrome surround')
    for j in [0,1]:
        a=[p(s,border_z(j,v),v*.956) for v in vv]
        b=[glass(j,t) for t in vv]
        inner=(i==j)
        grid('acetal' if not inner else 'sterling',[a,[mix(u,v,.55)+X*s*.006 for u,v in zip(a,b)],b],X*s)
        grid('seal',[b,[r-X*s*.021 for r in b],[r-X*s*.032 for r in a],a],-X*s)
        trim('seal',b,X*s,.012,.012,8)
        trim('seal',a,X*s,.0025,.0037,6)
        if inner:trim('bright',[r+X*s*.003 for r in b],X*s,.011,.005,8)
        # Curved horizontal reveal, including rolled rain gutter.
        edge_line=[p(s,border_z(u,j),j*.956)for u in vv]
        lower=[glass(u,j)for u in vv]
        mid=[mix(u,v,.5)+X*s*.006 for u,v in zip(edge_line,lower)]
        grid('sterling' if j else 'seal',[edge_line,mid,lower],X*s)
        grid('acetal',[lower,[r-X*s*.017 for r in lower],[r-X*s*.032 for r in edge_line],edge_line],-X*s)
        trim('acetal',lower,s*X,.012,.012,8)
        trim('bright',mid,X*s,.006,.0069 if j else .0052,8)
        trim('seal',edge_line,X*s,.003,.004,7)
    section('Window belt  /  felt')
    asset(door(i,s))
    a=[p(s,border_z(u,0),0)for u in vv]
    b=[point(s,mix(edge(i),edge(i+1),u),belt(mix(edge(i),edge(i+1),u)))for u in vv]
    grid('jamb',[a,b],Y)
    trim('bright',[point(s,z,belt(z))+Y*.002 for z in sample(lead(0),trail(0)-.005,29)],X*s,.004,.005,8)

def visors():
    asset('roof')
    section('Visors and map light')
    for s in sides:
        pad('cream',(s*.378,1.451,-.367),.43,.158,.033,.031,.008,X,Z,6)
        rod('vinyl',(s*.589,1.453,-.395),(s*.624,1.454,-.421),.008)
        rail('seal',[(s*.517,1.443,-.348),(s*.231,1.443,-.348)],.00135,6)
        pad('milky',(s*.064,1.431,-.375),.063,.092,.017,.012,.003,X,Z)
        for i in range(9):
            trim('cream',[V((s*(.04+i*.006),1.422,-.375+z)) for z in [-.039,.039]],-Y,.00094,.001,5)
    pad('vinyl',(0,1.459,-.376),.227,.143,.059,.025,.006,X,Z)
    pad('piping',(0,1.448,-.377),.213,.123,.041,.023,.005,X,Z)
    pad('denim',(0,1.424,-.379),.047,.039,.012,.006,.002,X,Z)
    pad('vinyl',(0,1.422,-.373),.029,.032,.011,.004,.002,X,Z)
    # Mirror on the upper centre pad, with edge radius.
    # Position the adhesive shoe on the actual glass, not in front of it.
    section('Windscreen shoe  /  swivel and dimmer')
    shoe=screen(0,.872,True)
    tangent=(screen(0,.88,True)-screen(0,.864,True)).normalized()
    inward=X.cross(tangent).normalized()
    pad('seal',shoe+inward*.002,.053,.069,.006,.012,.0018,X,tangent,6)
    pad('anodized',shoe+inward*.006,.049,.061,.009,.009,.002,X,tangent,5)
    pad('acetal',shoe+inward*.014,.042,.055,.014,.007,.003,X,tangent,4)
    stud=shoe+inward*.016
    path('acetal',[stud,stud+inward*.017,(-.005,1.426,-.563),(-.006,1.386,-.555)],.012,.016,14)
    rod('seal',stud,stud+inward*.018,.016,18,.002)
    # Bisect the driver's sight line and the view through the backlight.
    c=V((0,1.354,-.533))
    eye=V((-.392,1.169,.016))
    through=V((0,1.261,1.336))
    face=((eye-c).normalized()+(through-c).normalized()).normalized()
    a=Y.cross(face).normalized()
    up=face.cross(a)
    pad('seal',c,.241,.085,.039,.018,.006,a,up)
    pad('silverglass',c+face*.021,.226,.068,.004,.012,.001,a,up)
    pad('anodized',c-up*.045+face*.009,.041,.013,.026,.004,.002,a,up)

def build():
    roof()
    visors()
    for i in [0,1]:
        for s in sides:side_glass(s,i)
