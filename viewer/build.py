import bpy as B,numpy as np,json,struct,math,collections
from mathutils import Matrix
from pathlib import Path
assert B.app.version[:2]==(5,4),'Masters are Blender 5.4 files. Older Blender loses data; see README.'
s=B.context.scene;O=B.data.objects;s.frame_set(102)
info=json.load(open('../motion/timeline.json'))
names=['Previous','Next','Mute','Preview','Power','Volume','Eject','Terminal','Mint','Velvet','Indicator','Display']
roots=dict(zip(names,[O[x] for x in list(info['actions'])+['Indicator','Display • 66 x 18']]))
parts={o:k for k,v in roots.items() for o in [v,*v.children_recursive]}
objs=[o for o in s.objects if o.type in ('MESH','CURVE','FONT') and not o.hide_render and o.name!='Backdrop']
d=B.context.evaluated_depsgraph_get()
def count(o):
 a=o.evaluated_get(d);m=a.to_mesh();n=len(m.loop_triangles);a.to_mesh_clear();return n
before=sum(map(count,objs))
keep=[]
for o in objs:
 g=o.users_collection[0].name
 if g.startswith(('10 ','12 ')):continue
 small=any(x in o.name for x in ['Leads','SMT','ridge','Grip rib','land','SMD','Resistor','Chip','Capacitor','Spring tips','Collars','Trace','pins','IC ','IC.'])
 for mod in o.modifiers:
  if mod.type=='BEVEL':
   mod.segments=2 if o.name in ['Previous','Next','Mute','Preview','Lower tub','Volume'] else 1
   if small or max(o.dimensions)<4:mod.show_viewport=False
 if o.type=='CURVE':o.data.resolution_u=min(3,o.data.resolution_u);o.data.bevel_resolution=min(1,o.data.bevel_resolution)
 if o.type=='MESH' and len(o.data.polygons)>300 and not o.get('Surface') and not o.name.startswith('Print'):
  mod=o.modifiers.new('LOD','DECIMATE')
  mod.ratio=.16 if 'Cross drive' in o.name else .53 if 'bores' in o.name else .45
 keep.append(o)
B.context.view_layer.update()
C=Matrix(((1,0,0),(0,0,1),(0,-1,0)))
def pose(o):
 m=o.matrix_world;q=(C@m.to_quaternion().to_matrix()@C.inverted()).to_quaternion()
 return list(C@m.translation*.001),[q.x,q.y,q.z,q.w]
nodes=[];meshes=[];views=[];access=[];materials=[];animations=[];raw=bytearray()
def view(a):
 i=len(views);views.append(dict(buffer=0,byteOffset=len(raw),byteLength=len(a)));raw.extend(a);raw.extend(bytes(-len(raw)%4));return i
def acc(a,t='f',bounds=False):
 a=np.array(a,dtype=t);n=a.shape[1] if a.ndim>1 else 1
 v=dict(bufferView=view(a.tobytes()),componentType={'f':5126,'B':5121,'I':5125,'H':5123}[t],count=len(a),type=['','SCALAR','VEC2','VEC3','VEC4'][n])
 if bounds:v.update(min=a.reshape(-1,n).min(axis=0).tolist(),max=a.reshape(-1,n).max(axis=0).tolist())
 if t=='B':v['normalized']=True
 access.append(v);return len(access)-1
batches=collections.defaultdict(list)
for o in keep:
 k=parts.get(o,'Chassis');a=o.evaluated_get(d);m=a.to_mesh()
 if not len(m.loop_triangles):a.to_mesh_clear();continue
 tr=a.matrix_world
 if k in roots:
  p=roots[k].matrix_world;tr=(Matrix.Translation(p.translation)@p.to_quaternion().to_matrix().to_4x4()).inverted()@tr
 M=np.array(C.to_4x4()@tr);R=M[:3,:3]
 def array(seq,field,n,t='f'):
  x=np.empty(len(seq)*n,dtype=t);seq.foreach_get(field,x);return x.reshape(-1,n)
 pos=(array(m.vertices,'co',3)@R.T+M[:3,3])*.001
 idx=array(m.loop_triangles,'loops',3,'i').ravel()
 pts=pos[array(m.loops,'vertex_index',1,'i').ravel()[idx]]
 norm=array(m.corner_normals,'vector',3)[idx]@np.linalg.inv(R)
 norm/=np.maximum(np.linalg.norm(norm,axis=1)[:,None],1e-9)
 mat=o.active_material;col=list(mat.diffuse_color) if mat else [.3,.3,.3,1]
 typ='Shell' if col[3]<.8 else 'Metal' if mat and mat.name.startswith(('Anodized','Brushed','Hard gold','Tinned')) else 'ABS'
 if k in ['Indicator','Display']:typ=k;col=[1]*4
 if typ=='Shell':col[:3]=[v*.8 for v in col[:3]]
 batches[k,typ].append(np.column_stack([pts,norm,np.broadcast_to(col[:3],pts.shape)]))
 a.to_mesh_clear()
