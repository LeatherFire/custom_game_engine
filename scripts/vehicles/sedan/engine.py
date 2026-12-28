"""Moulded intake, cooling assembly, auxiliary equipment and plumbing."""
from layout import *
from deck import surface

def hose(points,r,mat='seal',ends=True,wire=False):
    pts=edges(points,.044 if r>.012 else .027,6)
    rail(mat,pts,r,12 if r>.014 else 8)
    if ends:
        for p,q in [(pts[0],pts[1]),(pts[-1],pts[-2])]:
            a=(q-p).normalized()
            rod('acetal',p,p+a*r*1.22,r*1.23,14,.0012)
            rod('zinc',p+a*r*.7,p+a*r*1.02,r*1.26,14,.0008)
    if wire:
        # Short lengths of corrugated conduit, not tessellated across bends.
        for a,b in zip(pts,pts[1:]):
            l=(b-a).length
            if l<.052:continue
            count=min(20,int(l/(r*.7)))
            for t in sample(.05,.95,count):
                ring('cover',mix(a,b,t),b-a,r,r*.108,10,4)

def cap_top(p,r=.031,mark='ring'):
    p=V(p)
    rod('bay',p-Y*.005,p+Y*.016,r,20,.002)
    ring('lead',p+Y*.016,Y,r*.92,.0016,18,6)
    for j in range(18):
        t=j*tau/18
        a=X*cos(t)+Z*sin(t)
        rod('bay',p+a*r,p+a*r+Y*.013,r*.051,5)
    p=p+Y*.017
    if mark=='washer':
        for s in sides:
            path('amber',[p+V((s*x,0,z))*r for x,z in [(0,-.46),(.17,.13),(.52,.233)]],.0013,.007,5)
        for k in [-.39,-.17]:
            rail('amber',[p+V((u,0,k+.212*u*u))*r for u in sample(-.58,.58,11)],.0013,5)
    elif mark=='ring':
        ring('amber',p,Y,r*.53,.0023,19,6)
        for j in range(3):
            rail('zinc',[p+X*k*r+Z*(.006-.006*j) for k in [-.31,.31]],.0015,5)
    elif mark=='oil':
        path('amber',[p+r*V((x,0,z))for x,z in [
            (-.38,.181),(-.31,-.151),(.25,-.202),(.48,.169),(-.38,.181)]],.0015,.002,6)
        rail('amber',[p+Z*.006,p+Z*.012],.0014,6)

