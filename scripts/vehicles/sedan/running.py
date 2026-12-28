"""Link models, pivots and rig transforms shared by the rolling frame and Luma."""
from layout import *
from pathlib import Path
import mathutils

def resource(name):
    return f'assets/vehicles/regent/{name}.glb'

def location(p):
    return [round(float(x),6) for x in p]

def corner(axle,s):
    z=AXLES[axle]
    links=[]
    def add(name,a,b,length=None,fixed=None,steer=True):
        d=dict(model=resource(name),chassis=location((s*a[0],a[1]-RIDE,z+a[2])),
               hub=location((s*b[0],b[1],b[2])))
        if fixed:d['mount']=fixed
        if length:d['length']=length
        if steer and not axle:d['steer']=True
        links.append(d)
    for j in sides:
        add('lower-arm',(.379,.274,.186*j),(-.134,-.109,.012*j),.312)
        add('upper-arm',(.391,.502,.139*j),(-.128,.112,.013*j),.304)
    # A triangulated lower arm has a second outboard eye for the coilover.
    top=(.466 if not axle else .482,.704,.036 if not axle else -.089)
    foot=(-.235,-.114,.056 if not axle else -.074)
    add('lower-arm',(.372,.268,.147 if not axle else -.186),foot,.312)
    add('spring',top,foot,.471)
    add('body-damper',top,foot,fixed='chassis')
    add('piston',top,foot,fixed='hub')
    add('rack',(.297,.382,.176),(-.141,-.008,.11),.395)
    if axle:add('axle',(.111,.371,0),(-.148,0,0),.557)
    return dict(center=location((s*HALF_TRACK,RADIUS-RIDE,z)),radius=RADIUS,width=WIDTH,
                model=resource('wheel'),upright=resource('hub' if s<0 else 'hub-right'),flip=s>0,axle=axle,links=links)

def wheel_sets():
    return [corner(i,s)for i in (0,1)for s in sides]

def pose(wheel,link,travel=0.,steer=0.):
    # Same basis as link_pose(). +Y follows the joint. Rims alone spin.
    a=V(link['chassis'])+Y*RIDE
    hub=V(wheel['center'])+Y*(RIDE+travel)
    yaw=mathutils.Matrix.Rotation(steer if link.get('steer') else 0.,3,'Y')
    b=hub+yaw@V(link['hub'])
    mount=link.get('mount','span')
    if mount=='hub':a,b=b,a
    y=(b-a).normalized()
    x=y.cross(Z).normalized()
    z=x.cross(y)
    scale=(b-a).length/link['length'] if mount=='span' else 1
    return Path(link['model']).stem,a,x,y,z,scale

def bushing(p,r,axis=Z):
    rod('frame',p-axis*r*.81,p+axis*r*.81,r,14,.002)
    rod('seal',p-axis*r*.86,p+axis*r*.86,r*.73,14,.001)
    rod('zinc',p-axis*r*.94,p+axis*r*.94,r*.381,12,.0013)
    fastener(p+axis*r*.91,axis,r*.286,False,'faded')

