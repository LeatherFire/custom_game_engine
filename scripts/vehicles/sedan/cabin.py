"""Cloth seating, formed carpet, shelf, restraint hardware and inner door trim."""
from layout import *

def outline(w,h,r,x,y):
    # A continuously rounded boundary with a true straight stitching line.
    a,b=w*.5,h*.5
    u,v=a*x,b*y
    dx,dy=abs(u)-a+r,abs(v)-b+r
    if min(dx,dy)>0:
        k=1-max(dx,dy)/hypot(dx,dy)
        u-=np.sign(u)*dx*k
        v-=np.sign(v)*dy*k
    return u,v

def cushion(c,u,v,n,w,h,r,depth,cols=(),rows=(),bolster=.006,finish='oat',puff=.026,tilt=0):
    # The outer seam, inset cushion and the fold on either side share knots.
    u,v,n=map(lambda p:V(p).normalized(),(u,v,n))
    center=V(c)
    def profile(a,b):
        x,y=outline(w,h,r,a,b)
        z=puff*(1-a**6)*(1-b**6)+tilt*b
        z+=bolster*exp(-((abs(a)-.82)/.177)**2)*(1-b**6)
        for t in cols:
            z-=.0082*exp(-((a-t)*w/.019)**2)*(1.-.48*abs(b)**6)
            z-=.0041*exp(-((a-t)*w/.086)**2)
        for t in rows:z-=.0062*exp(-((b-t)*h/.029)**2)*(1.-.59*a**6)
        z+=.0012*sin(b*5+a*4)*cos(a*8+b*.662)*abs(b)**2
        return center+u*x+v*y+n*z
    def knots(cuts,dim):
        count=22 if cuts else 12
        return sorted(set(sample(-1,1,count)+[-.976,.976,-.87,.87]+
            [t+k/dim for t in cuts for k in [-.035,-.012,0,.012,.035]]))
    aa,bb=knots(cols,w),knots(rows,h)
    top=[[profile(a,b)for a in aa]for b in bb]
    def uv(x,y,z):
        p=V((x,y,z))
        return (u.dot(p)/.203,v.dot(p)/.203)
    grid(finish,top,n,uv)
    rim=top[0]+[r[-1]for r in top[1:]]+list(reversed(top[-1][:-1]))+[r[0]for r in top[-2:0:-1]]
    def shape(q,off,drop):
        d=q-center
        x,y=d.dot(u),d.dot(v)
        return q+u*(off*x/w)+v*(off*y/h)-n*(drop*depth)
    wall=[[shape(q,k*depth,j)for q in rim] for k,j in [(0.,0.),(.098,.026),(.192,.088),
        (.281,.24),(.309,.448),(.299,.64),(.235,.816),(.162,.927),(.056,.985),(-.06,1.)]]
    grid(finish,[r+r[:1]for r in wall],close=True,reverse=u.cross(v).dot(n)>0,
         uv=lambda x,y,z:((x+z)*4.5,(y+z)*5.5))
    cap(finish,wall[-1],-n)
    trim('piping',wall[2],n,.0021,.0021,6,True)
    for a in cols:
        trim('piping',[profile(a,b) for b in bb],n,.0012,.0017,6)
        for k in sides:trim('thread',[profile(a+k*.008/w,b)+n*.0008 for b in bb],n,.0007,.00091,5)
    for b in rows:
        trim('piping',[profile(a,b)for a in aa],n,.0011,.001,5)
    for j in sides:
        if not rows:continue
        trim('thread',[profile(j*.966,b)+n*.001 for b in bb],n,.00072,.00092,5)

def buckle(c,s):
    c=V(c)
    a=V((1,-s*.141,0)).normalized()
    n=a.cross(-Z)
    rod('seal',c,c-Y*.116,.014,12)
    pad('acetal',c,.038,.053,.077,.008,.004,a,-Z)
    pad('socket',c+n*.037,.034,.049,.006,.007,.002,a,-Z)
    pad('brake',c+n*.04+a*(s*.006),.018,.041,.007,.004,.002,a,-Z)
    pad('satin',c+n*.039-a*(s*.007),.005,.035,.002,.001,.0007,a,-Z)