def cover():
    section('Air plenum  /  contoured cover')
    def hood(u,v):
        width=knots([(0,.227),(.081,.279),(.326,.254),(.679,.244),(.865,.233),
                      (.971,.196),(1,.162)],v)
        z=mix(-1.999,-1.404,v)+.036*u*u*(1-v)-.061*u*u*v
        x=width*u
        z+=.044*exp(-(x/.093)**2)*(1-v)**3
        a=abs(u)
        y=.89+.052*sin(v*pi)**.62-.014*v-.029*a**1.91
        y-=.019*ramp(.507,.64,a-.105*v)+.016*ramp(.92,1,a)
        y-=.009*ramp(.88,1,v)+.014*ramp(.13,0,v)
        return V((x,y,z))
    us=sample(-1,1,48)
    vs=sample(0,1,31)
    surface=[[hood(u,v)for u in us]for v in vs]
    grid('cover',surface,Y,uv=lambda x,y,z:(x*6,z*6))
    rim=surface[0]+[row[-1]for row in surface[1:]]+list(reversed(surface[-1][:-1]))+[row[0]for row in surface[-2:0:-1]]
    def flange(q,h,y):
        return q+V((q.x*.37,0,q.z+1.727)).normalized()*h-Y*y
    rows=[[flange(q,h,y)for q in rim]for h,y in [(0,0),(.008,.008),(.011,.017),
          (.01,.056),(.008,.068),(-.002,.074)]]
    grid('cover',[r+r[:1]for r in rows],close=True,uv=lambda x,y,z:((x+z)*6,y*6))
    trim('bay',rows[-1],Y,.004,.004,6,True)
    for x in sample(-.062,.062,4):
        p=[hood(x,v) for v in sample(.393,.905,19)]
        trim('bay',p,Y,.0007,.0026,6)
        trim('cold',[q-X*.003+Y*.0006 for q in p],Y,.0009,.00086,5)
    for s in sides:
        for v in [.221,.563,.841]:
            p=flange(hood(s,v),.012,.048)
            fastener(p,X*s,.006,False,'gunmetal')
        for x in [.247,.709]:
            p=flange(hood(x*s,0),.011,.049)
            fastener(p,-Z,.006,False,'gunmetal')
    # Induction muffler and the ribbed hose leading to the filter.
    a=V((-.249,.838,-1.833))
    b=V((-.407,.754,-1.991))
    d=(b-a).normalized()
    rod('bay',a-d*.061,b+d*.04,.068,23,.005)
    for t in sample(.155,.738,7):
        ring('bay',mix(a,b,t),d,.073,.0091,21,7)
    for t in [.052,.92]:
        p=mix(a,b,t)
        ring('satin',p,d,.068,.0038,26,6)
        rod('lead',p,p+Y*.079,.009,10,.002)
        fastener(p+Y*.076,Y,.006,False)
    p=b+d*.004
    pad('acetal',p+Y*.061,.066,.03,.045,.007,.002,d.cross(Y).normalized(),Y)
    for s in sides:
        fastener(p+Y*.073+X*(s*.022),Y,.0039,False)

def cooler():
    section('Cooling module  /  top tank, shroud and fins')
    pad('frame',(0,.551,-2.248),.745,.414,.104,.021,.004)
    pad('bay',(0,.762,-2.248),.732,.079,.123,.018,.009)
    for j in range(46):
        h=.349+j*.0084
        rod('gunmetal',(-.332,h,-2.304),(.332,h,-2.304),.0026,5,caps=False)
    for x in np.arange(-.305,.314,.055):
        pad('lead',(x,.55,-2.303),.002,.373,.003)
        pad('frame',(x,.768,-2.248),.008,.079,.127,.003,.002)
    for s in sides:
        c=V((s*.36,.534,-2.299))
        pad('anodized',c,.053,.418,.052,.009,.004)
        pad('frame',c+X*s*.036-Y*.124,.074,.089,.054,.012,.003)
        for h in [-.16,.16,.195]:
            fastener(c+Y*h-Z*.029,-Z,.011,True,'faded')
    top=V((.201,.8,-2.243))
    cap_top(top,.034)
    q=V((0,.554,-2.18))
    rod('acetal',q-Z*.017,q+Z*.025,.206,42,.004)
    ring('bay',q+Z*.034,Z,.194,.012,48,7)
    for i in range(8):
        a=X*cos(i*tau/8)+Y*sin(i*tau/8)
        b=Z.cross(a)
        pad('bay',q+Z*.026+a*.107+b*.03,.154,.084,.011,.023,.003,a,b)
    rod('frame',q,q+Z*.054,.077,22,.004)
    hose([(-.148,.868,-1.969),(-.15,.839,-2.032),(-.188,.804,-2.099),
          (-.306,.793,-2.127),(-.332,.766,-2.183),(-.328,.715,-2.24)],.026)
    hose([(.171,.767,-2.284),(.354,.74,-2.283),(.373,.661,-2.071),(.335,.682,-1.616)],.012)
    hose([(.319,.479,-2.257),(.297,.457,-2.173),(.28,.406,-1.992),(.246,.481,-1.902)],.021)
    section('Expansion tank')
    center=V((.191,.765,-2.122))
    pad('milky',center-Y*.016,.199,.109,.132,.027,.012)
    pad('bay',center+Y*.021,.206,.091,.133,.034,.011)
    pad('seal',center-Y*.011,.207,.013,.139,.006,.002)
    cap_top(center+X*.035+Y*.068,.032)
    hose([(0,.73,-2.225),(.047,.83,-2.173),(.168,.837,-2.17)],.006,'seal')

