"""Editable Blender assembly and photo stage. Nothing from the stage is exported."""
from tools import *
from export import HEIGHT, maps, laminate
from paint import rgb,finishes
from pathlib import Path
import bpy
import mathutils
import tempfile

def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.unit_settings.system='METRIC'

def shader(name,maps=maps):
    if name in bpy.data.materials: return bpy.data.materials[name]
    color,metal,rough,*extra=finishes[name]
    m=bpy.data.materials.new(name)
    m.use_nodes=True
    nodes=m.node_tree.nodes
    links=m.node_tree.links
    p=nodes['Principled BSDF']
    p.inputs['Base Color'].default_value=rgb(color)+[1]
    p.inputs['Metallic'].default_value=metal
    p.inputs['Roughness'].default_value=rough
    m.diffuse_color=rgb(color)+[1]
    m.metallic=metal
    m.roughness=rough
    if 'clear' in extra:
        p.inputs['Coat Weight'].default_value=.84
        p.inputs['Coat Roughness'].default_value=.139
    if 'glass' in extra:
        p.inputs['IOR'].default_value=1.49
        # The laminate has two interfaces. Preserve access to the cockpit.
        p.inputs['Transmission Weight'].default_value=.25
        p.inputs['Alpha'].default_value=.125
        p.inputs['Base Color'].default_value=rgb('243441')+[1]
    if extra and isinstance(extra[0],tuple):
        p.inputs['Emission Color'].default_value=[*extra[0],1]
        p.inputs['Emission Strength'].default_value=0. if name=='reverse' else 4.
    for key,image in maps(name).items():
        tex=nodes.new('ShaderNodeTexImage')
        with tempfile.TemporaryDirectory() as tmp:
            f=Path(tmp)/(name+'-'+key+'.png')
            f.write_bytes(image)
            tex.image=bpy.data.images.load(str(f),check_existing=False)
            tex.image.pack()
            tex.image.filepath='//'+f.name
        if key=='normal':
            tex.location=(-710,-325)
            tex.image.colorspace_settings.name='Non-Color'
            n=nodes.new('ShaderNodeNormalMap')
            n.location=(-330,-255)
            links.new(tex.outputs['Color'],n.inputs['Color'])
            links.new(n.outputs[0],p.inputs['Normal'])
        elif key=='emission':
            tex.location=(-730,80)
            product=nodes.new('ShaderNodeVectorMath')
            product.operation='MULTIPLY'
            product.location=(-380,100)
            product.inputs[1].default_value=extra[0]
            links.new(tex.outputs['Color'],product.inputs[0])
            links.new(product.outputs['Vector'],p.inputs['Emission Color'])
        else:
            tex.location=(-520,390)
            links.new(tex.outputs['Color'],p.inputs['Base Color'])
            if 'holes' in extra: links.new(tex.outputs['Alpha'],p.inputs['Alpha'])
    return m

def coords(p):
    return V((p[0],-p[2],p[1]))

def section_mesh(key,chunks,resolve=shader):
    title,finish=key
    v,n,uv,f=merged(chunks)
    if 'glass' in finishes[finish][3:]: v,n,uv,f=laminate(v,n,uv,f)
    if finish=='carbon': uv*=9
    if finish=='weave': uv*=3
    if finish=='cast': uv*=2
    n=n[:,[0,2,1]]
    n[:,1]*=-1
    v=v[:,[0,2,1]]
    v[:,1]*=-1
    mesh=bpy.data.meshes.new(title+'  ·  '+finish)
    mesh.from_pydata(v.tolist(),[],f.tolist(),shade_flat=False)
    mesh.materials.append(resolve(finish))
    layer=mesh.uv_layers.new(name='Surface')
    uv[:,1]=1-uv[:,1]
    layer.data.foreach_set('uv',uv[f.ravel()].ravel())
    mesh.normals_split_custom_set_from_vertices(n.tolist())
    mesh.update()
    return mesh

def assemble(links,config):
    scene=bpy.context.scene
    data={name:[section_mesh(k,g) for k,g in source.items()] for name,source in parts.items()}
    def create(name,parent,base=O,matrix=None,rot=0.,scale=1.,label=None):
        if name not in data: return
        col=bpy.data.collections.new(label or name)
        parent.children.link(col)
        root=bpy.data.objects.new(label or name,None)
        col.objects.link(root)
        root.empty_display_type='PLAIN_AXES'
        root.empty_display_size=.066
        root.location=coords(base)
        if matrix is not None:
            root.rotation_mode='QUATERNION'
            root.rotation_quaternion=matrix.to_quaternion()
            root.scale.z=scale
        else:
            root.rotation_euler.z=rot
        for mesh in data[name]:
            obj=bpy.data.objects.new(mesh.name,mesh)
            col.objects.link(obj)
            obj.parent=root
    root=bpy.data.collections.new('KORA   /   T1')
    scene.collection.children.link(root)
    create('kora',root)
    for i,w in enumerate(links):
        side=1 if w['flip'] else -1
        hub=V(w['center'])+Y*HEIGHT
        rot=pi if side>0 else 0
        col=bpy.data.collections.new(('Front  ' if i<2 else 'Rear  ')+('R' if side>0 else 'L'))
        root.children.link(col)
        create('kora-wheel',col,hub,rot=rot)
        create(Path(w['upright']).stem,col,hub,rot=rot)
        for j,link in enumerate(w['links']):
            a=V(link['chassis'])+Y*HEIGHT
            b=hub+V(link['hub'])
            mode=link.get('mount','span')
            if mode=='hub': a,b=b,a
            arm=b-a
            y=arm.normalized()
            x=y.cross(Z).normalized()
            z=x.cross(y)
            m=mathutils.Matrix((coords(x),-coords(z),coords(y))).transposed()
            m=m@mathutils.Matrix.Rotation(radians(link.get('rollDeg',0)),3,'Z')
            length=arm.length/link.get('length',1) if mode=='span' else 1
            name=Path(link['model']).stem
            create(name,col,a,m,scale=length,label=f'{j+1:02}   {name[5:]}')
    if config.solo:
        for name in data:
            create(name,root,base=Y*.472 if name.startswith('kora-wheel') or name.endswith('-upright') else O)
    bpy.context.view_layer.update()