mid={}
for ty,metal,rough,alpha in [('ABS',0,.49,1),('Metal',.46,.34,1),('Shell',.06,.21,.64),('Indicator',0,.31,1),('Display',0,.45,1)]:
 pbr=dict(metallicFactor=metal,roughnessFactor=rough,baseColorFactor=([.49,1,.075,1] if ty=='Indicator' else [1,1,1,alpha]))
 mat=dict(name=ty,pbrMetallicRoughness=pbr)
 if ty=='Shell':mat.update(alphaMode='BLEND')
 if ty=='Display':pbr['baseColorTexture']={'index':0};mat.update(emissiveTexture={'index':0},emissiveFactor=[.45]*3)
 mid[ty]=len(materials);materials.append(mat)
ids={};total=0
for k in ['Chassis']+names:
 prim=[]
 for (name,ty),items in batches.items():
  if k!=name:continue
  x=np.concatenate(items);x[:,3:6]=x[:,3:6].round(4)
  x,ii=np.unique(x,axis=0,return_inverse=True);ii=ii.reshape(-1,3)
  p=x[:,:3];tri=p[ii];ii=ii[np.linalg.norm(np.cross(tri[:,1]-tri[:,0],tri[:,2]-tri[:,0]),axis=1)>1e-15].ravel()
  total+=len(ii)//3
  attrs=dict(POSITION=acc(p,bounds=True),NORMAL=acc(x[:,3:6]/np.maximum(np.linalg.norm(x[:,3:6],axis=1)[:,None],1e-10)),COLOR_0=acc(np.column_stack([np.round(x[:,6:9]*255),np.full(len(x),255)]),'B'))
  if ty=='Display':attrs['TEXCOORD_0']=acc(np.clip(p[:,[0,2]]/[.066,.018]+.5,0,1))
  prim.append(dict(attributes=attrs,indices=acc(ii,'H' if len(p)<65535 else 'I'),material=mid[ty]))
 ids[k]=len(nodes);node=dict(name=k,mesh=len(meshes))
 if k in roots:node['translation'],node['rotation']=pose(roots[k])
 nodes.append(node);meshes.append(dict(name=k,primitives=prim))
tracks={k:[] for k in names[:10]}
for f in range(1,901):
 s.frame_set(f)
 for k,l in tracks.items():l.append(pose(roots[k]))
def anim(name,ts):
 sam=[];chan=[]
 for k,seq in ts.items():
  for a,path in enumerate(['translation','rotation']):
   x=np.array([q[a] for q in seq])
   if np.max(abs(x-x[0]))<1e-8:continue
   for i in range(1,len(x)):
    if a and x[i]@x[i-1]<0:x[i]*=-1
   use=[i for i in range(len(x)) if i==0 or i==len(x)-1 or not np.array_equal(x[i-1],x[i]) or not np.array_equal(x[i],x[i+1])]
   chan.append(dict(sampler=len(sam),target=dict(node=ids[k],path=path)))
   sam.append(dict(input=acc(np.array(use)/60,bounds=True),output=acc(x[use])))
 animations.append(dict(name=name,samplers=sam,channels=chan))
anim('Demo',{k:v+[v[-1]] for k,v in tracks.items()})
for rec in json.load(open('../motion/clip_samples.json'))['clips']:
 k=names[list(info['actions']).index(rec['objects'][0])];l=[]
 for v in rec['values']:
  n=nodes[ids[k]];p=n['translation'][:];q=n['rotation'][:]
  if k=='Volume':q=[0,math.sin(v/2),0,math.cos(v/2)]
  elif k=='Power':p[2]=-v*.001
  else:p[1]=v*.001
  l.append((p,q))
 anim(rec['action'].split('/')[-1].strip(),{k:l})
im=view(Path('ready.png').read_bytes())
stats=dict(source_triangles=before,triangles=total,original_parts=len(objs),nodes=len(nodes),primitives=sum(len(m['primitives']) for m in meshes),motions=len(animations))
doc=dict(asset=dict(version='2.0',generator='Candid Wonder / CW-01'),scene=0,scenes=[dict(nodes=list(ids.values()))],nodes=nodes,meshes=meshes,materials=materials,accessors=access,bufferViews=views,buffers=[dict(byteLength=len(raw))],animations=animations,images=[dict(bufferView=im,mimeType='image/png')],textures=[dict(source=0)])
j=json.dumps(doc,separators=(',',':')).encode();j+=b' '*(-len(j)%4)
Path('CW-01.glb').write_bytes(struct.pack('<4sIII4s',b'glTF',2,len(j)+len(raw)+28,len(j),b'JSON')+j+struct.pack('<I4s',len(raw),b'BIN\0')+raw)
print(stats);Path('stats.json').write_text(json.dumps(stats,indent=2))
