"""Assemble an editable Blender study from real game placements.
This optional file is for modelling and light reference. Engine stills
and the tour are produced separately by Luma, not by this script.
"""
import argparse
import json
import sys
from math import pi, radians, tan
from pathlib import Path

import bpy
from mathutils import Vector, Matrix

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
import tracks


def add_model(item, collection, cache):
    key=item['id']
    if item['path']!='assets/night/'+key+'.glb':
        raise ValueError('Unexpected model path')
    if key not in cache:
        bpy.ops.object.select_all(action='DESELECT')
        old=set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(Path(item['path']).resolve()),
                                  import_shading='NORMALS',merge_vertices=False)
        # glTF creates helper shapes for skin bones in a hidden collection.
        # Leave these in their original, non-renderable collection.
        parts=[obj for obj in bpy.data.objects if obj not in old and obj.name in bpy.context.scene.objects
               and not any(c.name.startswith('glTF_not_exported') for c in obj.users_collection)]
        for part in parts:
            for col in list(part.users_collection):
                col.objects.unlink(part)
        cache[key]=parts
    else:
        parts=[obj.copy() for obj in cache[key]]
    values=item.get('matrix',[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1])
    world=Matrix([values[k:k+4] for k in range(0,16,4)]).transposed()
    to_blender=Matrix.Rotation(pi/2,4,'X')
    for part in parts:
        collection.objects.link(part)
        if not part.parent:
            part.matrix_world=to_blender @ world @ to_blender.inverted()
            part.name=f"{key.replace('_',' ').title()} · {item['entity']:03}"
        part['luma_entity']=int(item['entity'])
        part['luma_model']=item['path']
    return parts


def port_glass():
    # Cycles traces two crossings of the wet pane and a much longer
    # path to the city than the screen-space approximation. Retain the
    # raindrop and film maps, with calibrated optical spread in Blender.
    mat=bpy.data.materials['pane']
    tree=mat.node_tree
    bsdf=next(n for n in tree.nodes if n.type=='BSDF_PRINCIPLED')
    node=bsdf.inputs['Normal'].links[0].from_node
    node.inputs['Strength'].default_value=.174
    socket=bsdf.inputs['Roughness']
    source=socket.links[0].from_socket
    scale=tree.nodes.new('ShaderNodeMath')
    scale.name='Wet film · Cycles'
    scale.label=scale.name
    scale.operation='MULTIPLY'
    scale.inputs[1].default_value=.226
    origin=source.node.location.copy()
    for other in tree.nodes:
        if other!=scale and other.location.x<=origin.x:
            other.location.x-=210
    scale.location=origin
    tree.links.new(source,scale.inputs[0])
    tree.links.new(scale.outputs[0],socket)
    for material in bpy.data.materials:
        if material.name.startswith('lit:metropolis:'):
            shader=next(n for n in material.node_tree.nodes if n.type=='BSDF_PRINCIPLED')
            shader.inputs['Emission Strength'].default_value*=.418


def point(p):
    return Vector([p[0],-p[2],p[1]])


