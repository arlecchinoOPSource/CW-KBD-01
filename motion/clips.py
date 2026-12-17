"""Play every isolated clip on its Blender control and record the local channel at 60 Hz.
Use on a fresh reload of CW-01-Phase-5.blend. Nothing is saved to the blend.
"""
import bpy, math, json
from pathlib import Path
D=Path(__file__).resolve().parent
S=bpy.context.scene
O=bpy.data.objects
metadata=json.loads((D/'timeline.json').read_text())
carts=[O[o] for o in metadata['actions'] if 'CART • lift' in o]
r=math.radians(130)
extent={'Z key':(13.3,16.8),'Eject':(12.4,13.4),'On':(40.7,47.3),'Off':(40.7,47.3),'Volume sweep':(-r,r),'Lift':(10,30),'Seat':(10,30)}
report={'fps':60,'space':'Blender local','first_sample_time_seconds':0,'clips':[]}
for title in metadata['clips']:
    act=bpy.data.actions[title]
    name=title.split('/')[-1].strip()
    frames=list(range(int(act.frame_range[0]),int(act.frame_range[1])+1))
    bindings=[o.name for o in carts] if name in ('Lift','Seat') else [act['Control']]
    curves=[c for layer in act.layers for strip in layer.strips for bag in strip.channelbags for c in bag.fcurves]
    assert len(curves)==1
    fc=curves[0]
    expected=[fc.evaluate(t) for t in frames]
    limits=extent['Z key'] if name.endswith(' press') else extent[name]
    assert max(abs(a-b) for a,b in zip((min(expected),max(expected)),limits))<.0001
    for target in bindings:
        obj=O[target]
        action=obj.animation_data.action
        obj.animation_data.action=act
        obj.animation_data.action_slot=act.slots[0]
        for t,v in zip(frames,expected):
            S.frame_set(t)
            sample=getattr(obj,fc.data_path)[fc.array_index]
            assert abs(sample-v)<.0001,(name,target,t,v,sample)
        obj.animation_data.action=action
        obj.animation_data.action_slot=action.slots[0]
    report['clips'].append(dict(action=title,objects=bindings,channel=fc.data_path,axis='XYZ'[fc.array_index],units='radians' if fc.data_path=='rotation_euler' else 'mm',duration_s=round((len(frames)-1)/60,6),values=[round(v,7) for v in expected]))
assert len(report['clips'])==10
print('Tested',len(report['clips']),'Blender actions /',sum(len(c['objects']) for c in report['clips']),'bindings')
(D/'clip_samples.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
