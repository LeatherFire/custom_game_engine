"""Moving components in local +Y. The installer and Blender share one set
of chassis and upright mounting points. No baked steering or wheel angles.
"""
from tools import *
from export import HEIGHT

front=-1.47
rear=1.375
axles=(front,rear)
half_track=.962
radius=.472
arm_length=.68
spring_length=.745

def eye(point,r=.032,metal='cast'):
    rod(metal,point-Z*r,point+Z*r,r,16,.003)
    for s in sides:
        p=point+s*Z*r
        rod("rubber",p-s*Z*.001,p+s*Z*.004,r*.71,12)
        fastener(p+s*Z*.004,s*Z,r*.388,False)

def wishbone(low):
    asset("kora-lower" if low else "kora-upper")
    section("Boxed trailing arm" if low else "Upper wishbone")
    thick=.028 if low else .021
    eye(O,.035 if low else .027)
    eye(Y*arm_length,.029 if low else .024)
    lathe("cast" if low else "gunmetal",O,Y,[(.01,thick),(.046,thick*1.18),
          (.077,thick*1.17),(.119,thick),(.492,thick),(.553,thick*1.15),
          (.594,thick*1.21),(.615,thick*.91),(.654,thick*.8)],12)
    for y in [.081,.512]:
        ring("inox",Y*y,Y,thick*1.048,.0022,12,5)
    lathe("pvd",O,Y,[(.58,.027),(.606,.026),(.61,.021),(.657,.019)],8)
    rod("inox",Y*.594,Y*.615,.028,6,.002)
    if low:
        pad("titanium",V((-.009,.304,0)),.043,.483,.046,.014,.005)
        for s in sides:
            p=s*Z*.023
            strip=plane(p,X,Y,s*Z)
            shape=[(-.018,.09),(.003,.12),(.003,.486),(-.019,.532)]
            mould("cast",rounded(shape,.008,1),strip,.0018,.0004,out=s*Z)

def halfshaft():
    asset("kora-cv")
    section("Drive shaft  /  plunge joints")
    d=.64
    rod("titanium",O,Y*d,.022,14)
    for a,b in [(O,Y),(d*Y,-Y)]:
        lathe("gunmetal",a,b,[(0,.054),(.008,.067),(.039,.068),(.061,.054)],16,caps=True)
        for i in range(6):
            x=.048+i*.018
            r=.06-i*.0052
            lathe("rubber",a,b,[(x,r-.011),(x+.006,r),(x+.011,r),(x+.018,r-.014)],16)
        for x,r in [(.041,.065),(.155,.027)]:
            rod("inox",a+b*x,a+b*(x+.008),r,18)
    rod("pvd",Y*.222,Y*.282,.024,14)
    rod("lava",Y*.227,Y*.233,.025,14)

def tie():
    asset("kora-toe")
    section("Steering rack")
    eye(O,.021)
    eye(Y*.66,.019)
    rod("inox",O,Y*.66,.011,10)
    rod("gunmetal",Y*.066,Y*.478,.017,12)
    for i in range(6):
        r=.026-.0014*i
        ring("rubber",Y*(.026+i*.016),Y,r,.009,12,5)
    for h in [.454,.537,.612]:
        rod("cast",Y*h,Y*(h+.024),.016,6,.002)

def shock():
    asset("kora-damper")
    section("Monotube body")
    eye(O,.033)
    lathe("gunmetal",O,Y,[(0,.022),(.053,.024),(.079,.042),(.108,.043),(.118,.03),
        (.449,.03),(.514,.033),(.548,.032),(.558,.026)],20,True)
    for h,r,t,c in [(.084,.054,.025,"pvd"),(.111,.054,.009,"inox"),
                    (.125,.034,.087,"titanium"),(.271,.033,.05,"cast"),
                    (.398,.034,.016,"lava"),(.422,.035,.023,"pvd"),(.515,.036,.017,"titanium")]:
        rod(c,Y*h,Y*(h+t),r,20,.002)
    for i in range(7):
        ring("cast",Y*(.133+i*.009),Y,.033,.0018,16,4)
    section("Remote reservoir")
    p=V((.079,.096,0))
    lathe("inox",p,Y,[(0,.021),(.006,.028),(.014,.029),(.228,.029),
        (.231,.032),(.247,.03),(.255,.023)],18,True)
    for h in [.04,.188]:
        rod("pvd",p+Y*h,p+Y*(h+.021),.032,14)
        rod("gunmetal",p+Y*(h+.01),Y*(h+.106),.014)
    rod("copper",p+Y*.255,p+Y*.27,.011,6)
    path("rubber",[p,p-Y*.03,p-Y*.052-X*.046,O+Y*.039],.008,.026)
    asset("kora-piston")
    section("Polished ram")
    eye(O,.031)
    lathe("piston",O,Y,[(0,.025),(.043,.027),(.06,.017),(.55,.017),(.555,.015)],16,True)
    rod("pvd",Y*.052,Y*.081,.041,18,.003)
    rod("titanium",Y*.077,Y*.092,.046,18,.003)
    lathe("rubber",O,Y,[(.092,.023),(.1,.026),(.115,.027),(.119,.022),
        (.121,.026),(.136,.026),(.142,.024),(.146,.019)],16,True)
    asset("kora-spring")
    section("Variable pitch coil")
    coil=[]
    for t in np.linspace(0,1,165):
        a=9*tau*t
        h=.097+(.745-.175)*(t-.033*sin(tau*t*2))
        coil.append(V((.048*cos(a),h,.048*sin(a))))
    rail("coil",coil,.0095,8)
    for y in [.095,.645]:
        lathe("gunmetal",O,Y,[(y-.015,.04),(y-.012,.059),(y+.005,.058),(y+.008,.041)],20,True)

def points(axle,side):
    z=axles[axle]
    s=side
    sign=-1 if axle==0 else 1
    links=[]
    def make(name,a,b,length=1,mount='span',steer=False,roll=0):
        def xyz(x): return [round(v,6) for v in x]
        data={'model':'assets/vehicles/kora-'+name+'.glb',
              'chassis':xyz((s*a[0],a[1]-HEIGHT,z+a[2])),'hub':xyz((s*b[0],b[1],b[2]))}
        if length!=1: data['length']=length
        if mount!='span': data['mount']=mount
        if steer: data['steer']=True
        if roll: data['rollDeg']=roll
        links.append(data)
    for d in sides:
        make('lower',(.208,.362,d*(.113 if d==sign else .158)),(-.2,-.124,d*.015),arm_length,steer=True)
        make('upper',(.269,.661,d*.154),(-.201,.129,d*.018),arm_length,steer=True)
    make('cv',(.171,.488,0),(-.066,0,0),.64,steer=True)
    make('toe',(.202,.521,-sign*.249),(-.218,.035,-sign*.294),.66,steer=True)
    top=(.546,1.111,.182) if axle else (.465,1.044,-.301)
    base=(-.243,-.135,sign*.205)
    make('damper',top,base,mount='chassis',roll=-90,steer=not axle)
    make('piston',top,base,mount='hub',steer=not axle)
    make('spring',top,base,spring_length,steer=not axle)
    make('lower',(.193,.327,sign*.349),base,arm_length,steer=not axle)
    return {'center':[s*half_track,-.34,z],'radius':radius,'width':.358,'flip':s>0,
            'axle':axle,'upright':'assets/vehicles/kora-upright'+('-alt' if s!=sign else '')+'.glb',
            'links':links}

def build():
    wishbone(True)
    wishbone(False)
    halfshaft()
    tie()
    shock()
    return [points(i,s) for i in range(2) for s in sides]
