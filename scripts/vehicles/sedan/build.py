"""Regent LX 2001. Run only in a clean background Blender process."""
import sys
from pathlib import Path
import argparse
sys.dont_write_bytecode=True
root=Path(__file__).resolve().parent
sys.path[:0]=[str(root),str(root.parent/'atelier')]

import bpy
import mathutils
from layout import *
import body,deck,glasshouse,fascia,rear,rolling,surfaces,studio,running,frame as underframe,powertrain,engine,cabin,console
from studio import coords

VIEWS={
    'hero':((-7.84,1.901,-9.76),(0,.802,-.29),88),
    'front':((-7.53,1.718,-9.22),(0,.838,-.289),78),
    'back':((7.3,2.13,9.07),(0,.78,.265),81),
    'side':((-23,1.18,0),(0,.827,0),151),
    'right':((23,1.18,0),(0,.827,0),151),
    'nose':((0,.994,-11.91),(0,.774,0),124),
    'tail':((0,1.356,11.888),(0,.82,0),124),
    'bay':((0,2.872,-3.778),(0,.858,-1.764),48.1),
    'plan':((0,10.,0),(0,0,0),5.345),
    'chassis':((-4.16,4.118,-4.15),(0,.473,-.226),48),
    'room':((0,1.195,.198),(0,.942,-.782),15.62),
    'dial':((-.394,1.074,-.031),(-.399,.917,-.719),43),
    'door':((-1.893,1.322,-.118),(-.328,.808,-.279),28),
    'rim':((-2.265,.571,-1.905),(-.85,.381,-1.585),44),
    'lamps':((-1.356,.974,-3.833),(-.498,.707,-2.431),56),
    'open':((-8.52,3.74,-7.537),(0,.795,0),56),
    'luggage':((1.668,1.88,4.204),(0,.819,1.956),43),
}

def shader(name):
    mat=studio.shader(name,surfaces.maps)
    p=mat.node_tree.nodes.get('Principled BSDF')
    if name in ('back-up','stop'):p.inputs['Emission Strength'].default_value=.0
    if name in ('canopy','heated'):
        p.inputs['Base Color'].default_value=[.023,.026,.032,1.]
        p.inputs['Alpha'].default_value=.358 if name=='canopy' else .297
        p.inputs['Transmission Weight'].default_value=.014 if name=='canopy' else .15
        p.inputs['Specular IOR Level'].default_value=.034 if name=='canopy' else .124
        p.inputs['Roughness'].default_value=.105 if name=='canopy' else .057
    if name in ('heated','stop','back-up','blinker'):
        col=p.inputs['Base Color']
        tone=mat.node_tree.nodes.new('ShaderNodeVectorMath')
        tone.operation='MULTIPLY'
        tone.inputs[1].default_value=(.023,.026,.032) if name=='heated' else surfaces.rgb(surfaces.finishes[name][0])
        mat.node_tree.links.new(col.links[0].from_socket,tone.inputs[0])
        mat.node_tree.links.new(tone.outputs[0],col)
    if name=='lens':
        p.inputs['Alpha'].default_value=.118
        p.inputs['Base Color'].default_value=(.538,.547,.558,1.)
    return mat

