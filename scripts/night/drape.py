"""Physical cloth rest poses for the berth. Background Blender only.
Cache only the final points in tenths of a millimetre. The runtime needs
neither a solver nor a DCC installation. Z-up solver, Y-up game.
"""
import bpy
import numpy as np
from math import cos,sin,pi,exp
import struct
import sys
from pathlib import Path

assert bpy.app.background
bpy.ops.wm.read_factory_settings(use_empty=True)
scene=bpy.context.scene
scene.render.fps=30
scene.frame_end=90
out=Path(sys.argv[sys.argv.index('--')+1])
out.mkdir(parents=True,exist_ok=True)


def freeze(obj,depth=.009,friction=4):
    obj.modifiers.new('Surface','COLLISION')
    obj.collision.thickness_outer=depth
    obj.collision.cloth_friction=friction


def obstacle(point,side,r):
    bpy.ops.mesh.primitive_cube_add(location=point)
    obj=bpy.context.object
    obj.dimensions=side
    bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
    m=obj.modifiers.new('Radius','BEVEL')
    m.width=r
    m.segments=5
    bpy.ops.object.modifier_apply(modifier=m.name)
    freeze(obj)


def drape(name,w,h,pose,frames,bend,extra,thick,pad=False):
    scene.frame_set(1)
    points=[pose(i/w,j/h) for j in range(h+1) for i in range(w+1)]
    faces=[]
    for j in range(h):
        for i in range(w):
            k=i+j*(w+1)
            faces.append((k,k+1,k+w+2,k+w+1))
    if pad:
        L=len(points)
        points.extend([pose(i/w,j/h,-1) for j in range(h+1) for i in range(w+1)])
        faces.extend([tuple(L+v for v in reversed(face)) for face in faces])
        loop=list(range(w))+[(w+1)*j+w for j in range(h)]
        loop.extend([L-1-i for i in range(w)])
        loop.extend([(w+1)*j for j in range(h,0,-1)])
        faces.extend((b,a,a+L,b+L) for a,b in zip(loop,loop[1:]+[loop[0]]))
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(points,[],faces)
    mesh.update()
    cloth=bpy.data.objects.new(name,mesh)
    scene.collection.objects.link(cloth)
    bpy.context.view_layer.objects.active=cloth
    cloth.select_set(True)
    m=cloth.modifiers.new('Settle','CLOTH')
    s=m.settings
    s.quality=10 if name=='duvet' else 7
    if name=='cover':
        # A strip under the pillows holds the throw on the mattress.
        pins=cloth.vertex_groups.new(name='Tucked edge')
        pins.add([j*(w+1)+w for j in range(12,h-11)],1.0,'REPLACE')
        s.vertex_group_mass=pins.name
    elif name=='duvet':
        pins=cloth.vertex_groups.new(name='Tucked corner')
        pins.add([j*(w+1)+w-9 for j in range(42,53)],1.,'REPLACE')
        pins.add([29*(w+1)+22,26*(w+1)+36],.769,'REPLACE')
        s.vertex_group_mass=pins.name
    s.mass=.24 if name=='cover' else .054
    s.air_damping=1.15 if name=='cover' else 1.25
    s.tension_stiffness=34 if name=='cover' else 19
    s.compression_stiffness=26
    s.shear_stiffness=9 if name=='cover' else 6
    s.bending_stiffness=bend
    s.bending_damping=1.18 if name=='duvet' else .81
    s.shrink_min=-extra
    c=m.collision_settings
    c.collision_quality=7 if name=='duvet' else 4
    c.distance_min=thick
    c.friction=3.2
    c.use_self_collision=True
    c.self_distance_min=thick*(1.42 if name=='cover' else .79)
    c.self_friction=4.6
    if pad:
        s.use_pressure=True
        s.uniform_pressure_force=8.7
        s.use_pressure_volume=True
        s.target_volume=.033
        s.pressure_factor=1
        s.mass=.099
        s.air_damping=2.21
        s.shear_stiffness=7
        s.tension_stiffness=40
        s.compression_stiffness=31
        c.use_self_collision=False
    m.point_cache.frame_end=frames
    for frame in range(1,frames+1):
        scene.frame_set(frame)
        dg=bpy.context.evaluated_depsgraph_get()
        evaluated=cloth.evaluated_get(dg).data
        if frame%15==0 or frame==frames:
            data=np.empty(len(points)*3,dtype=np.float32)
            evaluated.vertices.foreach_get('co',data)
            data=data.reshape(-1,3)[:,[0,2,1]]
            data[:,2]*=-1
            print(name,frame,np.min(data,axis=0),np.max(data,axis=0),flush=True)
            assert np.isfinite(data).all() and abs(data).max()<2.03
    payload=struct.pack('<HH',w,h)+np.rint(data*10000).astype('<i2').tobytes()
    (out/(name+'.bin')).write_bytes(payload)
    bpy.ops.object.modifier_apply(modifier=m.name)
    freeze(cloth,.009,6)