def power():
    section('Battery  /  insulated tie-down & terminals')
    c=V((.523,.686,-2.093))
    pad('frame',c-Y*.101,.293,.252,.022,.026,.003,X,Z)
    pad('bay',c,.259,.195,.219,.012,.005)
    pad('acetal',c+Y*.073,.271,.024,.228,.007,.004)
    for s in sides:
        pad('cold',c+X*s*.059+Y*.101,.097,.126,.009,.006,.002,X,Z)
        q=c+X*.101*s+Y*.096+Z*.044
        rod('lead',q,q+Y*.023,.016,16,.004)
        rod('faded',q+Y*.013,q+Y*.03,.012,6,.002)
        fastener(q+Y*.03,Y,.007,False)
        path('belt' if s<0 else 'seal',[q+Y*.015,q+Y*.022+Z*.038,q+Y*.061+Z*.139,
            q+Y*.113+Z*.179,q-X*.062+Y*.135+Z*.288],.0097,.026,10)
        for j in range(3):
            pad('cover',c+Y*.106+X*.064*s+Z*(-.039+.032*j),.039,.021,.004,.003,.001,X,Z)
    pad('frame',c+Y*.112,.036,.254,.016,.006,.002,X,Z)
    for j in sides:
        q=c+Z*.119*j
        rod('zinc',q-Y*.114,q+Y*.119,.005,10)
        fastener(q+Y*.122,Y,.008,True,'faded')
    for s,z in [(1,-1.878),(-1,-1.575)]:
        # Relay boxes, fuse latches and weatherproof connector.
        p=V((s*.553,.836 if s>0 else .906,z))
        pad('bay',p,.156,.114,.172,.019,.006)
        for h,mat in [(.049,'anodized'),(.063,'cover'),(.072,'acetal')]:
            pad(mat,p+Y*h,.164-h*.19,.18-h*.18,.019,.014,.004,X,Z)
        for i in sides:
            pad('seal',p+X*i*.077,.019,.061,.048,.004,.001)
            pad('anodized',p-X*s*.084+Z*i*.044,.045,.031,.042,.004,.001)
        hose([p-X*s*.084,p-X*s*.139+Z*.007,p-X*s*.151+Z*.154,p-X*s*.149-Y*.108+Z*.193],.009,'seal',True,True)
        path('frame',[p-Y*.036,p-Y*.122,p-X*s*.176-Y*.271],.018,.027,8)
    section('Intake  /  air filter housing')
    c=V((-.497,.725,-2.09))
    v=(Z*.974-X*.227).normalized()
    u=Y.cross(v)
    pad('bay',c,.207,.16,.237,.014,.008,u,Y)
    pad('frame',c-Y*.014,.211,.245,.022,.018,.004,u,v)
    row=rectangle(.213,.238,.022,5)
    grid('cover',[[c+(u*x+v*z)*k+Y*h for x,z in row+row[:1]]for k,h in
         [(1,.008),(1,.018),(.856,.073),(.812,.081),(.759,.085),(.01,.093)]],Y,close=True)
    for s in sides:
        for j in [-1,1]:
            path('satin',[c+X*s*.093+v*.074*j+Y*y+u*(s*x) for x,y in
                [(.008,-.038),(.019,-.013),(.017,.031),(-.002,.04)]],.0036,.008,6)
        path('frame',[c-Y*.048,c+Z*.036*s-Y*.151,c+Z*.035*s+X*.107-Y*.272],.019,.031,9)
    hose([(-.446,.788,-2.092),(-.483,.803,-2.141),(-.552,.782,-2.109),(-.557,.678,-2.061)],
         .006,'seal')

