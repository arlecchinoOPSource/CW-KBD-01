import bpy as b,bmesh,math,json,sys
from mathutils import Vector
from mathutils.bvhtree import BVHTree
s=b.context.scene;d=b.context.evaluated_depsgraph_get()
groups=sorted([c for c in s.collection.children if c.name.startswith('05')],key=lambda c:c.name)
def geom(c):return [o for o in c.objects if o.type in ('MESH','CURVE')]
def verts(o):
 a=o.evaluated_get(d);m=a.to_mesh()
 v=[a.matrix_world@u.co for u in m.vertices];faces=[list(f.vertices) for f in m.polygons]
 a.to_mesh_clear();return v,faces
def tree(o):
 v,f=verts(o);return BVHTree.FromPolygons(v,f)
fixed={o.name:tree(o) for c in s.collection.children if not c.name.startswith(('05','15')) for o in geom(c)}
log={'dependencies':list(b.utils.blend_paths(absolute=True,packed=False)), 'cartridges':{}}
for c in groups:
 p=next(o for o in c.objects if o.parent is None)
 p.location=(6,9,10);p.rotation_euler=(0,0,0);b.context.view_layer.update()
 objects=geom(c)
 members={o:tree(o) for o in objects}
 issues=[];internal=[];bound=[];shell=[];tris=0
 for o in objects:
  v,f=verts(o);bound.extend(v)
  tris+=sum(len(q)-2 for q in f)
  if any(k in o.name for k in ['Upper shell','Lower shell','FR4']):
   bm=bmesh.new()
   a=o.evaluated_get(d);m=a.to_mesh();bm.from_mesh(m)
   if not all(e.is_manifold for e in bm.edges) or bm.calc_volume(signed=True)<=0:issues.append(o.name)
   bm.free();a.to_mesh_clear()
   if 'shell' in o.name:shell.extend(v)
  if not o.parent.name.endswith('board'):continue
  for q in objects:
   if q.parent!=o.parent and members[o].overlap(members[q]):internal.append([o.name,q.name])
 def dims(points):return [round(max(v[i] for v in points)-min(v[i] for v in points),4) for i in range(3)]
 # Test alignment at each spring centre along the normal of the PCB
 lands=next(t for o,t in members.items() if o.name.endswith('Fingers'))
 gaps=[]
 for i in range(16):
  x=6+(i-7.5)*2.54
  pad=lands.ray_cast((x,-9.75,7.8),(0,0,1))[0]
  spring=fixed['Spring tips'].ray_cast((x,-9.75,8.75),(0,0,-1))[0]
  gaps.append(round(pad.z-spring.z,4) if pad and spring else None)
 collisions=[]
 for j in range(21):
  p.location.z=10+j;b.context.view_layer.update()
  for o in objects:
   t=tree(o)
   for name,u in fixed.items():
    if t.overlap(u):collisions.append([j,o.name,name])
 info={'moulding_mm':dims(shell),'including_grip_mm':dims(bound),'triangles':tris,'shell_or_PCB_edge_issues':issues,'board_to_shell_crossings':internal,'pin_to_pad_gap_mm':gaps,'lift_positions_mm':list(range(21)),'intersections_with_player':collisions}
 log['cartridges'][p['Series']]=info;print(p['Series'],str(info)[:1400],flush=True)
print('Dependencies',log['dependencies'])
with open('validation.json','w') as file:json.dump(log,file,indent=2,ensure_ascii=False)
