import bpy as b, bmesh, json, math
from mathutils.bvhtree import BVHTree
from mathutils import Vector
s=b.context.scene
d=b.context.evaluated_depsgraph_get()
def tree(o,audit=False):
 a=o.evaluated_get(d);m=a.to_mesh()
 v=[a.matrix_world@v.co for v in m.vertices]
 t=BVHTree.FromPolygons(v,[f.vertices[:] for f in m.polygons])
 if audit:
  for i in range(3):
   lo[i]=min(lo[i],min(p[i] for p in v));hi[i]=max(hi[i],max(p[i] for p in v))
  if o.type=='MESH' and not o.get('Surface') and not o.users_collection[0].name.startswith('05') and not o.name.startswith(('Logic','Dock ID')):
   bm=bmesh.new();bm.from_mesh(m)
   bad=sum(not e.is_manifold for e in bm.edges);vol=bm.calc_volume(signed=True)
   if bad or vol<=0:issues.append([o.name,bad,round(vol,4)])
   bm.free()
  stats['triangles']+=sum(len(f.vertices)-2 for f in m.polygons)
 a.to_mesh_clear()
 return t
lo=[1e3]*3;hi=[-1e3]*3;issues=[];stats={'triangles':0,'scope':'Body with Terminal docked. Excludes stage and spare cartridges. Mesh closure excludes planar lettering and separate cartridge audit.'}
alltrees={o:tree(o,True) for o in s.objects if o.type in ["MESH","CURVE"] and not o.users_collection[0].name.startswith(("05B","05C","15"))}
stats.update(geometry_objects=len(alltrees),dimensions_mm=[round(y-x,3) for x,y in zip(lo,hi)],mesh_issues=issues,external_paths=b.utils.blend_paths(absolute=True,packed=False))
print('STATS',stats,flush=True)
report={}
def travel(name,axis,total,num):
 ob=b.data.objects[name]; members=[o for o in [ob,*ob.children_recursive] if o in alltrees]
 fixed={o.name:t for o,t in alltrees.items() if o not in members}
 prop=ob.rotation_euler if axis=='spin' else ob.location
 k=1 if axis=='Y' else 2
 init=prop[k]
 conflicts={}
 for i in range(num):
  mm=total*i/(num-1)
  prop[k]=math.radians(mm-135) if axis=='spin' else init+mm
  b.context.view_layer.update()
  for o in members:
   t=tree(o)
   for n,test in fixed.items():
    if t.overlap(test):
     key=o.name+' / '+n
     if key not in conflicts:conflicts[key]=[]
     conflicts[key].append(round(mm,3))
 prop[k]=init;b.context.view_layer.update()
 report[name]=dict(axis=axis,travel=total,samples=num,surface_intersections=conflicts)
 print(name,conflicts,flush=True)
for n in ('Previous','Next','Mute','Preview'):travel(n,'Z',-3.5,15)
travel('Eject','Z',-1,11)
travel('Power slider','Y',-6.6,12)
travel('DOOR • lift -Z','Z',-15,16)
travel('PACK • lift -Z','Z',-15,16)
travel('Volume','spin',270,19)
# Probe through the speaker and louvre patterns in the evaluated panels only.
def passed(name,pts,vec):
 t=alltrees[b.data.objects[name]]
 return sum(t.ray_cast(p,vec)[0] is None for p in pts)
stats['clear_speaker_centres']=passed('Faceplate • 84 bores',[(-1+2.9*i,-41+j*2.85,19) for i in range(14) for j in range(6)],(0,0,-1))
stats['clear_vent_centres']=passed('Expansion housing',[(24,6+4*i,-22) for i in range(11)],(0,0,1))
stats['sampled_motion']=report
print('Clear',stats['clear_speaker_centres'],stats['clear_vent_centres'])
with open('controls.json','w') as f:json.dump(stats,f,indent=2,ensure_ascii=False)