def arms():
    for model,length,r in [('lower-arm',.312,.023),('upper-arm',.304,.017),('rack',.395,.012)]:
        asset(model)
        section('Arm  /  end links' if model!='rack' else 'Toe link  /  barrel adjuster')
        bushing(O,r*1.36)
        bushing(Y*length,r*1.15,X)
        lathe('frame',O,Y,[(0,r),(.036,r*1.22),(.057,r*1.08),(.084,r*.85),
            (length*.72,r*.78),(length-.02,r*.91),(length,r*.93)],12,True)
        for d in [.04,length-.055]:
            ring('lead',Y*d,Y,r*.98,.0023,12,5)
        if model=='rack':
            rod('zinc',Y*.125,Y*.218,.0104,14)
            rod('faded',Y*.117,Y*.127,.016,6,.0015)
            for k in range(9):ring('seal',Y*(.051+k*.007),Y,.019-.00081*k,.0048,12,5)
    asset('axle')
    section('Rear axle  /  shaft, joint and concertina boots')
    lathe('anodized',O,Y,[(0,.068),(.037,.071),(.058,.061),(.105,.053),
           (.119,.035),(.14,.034),(.155,.029),(.42,.029),(.465,.044),(.558,.042)],24,True)
    for start,sign in [(.06,1),(.517,-1)]:
        for j in range(8):ring('seal',Y*(start+sign*j*.011),Y,.052-.0021*j,.0082,22,6)
        ring('satin',Y*start,Y,.058,.0024,22,6)
    for d in [.006,.032,.456,.548]:ring('frame',Y*d,Y,.071 if d<.1 else .044,.0042,22,6)
    asset('spring')
    section('Coil  /  ground ends')
    points=[(.058+.345*t)*Y+.047*(X*cos(t*14.5*pi)+Z*sin(t*14.5*pi))for t in sample(0,1,151)]
    rail('frame',points,.0096,8)
    for y in [.05,.411]:
        rod('frame',Y*(y-.009),Y*(y+.009),.061,24,.003)
        rod('lead',Y*(y-.011),Y*(y+.011),.051,24,.002)
    asset('body-damper')
    section('Damper  /  outer sleeve')
    bushing(O,.031)
    lathe('anodized',O,Y,[(.013,.021),(.048,.029),(.062,.03),(.242,.03),
          (.245,.031),(.254,.031),(.261,.026),(.263,.014)],22,True)
    for d in [.089,.217,.249,.261]:
        ring('lead',Y*d,Y,.029,.0028,20,5)
    asset('piston')
    section('Damper  /  polished piston and stop')
    bushing(O,.028)
    rod('piston',O,Y*.323,.013,18,.002)
    for d in [.049,.061,.073]:
        ring('rubber',Y*d,Y,.021,.008,16,6)

def supports():
    asset('chassis')
    section('Tower  /  gussets')
    for wheel in wheel_sets():
        center=V(wheel['center'])+Y*RIDE
        sign=1 if wheel['flip'] else -1
        for link in wheel['links']:
            a=V(link['chassis'])+Y*RIDE
            name=Path(link['model']).stem
            if name=='spring':
                for j in sides:
                    path('frame',[a,a+Z*.077*j-X*.058*sign,
                        a+Z*.129*j-X*.067*sign-Y*.226],.028,.053,10)
                pad('frame',a+Y*.024,.101,.139,.025,.022,.004,X,Z)
                rod('seal',a,a+Y*.049,.034,20,.002)
                fastener(a+Y*.052,Y,.015,True,'faded')
                continue
            if name not in ('upper-arm','lower-arm','rack'):continue
            for j in sides:
                pad('frame',a+Z*(j*.027)-X*sign*.019,.104,.088,.007,.019,.002)
            rod('zinc',a-Z*.04,a+Z*.04,.012,12,.002)
            fastener(a+Z*.041,Z,.011,True,'faded')
            if name=='lower-arm':
                pad('frame',a+Y*.049-X*sign*.03,.069,.116,.064,.009,.003)
            elif name=='upper-arm':
                pad('frame',a-Y*.053-X*sign*.035,.054,.159,.048,.008,.003)
        # Curved front rack and rear toe link supports.
        rod('anodized',(0,.382,center.z+.176),(sign*.348,.382,center.z+.176),.026,16,.003)
        pad('frame',(sign*.319,.392,center.z+.176),.063,.105,.086,.007,.002)
    # Additional halves on the knuckle move with steer, never with wheel spin.
    asset('hub')
    section('Knuckle  /  ball studs & toe lug')
    for y in [-.109,.112]:
        rod('cast',X*.107+Y*y,X*.154+Y*y,.024,16,.002)
    path('cast',[X*.107+Y*.023,X*.131+Y*.006+Z*.048,X*.141-Y*.008+Z*.11],
         .021,.013,10)

def build():
    arms()
    supports()
    # Right-hand upright retains a trailing calliper after the rim flip.
    asset('hub-right')
    for (name,mat),meshes in parts['hub'].items():
        section(name)
        for p,n,uv,f in meshes:
            emit(mat,p*[1,1,-1],n*[1,1,-1],uv,f[:,::-1])
