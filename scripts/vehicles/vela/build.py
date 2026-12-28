import sys
from pathlib import Path
sys.dont_write_bytecode=True
here=Path(__file__).resolve().parent
sys.path[:0]=[str(here),str(here.parent/'atelier')]
from shell import *

args=sys.argv[sys.argv.index('--')+1:]
out=Path(args[0])
sample='--sample' in args
body(out/'base.glb',sample,out/'arches.glb')
if sample:
    def row(axis,values):
        print(f'{axis:6.2f}',*(f'{v:5.3f}' if v is not None else '  -  ' for v in values))
    for s in [-1,1]:
        print("FASCIA",s)
        for y in np.arange(.1,.951,.05):
            row(y,[panel(x,y,s) for x in np.arange(0,1.11,.1)])
        print("TOP",s)
        for z in np.arange(1.3,2.450,.075):
            row(z*s,[top(x,z*s) for x in np.arange(0,1.11,.1)])
    print("SIDE")
    for y in np.arange(.1,1.01,.1):
        row(y,[side(z,y,1) for z in np.arange(-1.0,1.1,.2)])
else:
    import detail
    detail.build(out,16 if '--ao' in args else 0)
    if '--clearance' in args or '--debug' in args:
        import sweep
        fit=sweep.inspect(out/'arches.glb','--debug' in args)
        (out/'fit.json').write_text(json.dumps(fit,indent=2)+'\n',encoding='utf8')