def fluid():
    section('Hydraulics  /  booster and master cylinder')
    c=V((-.402,.747,-1.308))
    lathe('bay',c,-Z,[(-.057,.097),(-.036,.13),(-.026,.138),(.016,.144),
            (.025,.147),(.033,.146),(.059,.121),(.077,.078),(.083,.039)],32,True)
    ring('frame',c-Z*.024,Z,.147,.007,32,7)
    path('frame',[c,c+Y*.024+Z*.034,c-Y*.307+Z*.029],.028,.047,12)
    rod('cast',c-Z*.041,c-Z*.185,.035,20,.003)
    pad('cast',c-Z*.123+Y*.012,.071,.089,.121,.014,.004)
    p=c-Z*.124+Y*.092
    pad('milky',p,.087,.09,.121,.022,.008)
    pad('cream',p+Y*.012,.091,.124,.013,.019,.003,X,Z)
    cap_top(p+Y*.045,.031,None)
    for j in sides:
        q=c-Z*(.122+.041*j)
        rod('cast',q,q+X*.083,.016,12,.002)
        fastener(q+X*.084,X,.009,True,'faded')
        hose([q+X*.086,q+X*.126+Y*.009,q+X*.114-Y*.158,q+X*.116-Y*.237+Z*.169],
             .0044,'satin',False)
    for x,y,z,r,mat,mark in [(-.274,.71,-1.976,.046,'milky','oil'),
                                (.372,.756,-1.57,.047,'frame',None)]:
        q=V((x,y,z))
        lathe(mat,q,Y,[(-.096,r*.9),(-.086,r),(.053,r),(.069,r*.947),(.082,r*.557)],20,True)
        rod('bay',q+Y*.04,q+Y*.075,r*1.028,20,.003)
        cap_top(q+Y*.076,r*.632,mark)
        ring('seal',q,Y,r,.005,20,6)
        hose([q,q+X*.083,q+X*.083-Y*.23],.007,'lead')
    p=V((.459,.741,-1.387))
    rod('frame',p,p+Z*.122,.112,25,.009)
    rod('bay',p-Z*.043,p,.083,22,.011)
    ring('anodized',p,Z,.098,.009,22,6)
    pad('lead',p-Z*.032,.101,.073,.031,.007,.003)
    for x in [-.045,.045]:fastener(p+X*x-Z*.049,-Z,.007,True,'faded')
    path('frame',[p,p-Y*.089,p-X*.085-Y*.26],.022,.038,10)
    for j,mat in enumerate(['lead','amber','belt']):
        hose([(x,.752+j*.007,z)for x,z in [(.443,-1.441),(.516,-1.457),(.54,-1.561),(.563,-1.637)]],
             .0031,mat,False)