if 'towel' in sys.argv:
    # An abandoned towel. Gather the long edge and release one side first.
    obstacle((0,0,-.046),(5,5,.091),.003)
    def towel(u,v):
        x,y=(u-.5),(v-.5)
        a=11.96*x+2.51*y+.5*sin(8*y)
        b=19.3*y-1.63*x+.45*cos(18*x)
        z=.152+.047*cos(a)+.034*sin(b)+.01*cos(26*x+8*y)+x*.059
        return x*(.561+.058*sin(6*y))+.126*y+.047*sin(8*y), y*.541+.043*cos(6*x),z
    drape('towel',36,42,towel,51,.116,.213,.0054)
    sys.exit(0)

obstacle((0,0,.419),(2.234,1.478,.25),.095)
obstacle((0,0,.142),(2.23,1.456,.284),.032)
obstacle((-1.397,-.036,.143),(.462,1.765,.286),.017)
obstacle((0,0,-.046),(5,5,.091),.003)
obstacle((0,1.427,1.514),(3.8,.06,3.38),.023)
obstacle((1.195,0,1.22),(.052,2.83,2.746),.008)


def cover(u,v):
    x=-1.367+2.008*u+.022*sin(7*v)
    y=-.993+1.919*v+.053*sin(7*u+.2)
    z=.695+.015*sin(u*23+v*7)+.008*sin(26*v+sin(14*u))+.05*(v-.5)
    return x,y,z+(0.569-z)*max(0,(u-.856)/.144)**2


def duvet(u,v):
    x=-1.046+1.681*u+.161*sin(5*v+.62)*(1-u)+.022*cos(22*v)
    y=-.981+1.755*v+.166*sin(6.82*u-2.26)+.022*cos(17*u)
    # Compression along two diagonals and an irregular turned-back top seam.
    z=.695+.066*sin(15*u+3*v+.941*sin(14*v))+.026*sin(v*14+cos(12*u))
    if u>.877:
        a=(u-.877)*pi/.123
        x+=.053*sin(a)-1.884*(u-.877)
        z+=.052*(1-cos(a))
    z+=.056
    z+=(.608-z)*exp(-((u-.857)/.124)**2)
    return x,y,z


def pillow(side):
    def at(u,v,s=1):
        x,y=(2*u-1),(2*v-1)
        a=side*.061
        dx,dy=.245*x,.34*y
        z=.705+.006*sin(24*u+6*v)*abs(y)**3+.013*x*y+.013*cos(7*v+side)
        puff=max(0,(1.-x**2)*(1.-y**2))**.56
        z+=s*(.006+.072*puff)+.004*cos(27*v+7*x)*abs(x)
        return .841+dx*cos(a)-dy*sin(a),side*.357+dx*sin(a)+dy*cos(a),z
    return at


if 'pillows' not in sys.argv:
    drape('cover',61,64,cover,56,.31,.019,.007)
    drape('duvet',63,69,duvet,50,.66,.014,.008)
if 'quilts' not in sys.argv:
    drape('left',27,38,pillow(1),42,.38,.02,.005,True)
    drape('right',27,38,pillow(-1),42,.38,.03,.005,True)