def assemble():
    studio.clear()
    stage=bpy.context.scene
    art,roots={},{}
    def make_col(name):
        col=bpy.data.collections.new(name)
        stage.collection.children.link(col)
        return col
    def empty(col,name,pos=O):
        obj=bpy.data.objects.new(name,None)
        obj.empty_display_size=.07
        obj.location=coords(pos)
        col.objects.link(obj)
        return obj
    controls=empty(make_col('00   /   Rig'),'Regent LX   /   Controls')
    pivot={name:v for name,v,*_ in panel_specs()}
    pivot.update({key:pos for key,(pos,*_) in console.instrument_slots().items()})
    pivot['selector']=console.marker(1)
    def build(key,col,base=O,angle=0,suffix=''):
        if key not in parts:return
        obj=empty(col,'Part  /  '+key+suffix,base)
        obj.parent=controls
        obj.rotation_euler.z=angle
        roots.setdefault(key,[]).append(obj)
        if key not in art:
            art[key]=[studio.section_mesh(pair,values,shader)for pair,values in parts[key].items()]
        for mesh in art[key]:
            child=bpy.data.objects.new(mesh.name,mesh)
            col.objects.link(child)
            child.parent=obj
            child.location=-coords(pivot.get(key.removesuffix('-upper'),O))
        return obj
    def hinge(obj,key,axis,angle):
        if not obj or not angle:return
        channel=key.removesuffix('-upper')
        if channel not in controls:
            controls[channel]=0.
            controls.id_properties_ui(channel).update(min=0.,max=1.,description='Open / close  '+channel)
        coord=coords(axis)
        i=next(j for j,v in enumerate(coord) if abs(v)>.99)
        driven=obj.driver_add('rotation_euler',i).driver
        driven.type='AVERAGE'
        var=driven.variables.new()
        var.name='opening'
        var.type='SINGLE_PROP'
        var.targets[0].id=controls
        var.targets[0].data_path='["'+channel+'"]'
        driven.type='SCRIPTED'
        driven.expression=f'opening * {radians(angle)*coord[i]:.12f}'
    chassis=make_col('01   /   Frame and mechanicals')
    build('chassis',chassis)
    wheels=make_col('02   /   Running gear')
    mechanical={'wheel','hub','hub-right','chassis'}
    for wheel in running.wheel_sets():
        s=1 if wheel['flip'] else -1
        pos=V(wheel['center'])+Y*RIDE
        suffix=' / '+door(wheel['axle'],s)
        for key in ['wheel',Path(wheel['upright']).stem]:
            build(key,wheels,pos,pi if s>0 else 0,suffix)
        for link in wheel['links']:
            key,base,x,y,z,scale=running.pose(wheel,link)
            mechanical.add(key)
            part=build(key,wheels,base,0,suffix)
            m=mathutils.Matrix((coords(x),-coords(z),coords(y))).transposed()
            part.rotation_mode='QUATERNION'
            part.rotation_quaternion=m.to_quaternion()
            part.scale.z=scale
    for index,(key,pos,axis,angle,_,_)in enumerate(panel_specs(),3):
        col=make_col(f'{index:02}   /   {key}')
        for k in [key,key+'-upper']:
            obj=build(k,col,pos)
            hinge(obj,k,axis,angle)
    trim_col=make_col('12   /   Radiator grille')
    build('grille',trim_col)
    build('honeycomb',trim_col)
    hinges=[name for name,_,_,angle,*_ in panel_specs()if angle]
    controls['body-mode']=0
    controls.id_properties_ui('body-mode').update(min=0,max=2,description='0   Sedan   /   1   Cutaway   /   2   Rolling chassis')
    controls['honeycomb']=False
    controls.id_properties_ui('honeycomb').update(description='Sport grille in place of touring grille')
    def driven(curve,formula,**props):
        driver=curve.driver
        driver.type='SCRIPTED'
        for name,key in props.items():
            var=driver.variables.new()
            var.name=name
            var.type='SINGLE_PROP'
            var.targets[0].id=controls
            var.targets[0].data_path='["'+key+'"]'
        driver.expression=formula
    cluster=make_col('13   /   Instruments')
    for key,(pos,axis,angle) in console.instrument_slots().items():
        obj=build(key,cluster,pos)
        obj.rotation_mode='AXIS_ANGLE'
        obj.rotation_axis_angle=(0.,*coords(axis))
        limit=1. if key=='steering' else console.FULL_MPH
        controls[key]=0.
        controls.id_properties_ui(key).update(min=-1. if key=='steering' else 0.,max=limit,
            description='Steering  /  left to right' if key=='steering' else 'Speed  /  mph')
        driven(obj.driver_add('rotation_axis_angle',0),f'amount * {angle/limit:.14f}',amount=key)
    flag=build('selector',cluster,pivot['selector'])
    controls['gear']=1
    controls.id_properties_ui('gear').update(min=-1,max=4,description='-1 reverse, 0 neutral, 1…4 drive')
    driven(flag.driver_add('location',0),
           f'{console.marker(0).x:.10f} + min(1, ratio) * {console.PITCH:.10f}',ratio='gear')
    for key,objects in roots.items():
        if key in mechanical:continue
        lifted=key in ('roof','hood','trunk') or key.endswith('-upper')
        expression='cut >= 1' if lifted else 'cut >= 2'
        variables={'cut':'body-mode'}
        if key in ('grille','honeycomb'):
            variables['sport']='honeycomb'
            expression+=' or sport' if key=='grille' else ' or not sport'
        for obj in objects:
            for item in obj.children:
                for prop in ('hide_render','hide_viewport'):
                    driven(item.driver_add(prop),expression,**variables)
    for key,name in [('stop','brake'),('back-up','reverse')]:
        controls[name]=0.
        controls.id_properties_ui(name).update(min=0.,max=1.,description='Lamp group  /  '+name)
        p=bpy.data.materials[key].node_tree.nodes.get('Principled BSDF')
        driven(p.inputs['Emission Strength'].driver_add('default_value'),'brightness * 5.6',brightness=name)
    sheet=bpy.data.texts.new('Regent LX   /   Beni Oku')
    sheet.write('Regent LX   /   2001   /   Luma\n\n'
         '00   /   Rig   >   Regent LX   /   Controls   >   Custom Properties\n'
         'body-mode    0 tam gövde     1 kesit     2 çıplak şasi\n'
         'hood  kaput     trunk  bagaj     front / rear  kapılar     0 … 1\n'
         'brake  fren     reverse  geri vites     honeycomb  petek ızgara\n\n'
         'steering  direksiyon  −1 … 1     speed  mph     gear  −1 / 0 / 1 … 4\n\n'
         'All fittings are modelled in metres. Body modes 0 / 1 / 2 show the full car, '
         'the open section and the rolling chassis. Keys 0 … 1 adjust each hinge and lamp. '
         'Choose a camera in Scene Properties for a different inspection angle.\n')
    def set_view(view):
        controls['body-mode']=2 if view=='chassis' else 1 if view=='plan' else 0
        controls['honeycomb']=view=='front'
        for name in hinges:
            controls[name]=float(view=='open' or view=='door' and name=='front-left' or
                view=='bay' and name=='hood' or view=='luggage'and name=='trunk')
        controls.update_tag()
        bpy.context.view_layer.update()
    set_view('hero')
    studio.views=VIEWS
    studio.stage()
    lighting=bpy.data.collections['Studio   /   not exported']
    for name,p,target,power,w,h in [
        ('Inspection softbox',(-.22,1.698,-2.549),(.11,.725,-1.569),56.,1.299,.684),
        ('Interior bounce',(0,1.263,.11),(0,.811,-.817),20.4,1.048,.35),
        ('Footwell bounce',(.031,.531,-.475),(0,.474,-.865),4.26,1.032,.146),
        ('Back strip',(-3.222,4.56,3.69),(0,.567,2.014),185.,3.41,1.137)]:
        data=bpy.data.lights.new(name,'AREA')
        data.shape='RECTANGLE'
        data.size=w
        data.size_y=h
        data.energy=power
        data.color=(.982,.989,1.)
        fixture=bpy.data.objects.new(name,data)
        lighting.objects.link(fixture)
        fixture.location=coords(p)
        fixture.rotation_euler=(coords(target)-fixture.location).to_track_quat('-Z','Y').to_euler()
        if name=='Inspection softbox':
            # Only present in the raised-bonnet view. A soft source above
            # the header catches the braided sleeves and the heat shields.
            driven(data.driver_add('energy'),'56.0 * lift * (cut < 0.5)',lift='hood',cut='body-mode')
        elif name!='Back strip':
            # The two soft sources approximate cabin bounce. A visible
            # rectangle in the rear-view mirror would obscure the rear seat.
            fixture.visible_glossy=False
            data.specular_factor=.39
            driven(fixture.driver_add('hide_render'),'cut >= 1',cut='body-mode')
            driven(fixture.driver_add('hide_viewport'),'cut >= 1',cut='body-mode')
    # Negative fill cards at the outer limit of the sweep. These just
    # interrupt the continuous white floor reflected in the silver paint.
    flag=bpy.data.materials.new('Studio  /  flock')
    if flag.node_tree is None:flag.use_nodes=True
    flag.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value=(.007,.007,.008,1.)
    for i,vec in enumerate((X,-X,Z,-Z)):
        depth=4.3 if i<2 else 6.18
        side=vec.cross(Y)
        corners=[coords(vec*depth+Y*h+side*x)for x,h in
            [(-7,-.09),(7,-.09),(7,.483),(-7,.483)]]
        mesh=bpy.data.meshes.new('Reflection card')
        mesh.from_pydata(corners,[],[(0,1,2,3)])
        mesh.materials.append(flag)
        obj=bpy.data.objects.new('Negative fill',mesh)
        lighting.objects.link(obj)
        obj.visible_camera=False
        obj.visible_shadow=False
        obj.visible_diffuse=False
        obj.visible_transmission=False
        obj.hide_viewport=True
    sweep=bpy.data.objects['Sweep']
    sweep.scale=(3.2,3.2,2.45)
    # The neutral studio comes with a 10 mm polygon under the origin.
    # Keep the normal on that cap flat to avoid radial shading artefacts.
    sweep.data.polygons[-1].use_smooth=False
    sweep.data.update()
    for name in ('plan',):
        cam=bpy.data.objects[name]
        cam.data.type='ORTHO'
        cam.data.ortho_scale=VIEWS[name][-1]
        if name=='plan':cam.rotation_euler=(0,0,-pi*.5)
    stage.cycles.transparent_max_bounces=14
    stage.cycles.max_bounces=7
    stage.cycles.diffuse_bounces=3
    stage.cycles.glossy_bounces=4
    stage.world.node_tree.nodes['Background'].inputs[1].default_value=.375
    for key,p,target,h,w,power in [
        ('Chimera',(-4.77,5.42,-3.03),(0,1.235,-.64),5.5,1.68,424),
        ('Sail',(4.43,4.25,1.371),(0,1.,0),6.8,1.618,495),
        ('Header',(0,6.86,.81),(0,.88,-.227),5.6,1.69,793),
        ('Strip',(-3.428,3.391,1.571),(0,.96,.14),6.6,.859,228),
        ('Eye',(2.026,3.83,-4.181),(0,1.04,-1.09),4.67,1.31,311)]:
        lamp=bpy.data.objects[key]
        lamp.location=coords(p)
        lamp.rotation_euler=(coords(target)-lamp.location).to_track_quat('-Z','Y').to_euler()
        lamp.data.size=h
        lamp.data.size_y=w
        lamp.data.energy=power
        lamp.data.color=(1,.978,.98) if key=='Chimera' else (.956,.965,1.)
    stage.view_settings.look='AgX - High Contrast'
    stage.view_settings.exposure=-.673
    floor=bpy.data.materials['stage'].node_tree.nodes.get('Principled BSDF')
    floor.inputs['Base Color'].default_value=[.421,.409,.437,1.]
    floor.inputs['Roughness'].default_value=.72
    floor.inputs['Metallic'].default_value=0.
    nt=bpy.data.materials['stage'].node_tree
    pos=nt.nodes.new('ShaderNodeNewGeometry')
    length=nt.nodes.new('ShaderNodeVectorMath')
    length.operation='LENGTH'
    falloff=nt.nodes.new('ShaderNodeMapRange')
    falloff.inputs[1].default_value=3.5
    falloff.inputs[2].default_value=21.
    falloff.inputs[4].default_value=.59
    nt.links.new(pos.outputs[0],length.inputs[0])
    nt.links.new(length.outputs[1],falloff.inputs[0])
    nt.links.new(falloff.outputs[0],floor.inputs['Emission Strength'])
    floor.inputs['Emission Color'].default_value=(.864,.851,.894,1.)
    stage.camera=bpy.data.objects['hero']
    stage.cycles.samples=48
    stage.render.resolution_x=1536
    stage.render.resolution_y=1024
    stage.render.image_settings.color_mode='RGB'
    stage.render.use_persistent_data=True
    bpy.context.view_layer.objects.active=controls
    controls.select_set(True)
    # Open the packed file on the body rather than inside the sweep.
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.region_3d.view_location=coords((0,.8,0))
            space.region_3d.view_distance=6.1
            space.region_3d.view_rotation=stage.camera.rotation_euler.to_quaternion()
            space.overlay.show_extras=False
            space.overlay.show_relationship_lines=False
            space.shading.color_type='MATERIAL'
        if area.type=='PROPERTIES':
            area.spaces.active.context='OBJECT'
    return set_view

