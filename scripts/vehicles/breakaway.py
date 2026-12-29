"""Recover authoring groups without resampling a single runtime vertex.
Blender -b --factory-startup -t 2 --python-exit-code 1 -P scripts/vehicles/breakaway.py -- NEW_JSON
"""
from pathlib import Path
import hashlib
import json
import struct
import sys

HERE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE / "atelier"))
import tools
import coachwork
import cabin
import powertrain
from mathutils import Matrix, Quaternion, Vector
import numpy as np


def bounds(points):
    points = points.astype("f8")
    low, high = points.min(axis=0), points.max(axis=0)
    return dict(center=np.round((high + low) / 2, 5).tolist(),
                size=np.round(high - low, 5).tolist())


def read(name):
    data = (HERE.parent.parent / "assets/vehicles" / (name + ".glb")).read_bytes()
    end = 20 + struct.unpack("<I", data[12:16])[0]
    doc = json.loads(data[20:end])
    binary = memoryview(data)[end+8:]

    def array(a, dim=1):
        entry = doc["accessors"][a]
        view = doc["bufferViews"][entry["bufferView"]]
        stride = view.get("byteStride")
        scalar = {5126:"<f4", 5123:"<u2", 5125:"<u4"}[entry["componentType"]]
        start = view.get("byteOffset", 0) + entry.get("byteOffset", 0)
        return np.ndarray((entry["count"], dim), scalar, buffer=binary, offset=start,
                          strides=(stride, np.dtype(scalar).itemsize) if stride else None)
    return doc, array, hashlib.sha256(data).hexdigest()


def kora():
    # The GLB exporter batches by material after recording the part names.
    # Tangent seams can split vertices but never change triangle order.
    groups = {
        "Matrix headlight": "bonnet", "Bonnet  /  ejector slots": "bonnet",
        "Carbon wing  /  swan brackets": "wing", "Auxiliary light bar": "light-bar",
        "Door mirrors": "mirror",
    }
    doc, arr, digest = read("kora")
    tools.asset("kora")
    coachwork.build()
    cabin.build()
    powertrain.build()
    ranges, counts = {}, {}
    for (part, mat), chunks in tools.parts["kora"].items():
        count = len(tools.merged(chunks)[3])
        start = counts.get(mat, 0)
        key = "bonnet" if mat == "bonnet" else groups.get(part)
        if key:
            ranges.setdefault(mat, []).append([start, count, key])
        counts[mat] = start + count
    boxes = {}
    for p in doc["meshes"][0]["primitives"]:
        name = doc["materials"][p["material"]]["name"]
        if name not in ranges:
            continue
        triangles = arr(p["indices"]).reshape(-1, 3)
        assert len(triangles) == counts[name], name
        verts = arr(p["attributes"]["POSITION"], 3)
        for start, count, key in ranges[name]:
            q = verts[triangles[start:start+count].ravel()].astype("f8")
            if key == "mirror":
                assert (np.abs(q[:,0])>.55).all()
                for sign, side in [(-1, "left"), (1, "right")]:
                    boxes.setdefault(key+"-"+side, []).append(q[q[:,0]*sign>0])
            else:
                boxes.setdefault(key, []).append(q)
    return dict(sha=digest, ranges=ranges,
                parts={k:bounds(np.vstack(v)) for k, v in boxes.items()})


def coupe():
    doc, arr, digest = read("coupe")
    groups = {"BodyHood":"hood", "BodyDoorLColor1":"door-left", "BodyDoorRColor1":"door-right"}
    boxes = {}

    def visit(i, parent, key=None):
        node = doc["nodes"][i]
        if "matrix" in node:
            m = node["matrix"]
            tr = Matrix([m[i:i+4] for i in range(0,16,4)]).transposed()
        else:
            x,y,z,w = node.get("rotation", [0,0,0,1])
            tr = Matrix.LocRotScale(Vector(node.get("translation", [0]*3)),
                                    Quaternion((w,x,y,z)), Vector(node.get("scale",[1]*3)))
        world = parent @ tr
        group = groups.get(node.get("name"), key)
        if group and "mesh" in node:
            for p in doc["meshes"][node["mesh"]]["primitives"]:
                q = arr(p["attributes"]["POSITION"], 3)
                boxes.setdefault(group, []).append(q @ np.array(world.to_3x3()).T + np.array(world.translation))
        for child in node.get("children", []):
            visit(child, world, group)
    for i in doc["scenes"][0]["nodes"]:
        visit(i, Matrix.Identity(4))
    return dict(sha=digest, groups=groups,
                parts={k:bounds(np.vstack(v)) for k,v in boxes.items()})


if __name__ == "__main__":
    result = {"coupe":coupe(), "kora":kora()}
    with Path(sys.argv[sys.argv.index("--")+1]).open("x") as out:
        json.dump(result, out, indent=2)
        out.write("\n")
