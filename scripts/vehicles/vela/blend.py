"""Lay out all four rolling assemblies without modifying the source car."""
import sys
from pathlib import Path
import bpy
from math import pi

sys.dont_write_bytecode=True
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'atelier'))
import studio

folder=Path(sys.argv[sys.argv.index('--')+1]).resolve()
studio.clear()

def add(name,title,x,y,z,angle):
    collection=bpy.data.collections.new(title)
    scene=bpy.context.scene
    scene.collection.children.link(collection)
    anchor=bpy.data.objects.new(title,None)
    anchor.empty_display_size=.04
    collection.objects.link(anchor)
    old=set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(folder/(name+'.glb')),import_pack_images=True)
    for o in set(bpy.data.objects)-old:
        if o.parent is None:
            o.parent=anchor
        for col in list(o.users_collection): col.objects.unlink(o)
        collection.objects.link(o)
    anchor.location=(x,-z,y)
    anchor.rotation_euler.z=angle
    return anchor

add("coupe","VELA    /    GT",0,.62024,0,0)
for z,width,end in [(-1.485,.976,"Front"),(1.314,.982,"Rear")]:
    for s in [-1,1]:
        suffix=end+(" L" if s<0 else " R")
        for kind,label in [("wheel","Wheel"),("brake","Upright")]:
            if kind=='brake' and (s<0)!=(z<0): kind+='-alt'
            add('coupe-'+kind,suffix+'    /    '+label,width*s,.384,z,pi if s>0 else 0)
        shaft=add(str(here.parents[2]/'assets/vehicles/kora-cv'),suffix+'    /    Shaft',s*.324,.384,z,0)
        shaft.rotation_euler.y=s*pi/2
        shaft.scale.z=(width-.384)/.64
notice=bpy.data.texts.new('Attribution')
notice.write((here.parents[2]/'assets/vehicles/LICENSE.md').read_text(encoding='utf8'))
# Imported data must also be self-contained when another user opens the file.
for image in bpy.data.images:
    if image.type=='IMAGE' and image.has_data:
        if not image.packed_file: image.pack()
        image.filepath='//'+image.name
studio.stage()
bpy.context.preferences.filepaths.save_version=0
bpy.ops.wm.save_as_mainfile(filepath=str(folder/'Vela GT.blend'),compress=True)