views={
    'front':((-4.85,1.64,-7.56),(0,.916,-.12),64),
    'back':((4.94,1.62,7.67),(0,.93,.09),65),
    'hero':((-5.23,2.38,-6.76),(0,.887,-.16),59),
    'profile':((-12.35,1.038,-.20),(0,.92,-.16),83),
    'rear':((0,1.006,7.94),(0,.94,.16),65),
    'nose':((0,1.074,-8.47),(0,.919,-.48),67),
    'top':((-3.3,6,-4),(0,.9,-.28),49),
    'tire':((-2.2,.688,-.791),(0,.475,0),54),
    'studs':((-1.386,.565,-.53),(-.1,.48,0),82),
    'detail':((-2.35,.663,3.48),(-.49,.662,1.418),68),
    'eye':((-2.583,1.419,-3.02),(-.62,1.02,-1.899),70),
    'tail':((1.148,1.6,3.751),(.08,1.121,1.86),61),
    'frontwheel':((-2.99,.69,-2.44),(-1.03,.53,-1.43),60),
    'cab':((-1.83,1.674,-.384),(-.1,1.22,.133),48),
    'shock':((-.78,.583,2.89),(-.58,.756,1.43),57),
}

def stage():
    s=bpy.context.scene
    s.render.engine='CYCLES'
    s.cycles.samples=32
    s.render.resolution_x=1920
    s.render.resolution_y=1080
    s.cycles.use_denoising=True
    s.cycles.max_bounces=5
    s.cycles.diffuse_bounces=2
    s.cycles.glossy_bounces=3
    s.cycles.transparent_max_bounces=6
    s.render.resolution_percentage=100
    s.render.image_settings.file_format='PNG'
    s.view_settings.view_transform='AgX'
    s.view_settings.look='AgX - Medium High Contrast'
    world=bpy.data.worlds.new('Neutral sweep')
    world.use_nodes=True
    world.node_tree.nodes['Background'].inputs[0].default_value=(.42,.433,.462,1)
    world.node_tree.nodes['Background'].inputs[1].default_value=.76
    s.world=world
    col=bpy.data.collections.new("Studio   /   not exported")
    s.collection.children.link(col)
    def item(name,data,pos):
        obj=bpy.data.objects.new(name,data)
        col.objects.link(obj)
        obj.location=coords(pos)
        return obj
    def light(name,p,target,u,v,w,c):
        m=bpy.data.lights.new(name,'AREA')
        m.shape='RECTANGLE'
        m.size=u
        m.size_y=v
        m.energy=w
        m.color=c
        a=item(name,m,p)
        a.rotation_euler=(coords(target)-a.location).to_track_quat('-Z','Y').to_euler()
    light('Chimera',(-3.8,4.61,-3.27),(0,.8,0),5.5,2.7,490,(1,.94,.876))
    light('Sail',(3.57,3.64,2.62),(0,1,0),6.23,1.75,818,(.845,.935,1))
    light('Header',(-.459,5.1,.49),(0,.78,0),4.8,1.24,368,(1,1,1))
    light('Strip',(-3.25,2.03,2.8),(0,.82,0),.65,4.1,295,(1,.97,.92))
    light('Eye',(2.81,2.31,-3.5),(0,.87,0),2.4,.95,189,(.885,.932,1))
    finishes['stage']=('99989b',.14,.325)
    mesh=bpy.data.meshes.new("Seamless sweep")
    profile=[(0.01,-.0015),(7,-.0015)]+[(7+3*sin(t),3-3*cos(t)) for t in np.linspace(.1,pi/2,12)]+[(10,10)]
    v=[(r*cos(a),r*sin(a),z) for r,z in profile for a in np.linspace(0,tau,97)[:-1]]
    f=[]
    for i in range(len(profile)-1):
        for j in range(96):
            a,b=i*96+j,i*96+(j+1)%96
            f.append((a,b,b+96,a+96))
    f.append(tuple(range(96)))
    mesh.from_pydata(v,[],f,shade_flat=False)
    mesh.materials.append(shader('stage'))
    item('Sweep',mesh,O).scale=(1.6,1.6,1)
    col.hide_select=True
    for name,(pos,to,lens) in views.items():
        cam=bpy.data.cameras.new(name)
        cam.lens=lens
        cam.clip_start=.015
        o=item(name,cam,pos)
        o.rotation_euler=(coords(to)-o.location).to_track_quat('-Z','Y').to_euler()
    s.camera=bpy.data.objects['hero']
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type=='VIEW_3D':
                space=area.spaces.active
                space.region_3d.view_perspective='CAMERA'
                space.overlay.show_overlays=False
                space.shading.color_type='MATERIAL'
                space.shading.show_cavity=True

def render(output,config):
    scene=bpy.context.scene
    scene.cycles.samples=config.samples
    scene.render.resolution_x=config.size
    scene.render.resolution_y=round(config.size*(.753 if config.solo else .63))
    for view in config.views:
        scene.camera=bpy.data.objects[view]
        scene.render.filepath=str(output/(view+'.png'))
        bpy.ops.render.render(write_still=True)
