"""Run in Blender's background session. See ../README.md for the recipe."""
import sys
import json
import argparse
from pathlib import Path

sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(__file__).resolve().parent))
import tools
from export import export

def build():
    parser=argparse.ArgumentParser()
    parser.add_argument('directory',type=Path)
    parser.add_argument('--views',nargs='+',default=[])
    parser.add_argument('--ao',type=int,default=0)
    parser.add_argument('--size',type=int,default=1200)
    parser.add_argument('--samples',type=int,default=5)
    parser.add_argument('--blend',action='store_true')
    parser.add_argument('--clearance',action='store_true')
    parser.add_argument('--solo',action='store_true')
    parser.add_argument('--no-export',action='store_true')
    args=parser.parse_args(sys.argv[sys.argv.index('--')+1:])
    folder=args.directory.resolve()
    folder.mkdir(parents=True,exist_ok=True)
    import wheel
    wheel.build()
    links=[]
    if not args.solo:
        import suspension, coachwork, cabin, powertrain
        links=suspension.build()
        tools.asset("kora")
        coachwork.build()
        cabin.build()
        powertrain.build()
        if args.clearance:
            import clearance
            fit=clearance.inspect(links)
            (folder/'fit.json').write_text(json.dumps(fit,indent=2)+'\n',encoding='utf8')
        if not args.no_export:
            (folder/'rig.json').write_text(json.dumps(links,indent=2)+'\n',encoding='utf8')
    if not args.no_export:
        for name,source in tools.parts.items():
            export(folder/(name+'.glb'),name,source,args.ao)
    if args.views or args.blend:
        import studio
        studio.clear()
        studio.assemble(links,args)
        studio.stage()
        if args.blend:
            studio.bpy.context.preferences.filepaths.save_version=0
            studio.bpy.ops.wm.save_as_mainfile(filepath=str(folder/'Kora.blend'),compress=True)
        studio.render(folder,args)

if __name__=='__main__':
    build()
