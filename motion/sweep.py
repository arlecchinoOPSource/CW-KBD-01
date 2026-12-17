"""Check the player against all three cartridges on the saved animation.
Rigid motion only. Reuse mesh trees for identical component poses.
Run from the project directory with the animated blend open.
"""
import bpy, json, itertools
from pathlib import Path
from mathutils.bvhtree import BVHTree
from mathutils import Vector
S=bpy.context.scene
O=bpy.data.objects
deps=bpy.context.evaluated_depsgraph_get()
D=Path(__file__).resolve().parent
S.frame_set(1)
groups=sorted([c for c in S.collection.children if c.name.startswith('05')],key=lambda c:c.name)
roots=[next(o for o in c.objects if not o.parent) for c in groups]
def solid(o): return o.type in ('MESH','CURVE','FONT') and not o.hide_render
def bounds(v):
    return tuple((min(u),max(u)) for u in zip(*v))
def extent(o):
    return bounds(o.matrix_world@Vector(p) for p in o.bound_box)
def union(rows):
    return tuple((min(a[0] for a in row), max(a[1] for a in row)) for row in zip(*rows))
def hits(a,b):
    return a[0][0]<=b[0][1] and a[0][1]>=b[0][0] and a[1][0]<=b[1][1] and a[1][1]>=b[1][0] and a[2][0]<=b[2][1] and a[2][1]>=b[2][0]
def tree(obj):
    eo=obj.evaluated_get(deps)
    mesh=eo.to_mesh()
    try:
        return BVHTree.FromPolygons([eo.matrix_world@v.co for v in mesh.vertices],[p.vertices[:] for p in mesh.polygons])
    finally:eo.to_mesh_clear()
def sig(obj):
    return tuple(x for row in obj.matrix_world for x in row)
def maker():
    cache={}
    def solid_tree(o):
        key=sig(o)
        if o not in cache or cache[o][0]!=key:
            cache[o]=(key,tree(o))
        return cache[o][1]
    return solid_tree
solid_tree=maker()
carts={root:[o for o in root.children_recursive if solid(o)] for root in roots}
base=[o for o in S.objects if solid(o) and not o.users_collection[0].name.startswith(('05','15'))]
actuated=[o for o in base if o.animation_data]
dynamic=set(o for a in actuated for o in [a,*a.children_recursive] if solid(o))
baseboxes={o:extent(o) for o in base}
crossings=[]
report={'blender':bpy.app.version_string,'frames':900,'sample_interval_frames':0.5,'chassis_objects':len(base),'cartridge_members':[len(carts[o]) for o in roots]}
seen=set()
narrow=0
poses=0
backdrop=extent(O['Backdrop'])[2][1]
clearance=1000
allbase=union(baseboxes.values())
for tick in range(2,1801):
    f=tick//2
    S.frame_set(f,subframe=.5*(tick%2))
    for o in dynamic:baseboxes[o]=extent(o)
    if tick<3 or tick%60==0:allbase=union([allbase,union(baseboxes.values())])
    act=tuple(sig(o) for o in actuated)
    for root in roots:
        key=(root.name,sig(root),act)
        if key in seen:continue
        seen.add(key)
        members=[(o,extent(o)) for o in carts[root]]
        region=union([b for o,b in members])
        clearance=min(clearance,region[2][0]-backdrop)
        if not hits(region,allbase):continue
        subset=[(obj,bb) for obj,bb in baseboxes.items() if hits(region,bb)]
        if not subset:continue
        poses+=1
        for o,b in members:
            for obj,bb in subset:
                if not hits(b,bb):continue
                narrow+=1
                if solid_tree(o).overlap(solid_tree(obj)):
                    crossings.append([tick/2,o.name,obj.name])
    if tick%400==0:print('Pose',tick/2,narrow,len(crossings),flush=True)
report.update(samples=1799,unique_cartridge_and_control_poses=len(seen),near_player_poses=poses,component_mesh_pair_tests=narrow,mesh_crossings=crossings,lower_bound_stage_clearance_mm=round(clearance,4))
print(str(report)[:900],flush=True)
(D/'sweep.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
assert not crossings and clearance>=0