def design():
    for s in sides:body.structural(s)
    glasshouse.build()
    deck.build()
    fascia.build()
    rear.build()
    rolling.build()
    running.build()
    underframe.build()
    powertrain.build()
    engine.build()
    cabin.build()
    console.build()
    surfaces.density()

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('output',type=Path)
    parser.add_argument('--views',nargs='*',default=[])
    parser.add_argument('--samples',type=int,default=8)
    parser.add_argument('--width',type=int,default=1056)
    parser.add_argument('--save',action='store_true')
    parser.add_argument('--assets',action='store_true')
    parser.add_argument('--rays',type=int,default=24)
    parser.add_argument('--check',action='store_true')
    parser.add_argument('--brief',action='store_true')
    cfg=parser.parse_args(sys.argv[sys.argv.index('--')+1:])
    out=cfg.output.resolve()
    out.mkdir(parents=True,exist_ok=True)
    design()
    print('Regent / groups:',sorted(parts),flush=True)
    if cfg.check:
        import fit
        fit.report(out,cfg.brief)
    if cfg.assets:
        import delivery
        delivery.save(out,cfg.rays)
    if cfg.views or cfg.save:
        update=assemble()
        scene=bpy.context.scene
        if cfg.save:
            bpy.ops.wm.save_as_mainfile(filepath=str(out/'Regent LX.blend'),compress=True)
        scene.cycles.samples=cfg.samples
        scene.render.resolution_x=cfg.width
        scene.render.resolution_y=round(cfg.width*2/3)
        for name in cfg.views:
            scene.camera=bpy.data.objects[name]
            assert scene.camera.type=='CAMERA',name
            scene.render.filepath=str(out/(name+'.png'))
            update(name)
            bpy.ops.render.render(write_still=True)

if __name__=='__main__':main()