def plumbing():
    section('Harness  /  engine management')
    for s in sides:
        hose([(s*x,y,z) for x,y,z in [(.157,.766,-2.001),(.286,.865,-1.914),
             (.303,.869,-1.758),(.29,.858,-1.534),(.233,.854,-1.363),(.034,.926,-1.302),(.034,.926,-1.175)]],.014,'seal',True,True)
        for z in [-1.513,-1.69,-1.801]:
            rod('satin',(s*.3,.863,z-.006),(s*.3,.863,z+.006),.018,14,.001)
            hose([(s*.304,.859,z),(s*.36,.847,z-.01),(s*.397,.731,z-.013)],.0065,'seal')
        hose([(s*x,y,z) for x,y,z in [(.343,.667,-1.916),(.406,.824,-1.815),(.45,.88,-1.69),
               (.501,.914,-1.425),(.45,.934,-1.31),(.192,.934,-1.31),(.081,.877,-1.346),(.084,.83,-1.417)]],.01,'bay',True,True)
        for k,x in enumerate([.553,.603]):
            hose([(x*s,.737,-1.993),(x*s,.796,-1.928),(x*s,.887,-1.703),(x*s,.857,-1.478),
                  ((x-.018)*s,.85-k*.031,-1.299),(.448*s,.798,-1.31)],.011 if k else .007,'bay',True)
            pad('bay',(s*x,.863,-1.754),.031,.036,.069,.007,.002)
            pad('satin',(s*x,.865,-1.746),.033,.037,.009,.004,.001)
    for k in range(3):
        new_z=-1.281-.017*k
        hose([(-.529,.736,new_z),(-.346,.903,new_z),(-.266,.934,new_z),(.092,.933,new_z),
              (.311,.92,new_z),(.39,.801,new_z)],.007 if k else .012,'bay',True,k==0)
        for x in [.147,.024,-.204]:
            pad('anodized',(x,.934,new_z),.031,.031,.026,.004,.002)
    q=V((.233,.732,-1.42))
    rod('cast',q-X*.082,q+X*.087,.081,24,.005)
    rod('gunmetal',q+X*.085,q+X*.165,.068,24,.008)
    for t in [-.047,.024,.073]:
        ring('satin',q+X*t,X,.081,.005,22,6)
    for k in [-.027,0,.027]:
        hose([q+Y*k+X*.156,q+Y*k+X*.181-Z*.061,q+Y*(.033+k)+X*.169-Z*.147],.006,'satin',False)
    hose([(.25,.78,-1.844),(.313,.822,-1.81),(.337,.866,-1.726),(.375,.864,-1.614),
            (.363,.796,-1.567)],.018,'bay',True,True)
    hose([(.39,.811,-1.623),(.39,.853,-1.669),(.385,.795,-1.88),(.356,.768,-1.955)],.008,'satin')
    hose([(-.381,.812,-1.988),(-.309,.851,-1.88),(-.351,.857,-1.638),(-.303,.849,-1.517)],.009,'seal',True,True)

