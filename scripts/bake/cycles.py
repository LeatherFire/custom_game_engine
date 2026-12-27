"""Bake diffuse incident light for rigid glTF charts. Run in a separate
background Blender. The caller supplies world-space placements and lights.
Coordinates stay Y-up, even in Blender. No camera or beauty plate is used.
"""
import argparse
import json
from pathlib import Path
import struct
import sys
import time
import bpy
from mathutils import Vector
import numpy as np


def read(path):
    glb = Path(path).read_bytes()
    assert glb[:4] == b'glTF'
    n = struct.unpack_from('<I', glb, 12)[0]
    doc = json.loads(glb[20:20+n])
    binary = memoryview(glb)[28+n:]

    def get(index):
        a = doc['accessors'][index]
        b = doc['bufferViews'][a['bufferView']]
        offset = b.get('byteOffset', 0) + a.get('byteOffset', 0)
        dtype = {5121:'u1',5123:'<u2',5125:'<u4',5126:'<f4'}[a['componentType']]
        dim = {'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
        values = np.ndarray((a['count'],dim),dtype=dtype,buffer=binary,offset=offset,
                            strides=(b.get('byteStride',dim*np.dtype(dtype).itemsize),np.dtype(dtype).itemsize))
        if a.get('normalized'):
            values = values.astype(np.float32) / np.iinfo(dtype).max
        return values
    return doc, get


def mesh_parts(obj):
    doc, attr = read(obj['path'])
    world = np.array(obj['matrix'], dtype=np.float32).reshape(4,4)
    normal = np.linalg.inv(world[:3,:3]).T
    # The procedural builder flattens rigid transforms into mesh coordinates.
    for prim in doc['meshes'][0]['primitives']:
        m = doc['materials'][prim['material']]
        ext = m.get('extensions', {})
        if m.get('alphaMode') == 'BLEND' or 'KHR_materials_transmission' in ext:
            continue
        light = ext.get('LUMA_lightmap')
        a = prim['attributes']
        uv, name = None, None
        if light:
            uv = attr(a['TEXCOORD_1']).copy()
            uv[:,1] = 1-uv[:,1]
            ix = light['texture']['index']
            name = Path(doc['images'][doc['textures'][ix]['source']]['uri']).stem.removesuffix('-light')
        p = attr(a['POSITION']) @ world[:3,:3]+world[3,:3]
        n = attr(a['NORMAL']) @ normal
        n /= np.maximum(1e-9,np.linalg.norm(n,axis=1))[:,None]
        pbr = m['pbrMetallicRoughness']
        albedo = np.array(pbr['baseColorFactor'][:3], dtype=np.float32)
        # Diffuse bounce tint. Low-frequency reflectance only. Normal maps,
        # gloss, texture, metal, moving lights and specular stay in Luma.
        if 'baseColorTexture' in pbr:
            ix = pbr['baseColorTexture']['index']
            path = Path(obj['path']).parent/doc['images'][doc['textures'][ix]['source']]['uri']
            albedo *= average(path)
        if 'COLOR_0' in a:
            albedo *= attr(a['COLOR_0'])[:,:3].mean(axis=0)
        yield name, (p,n,uv,attr(prim['indices']).reshape(-1,3),albedo)


averages = {}
def average(path):
    if path not in averages:
        image = bpy.data.images.load(str(path.resolve()))
        image.scale(24,24)
        averages[path] = np.array(image.pixels[:]).reshape(-1,4).mean(axis=0)[:3]
        bpy.data.images.remove(image)
    return averages[path]


def merge(scene, name, parts, image):
    mesh = bpy.data.meshes.new(name)
    points, normals, uvs, faces, colours = zip(*parts)
    offsets = np.cumsum([0]+[len(a) for a in points[:-1]])
    idx = np.concatenate([f+offset for f, offset in zip(faces,offsets)]).astype('i')
    xyz = np.concatenate(points).astype('f')
    ns = np.concatenate(normals).astype('f')
    mesh.vertices.add(len(xyz))
    mesh.vertices.foreach_set('co',xyz.ravel())
    mesh.loops.add(idx.size)
    mesh.loops.foreach_set('vertex_index',idx.ravel())
    mesh.polygons.add(len(idx))
    mesh.polygons.foreach_set('loop_start',np.arange(0,idx.size,3,dtype='i'))
    mesh.polygons.foreach_set('use_smooth',np.ones(len(idx),dtype=bool))
    mesh.update()
    mesh.normals_split_custom_set_from_vertices(ns)
    if image:
        coords = np.concatenate(uvs)[idx.ravel()].astype('f')
        layer = mesh.uv_layers.new(name='Incident')
        layer.uv.foreach_set('vector',coords.ravel())
    # Corner colors store the mean bounce tint per material. A single
    # Cycles mesh per atlas keeps synchronization and bake setup bounded.
    color = mesh.color_attributes.new(name='Reflectance',type='FLOAT_COLOR',domain='POINT')
    rgb = np.repeat(colours,[len(a) for a in points],axis=0)
    rgba = np.column_stack([np.clip(rgb,0,1),np.ones(len(xyz))]).astype('f')
    color.data.foreach_set('color',rgba.ravel())
    mat = bpy.data.materials.new(name)
    mat.use_nodes=True
    tree = mat.node_tree
    tree.nodes.clear()
    out = tree.nodes.new('ShaderNodeOutputMaterial')
    bsdf = tree.nodes.new('ShaderNodeBsdfDiffuse')
    tint = tree.nodes.new('ShaderNodeVertexColor')
    tint.layer_name='Reflectance'
    tree.links.new(tint.outputs['Color'],bsdf.inputs['Color'])
    tree.links.new(bsdf.outputs[0],out.inputs[0])
    if image:
        target = tree.nodes.new('ShaderNodeTexImage')
        target.image = image
        tree.nodes.active=target
    mesh.materials.append(mat)
    obj = bpy.data.objects.new(name,mesh)
    scene.collection.objects.link(obj)
    return obj


def area(scene, pos, target, width, height, watts, rgb, long_axis=(1,0,0)):
    data = bpy.data.lights.new('Area', type='AREA')
    data.energy = watts
    data.color = rgb
    data.shape = 'RECTANGLE' if height else 'DISK'
    data.size=width
    if height:
        data.size_y=height
    light = bpy.data.objects.new('Area',data)
    scene.collection.objects.link(light)
    light.location=pos
    z=(Vector(pos)-Vector(target)).normalized()
    y=z.cross(Vector(long_axis)).normalized()
    x=y.cross(z)
    from mathutils import Matrix
    light.rotation_euler=Matrix([x,y,z]).transposed().to_euler()


def bake(layout, lights, options):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene=bpy.context.scene
    scene.render.engine='CYCLES'
    scene.cycles.samples=options.samples
    scene.cycles.seed=16
    scene.cycles.max_bounces=4
    scene.cycles.diffuse_bounces=4
    scene.cycles.use_adaptive_sampling=False
    scene.cycles.sample_clamp_indirect=6
    if options.device=='METAL':
        prefs=bpy.context.preferences.addons['cycles'].preferences
        prefs.compute_device_type='METAL'
        devices=prefs.get_devices_for_type('METAL')
        assert any(d.type=='METAL' for d in devices)
        for d in devices:
            d.use=d.type=='METAL'
        scene.cycles.device='GPU'
    groups={}
    exclude=set(lights['exclude'])
    for obj in layout['objects']:
        if obj['id'] in exclude:
            continue
        for name,part in mesh_parts(obj):
            groups.setdefault(name,[]).append(part)
    targets={}
    active=set(options.only or layout['layout'])
    for name,parts in groups.items():
        image=None
        if name in active:
            size=layout['layout'][name]['size']//options.divisor
            image=bpy.data.images.new(name,width=size,height=size,float_buffer=True,alpha=True)
            image.colorspace_settings.name='Non-Color'
        obj=merge(scene,name or 'Shadow casters',parts,image)
        if image:
            targets[name]=(obj,image)
    assert set(targets)==active
    for light in lights['lamps']:
        area(scene,*light)
    for name,(obj,im) in targets.items():
        t0=time.time()
        bpy.ops.object.select_all(action='DESELECT')
        bpy.context.view_layer.objects.active=obj
        obj.select_set(True)
        margin=max(1,layout['layout'][name]['gutter']//options.divisor)
        print('Bake',name,im.size[:],options.samples,options.device,flush=True)
        bpy.ops.object.bake(type='DIFFUSE',pass_filter={'DIRECT','INDIRECT'},margin=margin,
                            margin_type='EXTEND',use_clear=True)
        width,height=im.size
        pixels=np.empty(width*height*4,dtype='f')
        im.pixels.foreach_get(pixels)
        rgba=pixels.reshape(height,width,4)[::-1]
        rgb=rgba[:,:,:3]
        assert np.isfinite(rgb).all() and rgb.max()>0
        print('Incident',name,np.quantile(rgb,[.5,.9,.98,.999,1]),round(time.time()-t0,2),'s',flush=True)
        if options.linear:
            np.save(str(options.output/name),rgba)
        sys.dont_write_bytecode=True
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        if options.denoise:
            from denoise import lightmap
            rgb=lightmap(rgb)
        from irradiance import save
        save(options.output/(name+'-light.png'), rgb, layout['range'])


if __name__=='__main__':
    args=argparse.ArgumentParser()
    args.add_argument('layout',type=Path)
    args.add_argument('lamps',type=Path)
    args.add_argument('output',type=Path)
    args.add_argument('--divisor',type=int,default=1)
    args.add_argument('--samples',type=int,default=64)
    args.add_argument('--device',choices=['METAL','CPU'],default='CPU')
    args.add_argument('--only',nargs='+')
    args.add_argument('--denoise',action='store_true')
    args.add_argument('--linear',action='store_true')
    options=args.parse_args(sys.argv[sys.argv.index('--')+1:])
    options.output.mkdir(parents=True,exist_ok=True)
    bake(json.loads(options.layout.read_text()),json.loads(options.lamps.read_text()),options)
