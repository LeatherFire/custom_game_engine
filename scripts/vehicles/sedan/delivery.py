"""Export local geometry and the authoring rig in one pass.
A normal scene only loads the selected grille. Both are supplied for editing.
"""
import json
from math import degrees
from layout import *
import surfaces,console
from running import resource, location, wheel_sets
from export import export

def rig():
    panels=[]
    for name,pivot,axis,angle,seconds,cut in panel_specs():
        panel=dict(id=name,model=resource(name))
        if angle:
            panel.update(pivot=location(pivot-Y*RIDE),axis=location(axis),
                         angleDeg=angle,seconds=seconds)
        if cut:panel['cutaway']=True
        if name in DOOR:panel['upperModel']=resource(name+'-upper')
        panels.append(panel)
    panels.append(dict(id='grille',model=resource('grille')))
    wheels=wheel_sets()
    for w in wheels:
        front=w['axle']==0
        w.update(steer=int(front),driven=not front,mass=24.5,
            brakeTorque=2110 if front else 1440,handbrakeTorque=0 if front else 2660,
            spring=36800 if front else 33100,compressionDamping=2780 if front else 2580,
            reboundDamping=4360 if front else 3980,raise_=.075,drop=.102,
            grip=.94,slipPeak=.117,cornerPeakDeg=7.6)
        w['raise']=w.pop('raise_')
    def dial(name):
        pivot,axis,angle=console.instrument_slots()[name]
        return dict(model=resource(name),pivot=location(pivot-Y*RIDE),
                    axis=location(axis),angleDeg=round(degrees(angle),4))
    def spot(gear): return location(console.marker(gear)-Y*RIDE)
    cluster=dict(steeringWheel=dial('steering'),speedometer=dial('speed'),
                 fullScaleMps=round(console.FULL_MPH*.44704,5),
                 selector=dict(model=resource('selector'),reverse=spot(-1),neutral=spot(0),drive=spot(1)))
    return dict(chassis=resource('chassis'),panels=panels,instruments=cluster,
        size=[1.79,.743,4.89],mass=1810,centerOfMass=[0,-.091,-.167],
        dragArea=.741,downforceArea=.026,rolling=.014,antiRoll=9560,
        maxSteerDeg=30,steerRate=2.88,speedSensitivity=.00249,abs=True,tractionControl=True,
        engine=dict(idleRpm=675,maxRpm=5750,inertia=.388,braking=57,
                    torqueCurve=[[0,192],[675,223],[1450,315],[2400,355],
                                 [3350,381],[4120,370],[4890,342],[5320,319],[5750,278]]),
        transmission=dict(ratios=[2.84,1.55,1.,.70],reverse=2.32,finalDrive=3.27,
            efficiency=.895,upRpm=5280,downRpm=1850,shiftTime=.28,clutchTorque=493,
            frontSplit=0,differential='open'),
        lamps=dict(brake=dict(materials=['stop'],on=3.6,off=.018),
                   reverse=dict(materials=['back-up'],on=4.5,off=0)),
        wheels=wheels)

def save(out,rays):
    origins={'grille':Y*RIDE,'honeycomb':Y*RIDE,'chassis':Y*RIDE}
    for name,pivot,axis,angle,*_ in panel_specs():
        origins[name]=pivot if angle else Y*RIDE
    origins.update({key:pos for key,(pos,*_) in console.instrument_slots().items()})
    origins['selector']=console.marker(1)
    for key,source in sorted(parts.items()):
        group=key.removesuffix('-upper')
        if group in origins:
            origin=np.array(origins[group])
            # Never overwrite the Blender master. Normals, charts and
            # topology are invariant under this change of local origin.
            source={pair:[(np.asarray(p)-origin,n,uv,f) for p,n,uv,f in chunks]
                    for pair,chunks in source.items()}
        radius={'chassis':.12,'shell':.113,'interior':.084,'wheel':.063,
                'hub':.057,'hub-right':.057}.get(key,.063 if key in origins else None)
        export(out/(key+'.glb'),key,source,rays if radius else 0,
               maps=surfaces.maps,occlusion_radius=radius)
    (out/'rig.json').write_text(json.dumps(rig(),indent=2,allow_nan=False)+'\n')