def auxiliaries():
    """Wiring blisters on the wheelhouses, brake servo and service hardware."""
    section('Junction block  /  carbon seals and zinc catches')
    for s,z in [(1,-1.878),(-1,-1.575)]:
        p=V((s*.553,.836 if s>0 else .906,z))
        # Stamped rim, split catches and bracket on either side of the lid.
        rim=rectangle(.129,.144,.013,4)
        trim('cold',[p+X*x+Y*.081+Z*t for x,t in rim],Y,.0014,.0019,5,True)
        for k in sides:
            q=p+X*.076*k
            pad('cold',q+Y*.027,.014,.059,.033,.003,.001)
            pad('bay',q+Y*.057,.02,.015,.033,.003,.001)
            rod('lead',q+Y*.059-Z*.014,q+Y*.059+Z*.014,.003,7)
            fastener(q+X*k*.015-Y*.012,Y,.007,True,'faded')
        q=p-Z*.111+X*s*.012
        pad('acetal',q,.069,.044,.056,.006,.003)
        pad('lead',q+Y*.016,.031,.014,.042,.004,.002)
        for d in [-.012,.012]:
            trim('cold',[q+X*d+Y*.024+Z*k for k in [-.017,.017]],Y,.0008,.0015,5)
        hose([q,q-X*s*.081-Y*.007,q-X*s*.119-Y*.013-Z*.063,
              q-X*s*.166-Y*.08-Z*.081],.009,'bay',True,True)
    section('Power distribution  /  loom clamps and grounding straps')
    for s in sides:
        # Both battery leads terminate on the junction block / frame lug.
        p=V((.461+.101*s,.917,-1.761))
        pad('acetal',p,.04,.033,.042,.007,.002)
        ring('gunmetal',p,Y,.014,.003,10,5)
        fastener(p+Y*.017,Y,.007,True,'faded')
        hose([p,p-Y*.054,p-X*s*.021-Y*.108,p-X*s*.038-Y*.25],.012,'seal',False,True)
        # The bulkhead grommets carry the two conduits into the cab.
        q=V((s*.034,.926,-1.222))
        rod('seal',q-Z*.015,q+Z*.052,.03,14,.003)
        ring('lead',q-Z*.012,Z,.026,.0026,16,6)
    # Captive ribbed boot over the header harness junction.
    c=V((0,.876,-1.331))
    pad('frame',c,.161,.074,.069,.014,.004)
    pad('bay',c+Z*.047,.179,.089,.032,.014,.004)
    for i in range(7):
        pad('acetal',c+X*.014*(i-3),.007,.076,.074,.002,.001)
    for s in sides:
        fastener(c+X*.061*s-Z*.035,-Z,.006,True,'faded')
    p=V((-.59,.886,-1.671))
    pad('acetal',p,.084,.043,.061,.009,.002)
    for k in sides:
        rod('lead',p+X*k*.024,p+X*k*.024+Z*.044,.008,9,.001)
        fastener(p+X*k*.027+Y*.022,Y,.006,True,'zinc')
    for s in sides:
        # Harness pressed to the top of the wheelhouse and returning to
        # the bulkhead. Leave the outboard lip of the apron accessible.
        p=V((s*.577,.889,-1.754))
        if s==1:
            pad('acetal',p,.084,.046,.065,.009,.002)
            pad('frame',p+Y*.012,.092,.063,.009,.004,.001,X,Z)
            pad('cold',p+Y*.022,.026,.053,.009,.003,.001,X,Z)
        for i,x in enumerate([.493,.615]):
            hose([(s*r,h,z)for r,h,z in [(x,.858,-1.781),(x-.019,.905,-1.736),
                (x+.018,.91,-1.684),(.632,.9,-1.672),(.661,.878,-1.598),
                (.652,.852,-1.433),(.598,.811,-1.326),(.549,.821,-1.291)]],
                .0086 if i else .0062,'seal',True,i==1)
        for x,z in [(.464,-1.692),(.637,-1.774),(.637,-1.626)]:
            b=V((s*x,.873,z))
            rod('frame',b-Y*.029,b+Y*.017,.022,16,.004)
            ring('anodized',b+Y*.009,Y,.022,.003,14,5)
            fastener(b+Y*.017,Y,.006,True,'faded')
    # Forward return, expansion tank vent and a banded hydraulic line.
    hose([(.38,.762,-1.572),(.399,.831,-1.606),(.396,.893,-1.624),(.382,.916,-1.703),
          (.362,.89,-1.833),(.334,.88,-1.964),(.348,.822,-2.095),(.313,.8,-2.104),
          (.282,.794,-2.107)],.007,'lead',True)
    for z,y,x in [(-1.686,.911,.386),(-1.871,.887,.354),(-1.928,.883,.342)]:
        rod('zinc',(x,y,z-.014),(x-.004,y,z+.014),.0105,8,.002)
    # Alternator regulator plug and weather boot on the air flow sensor.
    q=V((-.442,.828,-1.954))
    pad('acetal',q,.051,.033,.044,.006,.002)
    pad('cold',q+Y*.019,.042,.011,.016,.004,.002)
    for i,mat in enumerate(['belt','cold','faded']):
        hose([q+X*(.012-.009*i),q+Y*.005+X*(.018-i*.008)+Z*.046,
              q+X*.025+Z*.081-Y*.026],.0026,mat,False)
    hose([q+X*.026+Z*.072-Y*.021,(-.404,.783,-1.813),
          (-.421,.847,-1.709),(-.455,.843,-1.621)],.009,'seal',True,True)
    section('Vacuum fittings, brake and fuel supply')
    c=V((-.391,.724,-1.507))
    rod('cast',c,c-Z*.076,.025,15,.004)
    rod('zinc',c-Z*.056,c-Z*.083,.02,8,.002)
    rod('lead',c-Z*.082,c-Z*.111,.014,14,.002)
    pad('blue',c-Z*.11,.026,.033,.039,.006,.002)
    hose([c-Z*.115,c-Z*.139-Y*.032,c-Z*.213-Y*.033,c-Z*.253+X*.045-Y*.103],.007,'seal')
    for i in range(2):
        h=.759+i*.026
        p=V((-.358,h,-1.429-.047*i))
        hose([p,p+X*.035,p+X*.056+Y*.042,p+X*.092+Y*.034,
              p+X*.104+Y*.147,p+X*.119+Y*.164+Z*.083,p+X*.164+Y*.145+Z*.174,p+X*.174+Y*.127+Z*.303],
             .0037,'satin' if i else 'lead')
    # Lines on top of the compressor, with crimped hoses and inspection tag.
    p=V((.28,.836,-1.414))
    pad('cast',p,.113,.046,.069,.012,.005)
    pad('anodized',p+Y*.022,.047,.008,.031,.004,.001)
    pad('cream',p+Y*.026,.042,.002,.024,.003,.0005)
    for k in range(7):
        pad('seal',p+Y*.027+X*.004*(k-3),.0014,.0006,.017)
    for s in sides:
        q=p+X*.049*s
        fastener(q+Y*.019,Y,.0058,True,'faded')
        rod('satin',q-Z*.02,q-Z*.058,.014,8,.001)
        hose([q-Z*.057,q-Z*.096+Y*.009,q-Z*.132+Y*.022,
              q-Z*.144+X*.044+Y*.008,q-Z*.162+X*.06-Y*.028],.008,'bay')
    section('Intake stay and spark plug retainers')
    for s in sides:
        for i in range(4):
            c=V((s*(.244+.018*(i==0)),.828,-1.871+i*.128))
            pad('acetal',c,.066,.042,.049,.014,.004)
            pad('lead',c+Y*.009+X*s*.028,.043,.028,.021,.004,.002)
            fastener(c+Y*.022+X*s*.018,Y,.007,True,'faded')
            hose([c+X*s*.042,c+X*s*.061+Y*.02,c+X*s*.054+Y*.039+Z*.027],
                .0041,'seal',False)