def seats():
    asset('interior')
    for s in sides:
        section('Seat runner  /  '+('driver' if s<0 else 'passenger'))
        x=.394*s
        for j in sides:
            q=V((x+j*.173,.407,-.203))
            pad('anodized',q,.041,.04,.549,.007,.003)
            pad('lead',q+Y*.021,.028,.023,.447,.004,.002)
            for k in sides:
                fastener(q+Y*.018+Z*(k*.244),Y,.008)
        pad('vinyl',(x,.477,-.203),.548,.487,.123,.068,.012,X,Z,5)
        for k in range(2):
            pos=(x+s*.278,.483,-.255+k*.079)
            pad('denim',pos,.059 if k==0 else .034,.026,.009,.009,.003,Z,Y)
            pad('vinyl',V(pos)+X*s*.006,.044 if k==0 else .026,.019,.01,.006,.002,Z,Y)
        section('Oatmeal cloth  /  bucket and squab')
        cushion((x,.564,-.236),X,-Z,Y,.532,.497,.095,.112,(-.654,.654),(.136,),.019,puff=.04,tilt=.018)
        n=V((0,.253,-.968))
        up=V((0,.968,.253))
        cushion((x,.858,.058),X,up,n,.514,.575,.081,.144,(-.635,.635),(-.181,.593),
              .036,puff=.029)
        # Break the plastic rear shell with a softly edged map pocket.
        pad('vinyl',(x,.823,.205),.452,.444,.042,.059,.008,X,up,6)
        pad('oat',(x,.752,.213),.41,.235,.053,.044,.013,X,up,6)
        trim('piping',[V((x+t,.866,.278))for t in sample(-.185,.185,11)],-n,.004,.004,7)
        section('Seat recliner and outer hinge cover')
        # The recliner connects the back to the seat frame at the side.
        p=V((x+s*.246,.581,.034))
        plate=rounded([(-.089,-.076),(.069,-.073),(.068,.097),(.01,.094),(-.04,.023),(-.095,-.018)],.018,5)
        mould('vinyl',plate,plane(p,Z,Y,s*X),.021,.005,s*X)
        rod('piping',p+s*X*.016,p+s*X*.026,.036,27,.004)
        rod('vinyl',p+s*X*.025,p+s*X*.03,.031,27,.002)
        section('Head restraint')
        for j in sides:
            a=V((x+j*.075,1.121,.156))
            rod('satin',a-Y*.024,a+Y*.111,.0074,12)
            rod('matt',a,a+Y*.023,.013,13,.002)
        cushion((x,1.233,.086),X,up,n,.289,.161,.058,.12,puff=.019)
        buckle((s*.146,.614,-.047),s)
    section('Split folding armrest')
    pad('vinyl',(0,.592,-.055),.198,.503,.226,.051,.016,X,Z)
    pad('anodized',(0,.707,-.061),.203,.488,.009,.053,.004,X,Z)
    cushion((0,.774,-.059),X,-Z,Y,.191,.46,.047,.068,puff=.019)
    pad('denim',(0,.684,-.308),.084,.023,.013,.008,.003)
    section('Rear bench  /  centre insert')
    pad('vinyl',(0,.514,.765),1.361,.501,.227,.094,.034,X,Z,5)
    cushion((0,.639,.751),X,-Z,Y,1.337,.518,.093,.128,(-.793,-.279,.279,.793),(.167,),
            .009,puff=.034,tilt=.015)
    up=V((0,.933,.357));n=V((0,.357,-.933))
    cushion((0,.927,1.073),X,up,n,1.325,.502,.086,.167,
         (-.811,-.314,-.229,.229,.314,.811),(),.018,puff=.031)
    for s in sides:
        buckle((s*.203,.666,.948),s)
        # Low integral head restraints, rolled under at the rear glass.
        cushion((s*.427,1.173,1.116),X,up,n,.288,.142,.05,.119,puff=.012)