def build(scene, layout, lights):
    scene.name='16 · Gece Vardiyası'
    groups={}
    for name,items in [
        ('01 Architecture','boots dock shell bulkhead hatch locked strips unlit'),
        ('02 Port','pane rain cab trickle district'),
        ('03 Berth','bed case grille capsule rotor digit'),
        ('04 Console','board cursor operator console forms online hold'),
        ('05 Lounge','chair sofa cushion chart locker'),
        ('06 Belongings','towel table shots cup bottle manuals radio remote logbook pass'),
        ('07 Exhibition','sentinel plant pedestal'),
        ('08 Lighting','lights'),
        ('09 Lenses','cameras')]:
        c=bpy.data.collections.new(name)
        scene.collection.children.link(c)
        c.color_tag=f"COLOR_{1+(int(name[:2])-1)%8:02}"
        for name in items.split(' '):
            groups[name]=c
    cache={}
    tour=layout.get('tour')
    if tour:
        scene.render.fps=tour['fps']
    rows=tour['models'] if tour else layout['objects']
    missing={row['id'] for row in rows}.difference(groups)
    if missing:
        raise ValueError('Missing collection entries for ' + ', '.join(sorted(missing)))
    # Finish instancing before animating so duplicate meshes share no tracks.
    pieces=[add_model(row,groups[row['id']],cache) for row in rows]
    port_glass()
    if tour:
        for row,objects in zip(rows,pieces):
            tracks.parts(row,objects)
    for i,cam in enumerate(layout['views']):
        name=['Entry','Desk','Window','Plan'][i]
        data=bpy.data.cameras.new(name)
        data.passepartout_alpha=1
        data.display_size=.15
        data.clip_start=.05
        data.clip_end=500
        data.sensor_fit='VERTICAL'
        data.sensor_height=36
        data.lens=data.sensor_height*.5/tan(radians(cam['fov'])*.5)
        lens=bpy.data.objects.new(name,data)
        lens.location=point(cam['position'])
        lens.rotation_euler=(point(cam['target'])-lens.location).to_track_quat('-Z','Y').to_euler()
        groups['cameras'].objects.link(lens)
        if not i:
            scene.camera=lens
    for i,l in enumerate(lights['lamps']):
        origin,target,w,h,power,rgb,*axes=l
        labels=['Port · sky','Port · beam','Berth · wall','Berth · reading','Board · sign',
              'Display · crest','Passage · near','Passage · far','Lift','Rear · console',
              'Lounge · soft','Ceiling · far','Ceiling · near','Lounge · print',
              'Berth · edge','Walkway · fill','Port · rim']
        name=labels[i] if i < len(labels) else f'Area {i+1}'
        data=bpy.data.lights.new(name,'AREA')
        data.energy=power
        data.color=rgb
        data.shape='RECTANGLE' if h else 'DISK'
        data.size=w
        if h:
            data.size_y=h
        light=bpy.data.objects.new(data.name,data)
        groups['lights'].objects.link(light)
        # Softbox proxies illuminate the room without covering the skyline.
        light.visible_transmission=False
        light.location=point(origin)
        z=(light.location-point(target)).normalized()
        y=z.cross(point(axes[0] if axes else [1,0,0])).normalized()
        light.rotation_euler=Matrix([y.cross(z),y,z]).transposed().to_euler()
    # The two switched pendants are direct real-time lights in the game.
    for x,y,z in [(-.801,2.753,-2),(-.602,2.851,.892)]:
        data=bpy.data.lights.new('Pendant','AREA')
        data.energy=17
        data.color=[1,.924,.847]
        data.shape='RECTANGLE'
        data.size=2.113
        data.size_y=.069
        light=bpy.data.objects.new(data.name,data)
        groups['lights'].objects.link(light)
        light.location=point([x,y-.052,z])
        if tour:
            tracks.switch(light,tour['models'])
    if tour:
        tracks.animate(scene,groups['cameras'],tour)
    note=bpy.data.texts.new('00 · Gece Vardiyası.txt')
    note.use_fake_user=True
    note.write("""16   /   GECE VARDİYASI      •      NIGHT SHIFT
Luma   /   Mekân, malzeme ve ışık çalışması

Entry, Desk, Window ve Plan aynı hacme bakan dört sabit kameradır.
Nesneyi seçtiğinde luma_entity ve luma_model özellikleri oyun karşılığını verir.
Sahnede bir Blender betiği çalıştırman gerekmez. Dosya dokularını içinde taşır.
Tam ışık için Cycles kullan. Luma’da yansımalar ve yağmurlu cam farklı hesaplanır.
Ses, etkileşim ve asansör görevi Luma’daki bağımsız oyunda bulunur.

Four still cameras share one set. Image textures are packed.
Use Cycles for lighting. The live Luma renderer shades glass and reflections separately.
Interactive objects, the lift mission and the sound mix are available in the game.

Luma MPL 2.0   /   Powered by Poly Haven CC0
https://github.com/LeatherFire/custom_game_engine/tree/main/scripts/night
https://github.com/LeatherFire/custom_game_engine/blob/main/assets/night/LICENSE.md
""")
    if tour:
        note.write("\nNight Shift · Tour   /   48 s   •   60 Hz   •   12 plan\n")
    bpy.ops.object.select_all(action='DESELECT')
    for area in bpy.context.screen.areas:
        if area.type=='VIEW_3D':
            area.spaces.active.region_3d.view_perspective='CAMERA'
            area.spaces.active.region_3d.view_camera_zoom=12
            area.spaces.active.region_3d.view_location=point([0,1.2,.2])
            area.spaces.active.region_3d.view_distance=5.
            area.spaces.active.overlay.show_overlays=False
            area.spaces.active.shading.color_type='TEXTURE'
            area.spaces.active.shading.show_cavity=True
            area.spaces.active.shading.cavity_type='BOTH'


if __name__=='__main__':
    assert bpy.app.background
    args=argparse.ArgumentParser()
    args.add_argument('layout',type=Path)
    args.add_argument('out',type=Path)
    args.add_argument('--render',action='store_true')
    args.add_argument('--samples',default=64,type=int)
    opts=args.parse_args(sys.argv[sys.argv.index('--')+1:])
    path=opts.out.resolve()
    if path.exists() or path.suffix!='.blend':
        raise ValueError('Choose a new .blend filename')
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene=bpy.context.scene
    scene.render.engine='CYCLES'
    scene.cycles.samples=opts.samples
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1920
    scene.render.resolution_y=1080
    scene.render.resolution_percentage=100
    scene.view_settings.exposure=1.18
    scene.view_settings.look='AgX - Medium High Contrast'
    scene.render.image_settings.file_format='PNG'
    scene.render.filepath='//study.png'
    layout=json.loads(opts.layout.read_text())
    build(scene,layout,json.loads(Path(__file__).with_name('practicals.json').read_text()))
    bpy.ops.file.pack_all()
    path.parent.mkdir(parents=True,exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(path))
    if 'tour' in layout:
        bpy.ops.wm.open_mainfile(filepath=str(path),load_ui=False,use_scripts=False)
        scene=bpy.context.scene
        tracks.verify(scene,layout['tour'])
    if opts.render:
        scene.render.filepath=str(path.with_suffix('.png'))
        bpy.ops.render.render(write_still=True)
