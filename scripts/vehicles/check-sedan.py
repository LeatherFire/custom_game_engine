"""Reopen the delivered .blend without trusting embedded Python.
Only modify the in-memory copy of the rig. Match it against the runtime spec.
"""
from math import radians
from pathlib import Path
import json
import sys

import bpy

spec = json.loads(Path(sys.argv[sys.argv.index('--') + 1]).read_text())
data = bpy.data
rig = data.objects['Regent LX   /   Controls']
parts = {obj.name.removeprefix('Part  /  '): obj for obj in rig.children}
images = [im for im in data.images if im.source == 'FILE']
cameras = [obj for obj in data.objects if obj.type == 'CAMERA']
meshes = [obj for obj in data.objects if obj.type == 'MESH']
assert len(cameras) == 17 and len(meshes) > 100
assert len(images) > 5 and all(im.packed_file for im in images)
assert all(not s.use_module for s in data.texts)
assert bpy.context.view_layer.objects.active == rig

def apply(**properties):
    for key, value in properties.items():
        assert key in rig, key
        rig[key] = value
    rig.update_tag()
    bpy.context.view_layer.update()

def shown(name, visible):
    assert parts[name].children, name
    for obj in parts[name].children:
        assert obj.hide_render == obj.hide_viewport == (not visible), (name, obj.name)

def close(value, target):
    assert abs(value-target) < .00001, (value, target)

for key in ('hood', 'trunk', 'roof', 'grille', 'interior', 'steering', 'speed', 'selector'):
    shown(key, True)
shown('honeycomb', False)
apply(honeycomb=True, brake=1., reverse=.5, steering=-.75, speed=60.)
shown('honeycomb', True)
shown('grille', False)
for key, value in [('stop', 5.6), ('back-up', 2.8)]:
    mat = data.materials[key].node_tree.nodes['Principled BSDF']
    close(mat.inputs['Emission Strength'].default_value, value)
    assert mat.inputs['Emission Color'].is_linked
instruments = spec['instruments']
close(parts['steering'].rotation_axis_angle[0], radians(instruments['steeringWheel']['angleDeg'] * -.75))
close(parts['speed'].rotation_axis_angle[0], radians(instruments['speedometer']['angleDeg'] * .5))
for ratio, key in [(-1, 'reverse'), (0, 'neutral'), (1, 'drive'), (4, 'drive')]:
    apply(gear=ratio)
    close(parts['selector'].location.x, instruments['selector'][key][0])

hinges = [p for p in spec['panels'] if p.get('angleDeg')]
assert len(hinges) == 6
for amount in (.5, 1., 0.):
    apply(**{p['id']: amount for p in hinges})
    for p in hinges:
        for name in [p['id']] + ([p['id']+'-upper'] if 'upperModel' in p else []):
            x, y, z = p['axis']
            for channel, unit in zip(parts[name].rotation_euler, (x, -z, y)):
                close(channel, unit * radians(p['angleDeg'] * amount))

for mode in (1, 2, 0):
    apply(**{'body-mode': mode})
    for p in spec['panels']:
        if p['id'] == 'grille':
            continue
        shown(p['id'], mode == 0 or (mode == 1 and not p.get('cutaway')))
        if 'upperModel' in p:
            shown(p['id']+'-upper', mode == 0)
    for key in ('steering', 'speed', 'selector', 'honeycomb'):
        shown(key, mode != 2)
    shown('chassis', True)
    for obj in data.objects:
        if obj.animation_data:
            for curve in obj.animation_data.drivers:
                assert curve.driver.is_valid and curve.driver.is_simple_expression, (obj.name, curve.data_path)
print('Regent LX ·', len(meshes), 'mesh objects,', len(images), 'packed images,',
      len(cameras), 'cameras, 6 hinges, 3 dials, 3 body modes, 2 lamp groups, 2 grilles')
