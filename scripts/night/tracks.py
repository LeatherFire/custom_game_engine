"""Editable camera and object animation in Blender 5.2 from Luma packets."""
from math import pi, radians, tan
import bpy
from mathutils import Vector


def keyframes(block, prop, index, frames, values, hold=False):
    if min(values) == max(values):
        return
    animation = block.animation_data_create()
    if not animation.action:
        animation.action = bpy.data.actions.new(block.name + " · Luma")
    curve = animation.action.fcurve_ensure_for_datablock(block, prop, index=index)
    assert not curve.keyframe_points
    points = curve.keyframe_points
    points.add(len(frames))
    points.foreach_set('co', [v for pair in zip(frames, values) for v in pair])
    # The game never interpolates across a cut, a clock tick or a weather wrap.
    for k in points:
        k.interpolation = 'CONSTANT' if hold else 'LINEAR'
    curve.update()


def parts(track, objects):
    start, end = track['start'], track.get('end')
    keys = track['keys']
    for obj in objects:
        if obj.parent:
            continue
        key = keys[0]
        obj.rotation_mode = 'XYZ'
        obj.location = (key[1], -key[3], key[2])
        obj.scale = (key[4], key[6], key[5])
        obj.rotation_euler = (0., 0., key[7])
        if start or end:
            frames = [0] + ([start] if start else []) + ([end] if end else [])
            flags = [int(start != 0)] + ([0] if start else []) + ([1] if end else [])
            for prop in ('hide_render', 'hide_viewport'):
                keyframes(obj, prop, 0, frames, flags, True)
        if len(keys) > 1:
            frames = [k[0] for k in keys]
            for i, column in enumerate([1,-3,2]):
                data = [k[abs(column)] * (-1 if column < 0 else 1) for k in keys]
                keyframes(obj, 'location', i, frames, data, True)
            keyframes(obj, 'rotation_euler', 2, frames, [k[7] for k in keys], True)
        if track['id'] == 'rotor' and obj.type == 'ARMATURE':
            # Keep the glTF clip itself and loop each of its pose curves.
            action = obj.animation_data.action
            assert 'Spin' in action.name
            for layer in action.layers:
                for strip in layer.strips:
                    for bag in strip.channelbags:
                        for curve in bag.fcurves:
                            curve.modifiers.new('CYCLES')


def switch(light, tracks):
    dark = next(row for row in tracks if row['id'] == 'unlit')
    keyframes(light.data, 'energy', 0, [0,dark['start'],dark['end']],
              [light.data.energy,0,light.data.energy], True)


def animate(scene, collection, tour):
    scene.frame_start = 1
    scene.frame_end = len(tour['cameras'])
    scene.render.fps = tour['fps']
    data = bpy.data.cameras.new('Night Shift · Tour')
    data.passepartout_alpha, data.display_size = 1, .15
    data.clip_start, data.clip_end = .05, 500
    data.sensor_fit, data.sensor_height = 'VERTICAL', 36
    camera = bpy.data.objects.new(data.name, data)
    collection.objects.link(camera)
    rows = []
    for x,y,z,u,v,w,angle,dist,stop in tour['cameras']:
        direction = Vector((u-x,z-w,v-y))
        orientation = direction.to_track_quat('-Z','Y').to_euler()
        rows.append([x,-z,y,*orientation,18/tan(.5*radians(angle)),
                     dist or direction.length,stop or 1.2,int(bool(dist or stop))])
    times = list(range(1,len(rows)+1))
    camera.location = rows[0][:3]
    camera.rotation_euler = rows[0][3:6]
    data.lens = rows[0][6]
    data.dof.focus_distance, data.dof.aperture_fstop = rows[0][7:9]
    for i in range(3):
        keyframes(camera,'location',i,times,[r[i] for r in rows],True)
        keyframes(camera,'rotation_euler',i,times,[r[3+i] for r in rows],True)
    for i, field in enumerate(['lens','dof.focus_distance','dof.aperture_fstop','dof.use_dof']):
        keyframes(data,field,0,times,[r[6+i] for r in rows],True)
    names = ['Giriş','Yağmur','Telsiz','Masa','Sinyal','Zırh','Yatak','Saat','Plan','Pencere','Koridor','Vardiya']
    for i, first in enumerate(tour['starts']):
        name = names[i] if i < len(names) else '16'
        scene.timeline_markers.new(f'{i+1:02} · {name}', frame=max(1,first))
    scene.camera = camera
    scene.frame_set(1)
    assert (camera.location - Vector(rows[0][:3])).length < 1e-5


def verify(scene, tour):
    """Inspect stored animation and packed images after reopening the blend."""
    from math import degrees, atan
    assert scene.frame_end == len(tour['cameras'])
    assert scene.render.fps == tour['fps']
    assert len(scene.timeline_markers) == len(tour['starts'])
    assert len([o for o in scene.objects if o.type == 'CAMERA']) == 5
    assert all(image.packed_file for image in bpy.data.images if image.source == 'FILE')
    roots = {o['luma_entity']:o for o in scene.objects if 'luma_entity' in o and not o.parent}
    assert set(roots) == {row['entity'] for row in tour['models']}
    rotor = next(o for o in roots.values() if o.type == 'ARMATURE')
    assert 'Spin' in rotor.animation_data.action.name
    poses = []
    frames = {1,scene.frame_end}
    for first in tour['starts']:
        frames.update([max(1,first-1),first,first+1])
    for row in tour['models']:
        for name in ('start','end'):
            if row.get(name):
                frames.update([row[name]-1,row[name]])
    for frame in sorted(frames):
        scene.frame_set(frame)
        poses.append(tuple(tuple(b.rotation_quaternion) for b in rotor.pose.bones))
        camera = scene.camera
        x,y,z,u,v,w,fov,dist,stop = tour['cameras'][frame-1]
        assert (camera.location - Vector((x,-z,y))).length < 1e-5
        aim = camera.matrix_world.to_quaternion() @ Vector((0,0,-1))
        assert aim.dot(Vector((u-x,z-w,v-y)).normalized()) > .99999
        assert abs(degrees(2*atan(18/camera.data.lens)) - fov) < .0001
        assert camera.data.dof.use_dof == bool(dist or stop)
        if stop:
            assert abs(camera.data.dof.aperture_fstop - stop) < .0001
        if dist:
            assert abs(camera.data.dof.focus_distance - dist) < .0001
        for row in tour['models']:
            obj = roots[row['entity']]
            hidden = frame < row['start'] or frame >= row.get('end',float('inf'))
            assert obj.hide_render == hidden and obj.hide_viewport == hidden
            if not hidden:
                key = next(k for k in reversed(row['keys']) if k[0] <= frame)
                assert (obj.location - Vector((key[1],-key[3],key[2]))).length < 1e-4
                assert (obj.scale - Vector((key[4],key[6],key[5]))).length < 1e-4
                assert abs(obj.rotation_euler.z - key[7]) < 1e-4
    assert len(set(poses)) > 1, 'The fan is static'
    scene.frame_set(1)
    print('Checked',len(roots),'tracks,',len(frames),'frames and all packed textures')