def floor_pan():
    asset('interior')
    section('Heel board, tunnel and moulded carpet')
    pad('frame',(0,.345,.012),1.534,.047,1.917,.021,.005)
    profile=[(-.741,.396),(-.725,.395),(-.72,.389),(-.694,.387),(-.585,.373),(-.334,.373),
          (-.185,.377),(-.142,.384),(-.109,.418),(-.089,.448),(-.05,.461),(0,.464)]
    profile+=[(-x,y)for x,y in profile[-2::-1]]
    stations=[(-1.166,.71),(-1.09,.611),(-1.027,.513),(-.974,.43),(-.913,.386),
        (-.88,.373),(-.51,.373),(-.217,.374),(.135,.377),(.393,.377),(.482,.384),
        (.548,.418),(.607,.458),(.978,.505)]
    grid('carpet',[[V((x,y+h-.373,z))for x,y in profile]for z,h in stations],Y,uv=lambda x,y,z:(x*5,z*5))
    for s in sides:
        # Scuff strips terminate before the upright columns.
        for i in range(2):
            a,b=shut(i,.353)+.058,shut(i+1,.353)-.058
            pad('vinyl',(s*.766,.376,(a+b)*.5),.068,b-a,.022,.017,.004,X,Z)
            pad('satin',(s*.777,.387,(a+b)*.5),.029,(b-a)*.77,.008,.009,.002,X,Z)
            for j in sides:
                trim('lead',[V((s*.777+j*.007,.392,z))for z in sample(a+.13,b-.13,6)],Y,.0008,.001,5)
        # Carpeted infill beside the rear seat rail.
        pts=[V((s*x,y,z))for x,y,z in [(.811,.38,.957),(.801,.657,.994),
              (.788,.855,1.13),(.767,1.078,1.133),(.745,1.087,1.439)]]
        grid('vinyl',[[p,p-X*s*.182]for p in pts],-Z+Y)
        pad('vinyl',(s*.696,.951,1.281),.153,.232,.226,.049,.011)
        section('Footwell  /  bound carpet')
        # Kick panels follow the rising floor behind the dash.
        rows=[]
        for z,y,h in [(-1.146,.681,.762),(-1.052,.475,.729),(-.965,.409,.691),
                      (-.863,.387,.671),(-.752,.382,.633),(-.712,.38,.587),
                      (-.673,.38,.412),(-.638,.38,.398)]:
            rows.append([V((s*x,a,z)) for x,a in [(.718,y),(.729,y+.012),
                          (.732,h-.021),(.738,h-.004),(.744,h)]])
        grid('carpet',rows,-X*s,uv=lambda x,y,z:(z*5,y*5))
        # Solid return from the kick panel to the inner sill, seen when
        # the driver's door opens. Box in the leading corner below the dash.
        rim=[r[-1] for r in rows]
        toe=[V((s*.743,r[0].y-.004,r[0].z)) for r in rows]
        grid('vinyl',[rim,[q+X*s*.002-Y*.012 for q in rim],toe],s*X)
        grid('carpet',[toe,[r[0]-Y*.002 for r in rows]],-Y)
        trim('denim',rim,Y,.0022,.0021,6)
        # End cap and two countersunk fasteners.
        trim('vinyl',rows[0],Z,.003,.003,6)
        for i in [2,4]:
            q=mix(toe[i],rim[i],.68)
            fastener(q+X*s*.004,X*s,.004,False,'matt')
        mat=V((s*.391,.381,-.612))
        pad('carpet',mat,.456,.536,.011,.058,.003,X,Z,6)
        trim('denim',[mat+X*x+Z*z+Y*.005 for x,z in rectangle(.448,.529,.052,5)],
             Y,.0024,.0026,6,True)
        if s<0:
            pad('matt',mat-X*.154,.108,.197,.016,.027,.003,X,Z)
            for i in range(7):
                rail('dash',[mat+X*(-.191+i*.012)+Y*.008+Z*a for a in [-.08,.08]],.0023,5)
    section('Parcel shelf  /  speakers and high stop')
    # Recess the underside of the shelf where the two goosenecks fold in.
    pad('carpet',(0,.971,1.351),1.487,.212,.161,.046,.008,X,Z)
    for start,end in lid_bays(.743):
        pad('carpet',((start+end)*.5,.971,1.556),end-start,.214,.161,.023,.007,X,Z)
    pad('oat',(0,1.049,1.397),1.459,.177,.055,.037,.009,X,Z,n=6)
    for s in sides:
        q=V((s*.439,1.078,1.396))
        pad('piping',q,.323,.097,.008,.036,.002,X,Z)
        for z in sample(-.036,.036,8):
            rail('denim',[q+X*x+Z*z+Y*.004 for x in [-.121,.121]],.00142,5)
    section('High mount stop light')
    pad('denim',(0,1.101,1.36),.268,.089,.136,.022,.009)
    pad('denim',(0,1.142,1.39),.256,.066,.155,.019,.008)
    pad('seal',(0,1.144,1.466),.24,.049,.023,.012,.003)
    pad('stop',(0,1.145,1.48),.217,.034,.006,.007,.001)
    for x in sample(-.101,.101,21):
        rail('crimson',[(x,y,1.484)for y in [1.132,1.159]],.0014,5)