def aprons():
    asset('shell')
    section('Apron and firewall')
    pad('jamb',(0,.701,-1.132),1.622,.643,.046,.081,.009)
    pad('foam',(0,.691,-1.165),1.354,.614,.021,.038,.006)
    pad('bay',(0,.996,-1.189),1.314,.063,.122,.018,.004)
    cowl=V((0,.977,-1.238))
    for x in [-.51,-.242,.242,.51]:
        p=cowl+X*x
        pad('socket',p,.203,.065,.028,.01,.002)
        for i in range(15):
            rail('lead',[p+V((-.093+.0133*i,h,-.015))for h in [-.03,.029]],.0017,5)
        for h in [-.015,.0,.015]:
            rail('lead',[p+V((d,h,-.015))for d in [-.098,.098]],.0016,5)
    trim('seal',[cowl+X*t-Z*.016-Y*.035 for t in sample(-.657,.657,8)],Y,.007,.011,8)
    path('seal',[(-.682,.912,-1.228),(-.656,.991,-1.262),(0,1.017,-1.298),(.656,.991,-1.262),
        (.682,.912,-1.228)],.014,.057,10)
    for s in sides:
        # Follow the full arch into the firewall. The engine-side
        # stamping stays above the curved felt liner at both shoulders.
        section('Apron and firewall')
        yy=[]
        for z in sample(-2.314,-1.222,51):
            h=surface(s,(z+2.403)/1.273,True)
            y=.458+.398*ramp(-2.033,-1.799,z)*ramp(-1.141,-1.403,z)
            crown=.366+.433*sqrt(max(0.,1.-((z-FRONT)/.418)**2))
            outer=max(y,crown+.059)
            x=abs(h.x)
            yy.append([V((s*r,a,z)) for r,a in [(.365,.332),(.417,.394),(.45,y-.082),
                  (.481,max(y-.015,crown+.069)),(.545,outer+.009), (x-.042,outer+.023),(x-.025,h.y-.108),
                  (x-.018,h.y-.076),(x+.039,h.y-.024)]])
        grid('bay',yy,Y-X*s,uv=lambda x,y,z:(z*3,(x+y)*3))
        trim('jamb',[row[-2]+.018*Y for row in yy],Y,.013,.02,6)
        trim('seal',[row[-2]+.035*Y for row in yy],Y,.007,.008,6)
        for j in [3,12,21,28,37,44]:
            q=yy[j][-2]+Y*.014-X*s*.012
            fastener(q,Y,.0071,True,'zinc')
        section('Hood hinge bracket')
        pad('frame',(s*.686,.946,-1.291),.067,.056,.147,.019,.003)
        q=HOOD_PIN+X*(s*.704)
        pad('jamb',(s*.704,.982,-1.166),.2,.041,.059,.012,.003,Z,Y)
        pad('frame',(s*.704,1.012,-1.067),.047,.091,.054,.013,.003,Z,Y)
        deck_pin(q,-Z)
        for n in [.02,-.012]:
            fastener((s*.691,.975,-1.293+n),Y,.009)
        asset('hood')
        section('Bonnet  /  swan neck and attachment shoe')
        deck_bearing(q)
        arc=edges([q-Y*.009,q-Y*.021,q-Y*.021-Z*.106,q-Y*.006-Z*.143,q-Y*.006-Z*.227],.018,6)
        trim('jamb',arc,X,.011,.009,10)
        trim('frame',[p-X*(s*.010) for p in arc],X,.0018,.005,8)
        pad('jamb',q-Z*.195+Y*.003,.047,.133,.019,.009,.002,X,Z)
        for z in [.155,.24]:fastener(q-Z*z-Y*.007,-Y,.0059,True,'zinc')
        asset('shell')
        section('Apron  /  mounts')
        for k in range(4):
            q=V((s*.594,.914-k*.026,-1.225))
            fastener(q,-Z,.006,False,'faded')
    section('Washer bottle')
    c=V((-.648,.735,-2.128))
    pad('milky',c,.081,.207,.162,.036,.011,n=6)
    rod('milky',c+Y*.072,c+Y*.116,.032,19,.003)
    cap_top(c+Y*.109,.033,'washer')
    section('Fan shroud  /  upper closure')
    pad('frame',(0,.764,-2.298),1.355,.093,.074,.016,.005,X,Z)
    pad('bay',(0,.807,-2.302),.798,.161,.044,.024,.009,X,Z,5)
    for s in sides:
        for x in [.076,.346,.502,.618]:
            fastener((s*x,.831 if x<.4 else .799,-2.351 if x<.4 else -2.305),Y,.012,True,'zinc' if x==.502 else 'acetal')
        pad('jamb',(s*.595,.692,-2.295),.107,.187,.045,.018,.008)
        pad('frame',(s*.561,.582,-2.306),.156,.279,.045,.013,.005)
    # Open receiver with two zinc guides. Do not fill the striker slot.
    pad('socket',(0,.831,-2.351),.169,.046,.014,.01,.002,X,Z)
    for s in sides:
        pad('lead',(s*.069,.835,-2.375),.035,.059,.019,.008,.002,X,Z)
        fastener((s*.069,.844,-2.385),Y,.005,True,'zinc')
    pad('socket',(0,.843,-2.357),.082,.031,.01,.004,.001,X,Z)
    path('anodized',[(-.021,.836,-2.365),(.011,.856,-2.328),(.023,.847,-2.357)],.007,.013,8)

def build():
    asset('chassis')
    cover()
    cooler()
    power()
    fluid()
    plumbing()
    auxiliaries()
    aprons()
