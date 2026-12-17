"""Verify the saved animation at all frames and sample halfway between frames."""
import bpy, json, math, itertools
from mathutils import Vector
from pathlib import Path
from bpy_extras.object_utils import world_to_camera_view
D=Path(__file__).resolve().parent
O=bpy.data.objects
S=bpy.context.scene
data=json.loads((D/'timeline.json').read_text())
moving=[O[n] for n in data['actions']]
carts=[o for o in moving if 'CART • lift' in o.name]
assert len(carts)==3
parts=[o for o in moving if o not in carts]
assert all(n not in O for n in ['Print • VOL','Print • K16','Print • OUT','Print • ON','Up'])
assert 'Print • ON.001' in O
assert S.frame_start==1 and S.frame_end==900 and S.render.fps==60
missing=bpy.utils.blend_paths(absolute=True,packed=False)
assert not missing,missing
assert all(bpy.data.actions.get(t) and bpy.data.actions[t].use_fake_user for t in data['clips'])
display=O['Display • 66 x 18'].active_material.node_tree.nodes
lamp=O['Indicator'].active_material.node_tree.nodes['Principled BSDF']
assert display['LED data'].image.packed_file
states=json.loads((D/'matrix.json').read_text())['states']
changes=dict(data['display'])
def box(points):
    return [(min(p),max(p)) for p in zip(*points)]
def corners(bounds):
    return [Vector(a) for a in itertools.product(*bounds)]
def bounds_for(obj):
    inv=obj.matrix_world.inverted()
    return box([inv @ ch.matrix_world @ Vector(v) for ch in obj.children_recursive if ch.type in ['FONT','MESH','CURVE'] and not ch.hide_render for v in ch.bound_box])
local=[bounds_for(o) for o in carts]
print(local,flush=True)
def separate(a,b):
    # Oriented boxes, 6 face normals and up to 9 cross-product axes
    A,X=a
    B,Y=b
    axes=X+Y+[x.cross(y).normalized() for x in X for y in Y if x.cross(y).length>1e-6]
    def gap(n):
        pa=[v.dot(n) for v in A]
        pb=[v.dot(n) for v in B]
        return max(min(pa)-max(pb),min(pb)-max(pa))
    return max(map(gap,axes))
def snap():
    v=[x for o in moving for r in o.matrix_world for x in r]
    v+=list(display['LED frame'].inputs[2].default_value)
    v.extend(lamp.inputs['Base Color'].default_value)
    v.extend([lamp.inputs['Emission Strength'].default_value,display['Principled BSDF'].inputs['Emission Strength'].default_value])
    return [round(x,5) for x in v]
S.frame_set(1)
start=snap()
min_margin=1
min_sep=100
paths={o.name:[] for o in parts}
rests={}
fail=[]
for tick in range(2,1801):
    f=tick//2
    S.frame_set(f,subframe=(tick%2)*.5)
    if f in changes: state=changes[f]
    idx=states.index(state)
    u,v,_=display['LED frame'].inputs[2].default_value
    assert abs(u-.2*(idx%5))<.0001 and abs(v-.125*(7-idx//5))<.0001, (f,state,u,v)
    bounds=[]
    for o,dims in zip(carts,local):
        pts=[o.matrix_world @ co for co in corners(dims)]
        b=box(pts)
        bounds.append((pts, [x.normalized() for x in o.matrix_world.to_3x3().col]))
        for co in pts:
            p=world_to_camera_view(S,S.camera,co)
            min_margin=min(min_margin,p.x,1-p.x,p.y,1-p.y)
        if b[0][0]<56 and b[2][0]<22.05:
            if (o.location.xy-Vector((6,9))).length>.001 or o.location.z<9.999 or o.rotation_euler.to_matrix().to_quaternion().angle>.0001:
                fail.append((tick/2,o.name,tuple(o.location)))
    for a,b in itertools.combinations(bounds,2):
        sep=separate(a,b)
        if sep<=0: print('overlap',tick/2,sep,flush=True)
        min_sep=min(min_sep,sep)
    for o in parts:
        paths[o.name].append(tuple(o.location)+tuple(map(math.degrees,o.rotation_euler)))
    if f in (1,102,398,534,670,806,900) and tick%2==0:
        rests[f]=[o['Series'] for o in carts if (o.location-Vector((6,9,10))).length<.001]
end=snap()
ranges={n:dict((k,[round(a,4),round(b,4)]) for k,(a,b) in zip(['X','Y','Z','Rx','Ry','Rz'],box(v)) if b-a>.0001) for n,v in paths.items()}
report=dict(frames=900,poses=1799,actions=len(bpy.data.actions),clips=len(data['clips']),markers=len(S.timeline_markers),loop_closed=start==end,positions=rests,motions=ranges,min_cart_box_separation_mm=round(min_sep,4),min_camera_edge_fraction=round(min_margin,5),outside_safe_corridor=len(fail),unpacked_dependencies=missing,display_matches_timeline=True)
print(json.dumps(report,ensure_ascii=False,indent=1))
print(fail[:3])
assert [a for a in rests.values()]==[[carts[q]['Series']] for q in (0,0,1,0,2,0,0)]
assert start==end and min_sep>0 and min_margin>0 and not fail
assert len(ranges)==7
assert all(ranges[n]['Z']==[13.3,16.8] for n in data['keys'])
assert ranges['Eject']['Z']==[12.4,13.4] and ranges['Power slider']['Y']==[40.7,47.3]
assert max(map(abs,ranges['Volume']['Rz']))<=130.001
(D/'checks.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')