def door_card(i,s):
    asset(door(i,s))
    face=-s*X
    axis=s*Z
    def card(z,y,depth):return V((s*(.815-depth),y,z))
    def block(mat,z,y,d,w,h,t,r=.012,b=.003):
        pad(mat,card(z,y,d),w,h,t,r,b,axis,Y,5)
    def bounds(y):
        return [shut(i,y)+.057,shut(i+1,y)-.06]
    def band(mat,profile):
        section('Trim board  /  '+mat)
        rows=[]
        for y,d in profile:
            a,b=bounds(y)
            rows.append([card(mix(a,b,t),y,d-.016*(1-ramp(0,.039,min(t,1.-t))))for t in sample(0,1,37)])
        grid(mat,rows,face,uv=lambda x,y,z:(z*4,y*4))
        for j in [0,-1]:
            strip=[r[j] for r in rows]
            grid(mat,[strip,[p-face*.031 for p in strip]],Z*(1 if j else -1))
    band('vinyl',[(.339,-.016),(.355,.012),(.436,.019),(.615,.022),(.763,.026),
                   (.816,.026),(.927,.032),(.954,.029),(.969,.013)])
    band('dash',[(.951,.018),(.961,.034),(.997,.035),(1.022,.032),
                  (1.047,.012),(1.062,-.012),(1.075,-.025)])
    # Inner window scraper returns down to the door card.
    a,b=bounds(1.065)
    slab=[card(z,1.074,-.024)for z in sample(a,b,26)]
    grid('dash',[slab,[q+s*X*.001+Y*.009 for q in slab],
                [q+s*X*.011+Y*.014 for q in slab]],face+Y)
    trim('seal',[q+Y*.01 for q in slab],Y,.004,.004,6)
    a,b=bounds(.804)
    z=a+(.155 if i else .344)
    section('Door release and lock')
    block('denim',z,.836,.033,.192,.081,.014,.017)
    block('satin',z,.836,.041,.184,.074,.013,.015)
    block('matt',z,.837,.046,.144,.046,.014,.014)
    path('bright',[card(z+x,y,d)for x,y,d in [(-.062,.83,.052),(-.057,.855,.071),
         (.044,.855,.072),(.069,.849,.064),(.069,.834,.046)]],.009,.011,8)
    block('bay',z+.056,.864,.064,.033,.059,.028,.009)
    block('seal',z+.057,.896,.061,.027,.016,.019,.004)
    section('Soft cloth insert')
    center=mix(z+.114,b-.021,.5)
    width=b-z-.157
    for h in [.829,.9]:
        pad('oat',card(center,h,.035),width,.063,.031,.024,.006,axis,Y,6)
        trim('thread',[card(center+u,h-.028,.052)for u in sample(-width*.45,width*.45,9)],face,.0014,.0013,5)
    section('Pull, switch pack and lower pocket')
    mid=mix(a,b,.51 if i else .573)
    # Upper cap and the wrist pad are separate mouldings.
    w=(b-a)*(.72 if i else .617)
    block('vinyl',mid,.685,.058,w,.112,.089,.047,.014)
    block('cream',mid,.732,.065,w,.036,.113,.016,.008)
    block('vinyl',mid,.747,.066,w-.012,.019,.113,.009,.004)
    center=card(mid+.05,.76,.07)
    pad('piping',center,.157,.061,.014,.01,.003,Z,face)
    pad('denim',center+Y*.004,.139,.048,.009,.012,.003,Z,face)
    pad('carpet',center+Y*.006,.126,.041,.009,.011,.003,Z,face)
    base=card(mid-.132,.758,.071)
    electrical=not i and s<0
    for j in range(4 if electrical else 1):
        p=base+Z*(j//2*.059)+face*((j%2-.5)*.04 if electrical else 0)
        pad('bay',p,.046,.034,.013,.006,.002,Z,face)
        pad('acetal',p+Y*.007,.039,.027,.009,.004,.001,Z,face)
        trim('frost',[p+Y*.012+Z*.007+face*x for x in [-.006,.006]],Y,.0009,.0011,5)
    if electrical:
        p=base-Z*.081
        rod('seal',p,p+Y*.009,.031,24,.002)
        rod('frame',p+Y*.003,p+Y*.015,.012,16,.002)
        for t in range(4):
            a=Z*cos(t*pi*.5)+X*sin(t*pi*.5)
            rod('cream',p+a*.023+Y*.009,p+a*.023+Y*.01,.002,6)
    lo,hi=bounds(.497)
    if not i:lo+=.137
    block('carpet',lo+(hi-lo)*.441,.515,.026,(hi-lo)*.702,.127,.029,.051,.011)
    block('vinyl',lo+(hi-lo)*.449,.468,.043,(hi-lo)*.734,.079,.038,.032,.009)
    block('denim',hi-.086,.511,.035,.128,.053,.018,.015)
    block('crimson',hi-.086,.511,.049,.116,.041,.013,.01)
    t=b-.138
    rod('acetal',card(t,1.048,.002),card(t,1.098,.002),.006,12,.001)
    rod('cover',card(t,1.09,.002),card(t,1.099,.002),.009,14,.001)

def restraint(s,back):
    asset('roof')
    section('Retracting belt  /  upper anchor')
    x=.672 if not back else .676
    z=B_POST+.018 if not back else 1.25
    c=V((s*x,1.291 if not back else 1.242,z))
    pad('vinyl',c,.068,.107,.027,.019,.005,s*Z,Y)
    # Reinforced belt anchor behind the height adjuster.
    if back:
        pad('denim',c+s*X*.028,.05,.092,.038,.012,.004,s*Z,Y)
    else:
        pad('denim',c+s*X*.017,.044,.058,.018,.009,.003,s*Z,Y)
    fastener(c-s*X*.014,-s*X,.011,True,'zinc')
    q=c-X*.029*s
    trim('satin',[q+Z*u+Y*v for u,v in rectangle(.071,.039,.012,5)],X,.0028,.003,6,True)
    p=V((s*.719,.437,B_POST+.034 if not back else .958))
    buckle=mix(q,p,.548)
    grid('denim',[[mix(q,p,t)+Z*w-X*s*sin(pi*t)*.019 for w in [-.024,.024]]for t in sample(0,1,13)],-s*X)
    pad('acetal',buckle-X*s*.021,.068,.059,.016,.008,.003,s*Z,Y)
    pad('satin',buckle-X*s*.024+Y*.039,.03,.034,.005,.005,.001,Z,Y)

def build():
    floor_pan()
    seats()
    for i in range(2):
        for s in sides:
            door_card(i,s)
            restraint(s,i)
