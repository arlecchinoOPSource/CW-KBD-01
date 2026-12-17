import json,struct,math
from pathlib import Path
raw=Path('CW-01.glb').read_bytes()
tag,v,size,j,t=struct.unpack_from('<4sIII4s',raw)
assert tag==b'glTF' and size==len(raw) and v==2
g=json.loads(raw[20:20+j]);b=memoryview(raw)[28+j:]
assert len(b)==g['buffers'][0]['byteLength']
def get(i):
 a=g['accessors'][i];v=g['bufferViews'][a['bufferView']]
 assert v['byteOffset']%4==0
 x=b[v['byteOffset']:v['byteOffset']+v['byteLength']].cast({5126:'f',5121:'B',5123:'H',5125:'I'}[a['componentType']])
 assert len(x)==a['count']*{'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
 return x
for m in g['meshes']:
 for p in m['primitives']:
  a=p['attributes'];n=get(a['NORMAL']);pos=get(a['POSITION']);idx=get(p['indices'])
  assert len(n)==len(pos) and max(idx)<len(pos)//3 and len(idx)%3==0 and all(map(math.isfinite,pos))
  bad=sum(abs(sum(v*v for v in n[i:i+3])-1)>.001 for i in range(0,len(n),3))
  if bad:print(m['name'],bad,'bad normals')
for a in g['animations']:
 for k in a['samplers']:
  time=get(k['input']);val=get(k['output'])
  assert all(x<y for x,y in zip(time,time[1:])) and all(map(math.isfinite,val))
  if len(val)==len(time)*4:assert all(abs(sum(t*t for t in val[i:i+4])-1)<.001 for i in range(0,len(val),4))
print('Animation durations',[(a['name'],round(get(a['samplers'][0]['input'])[-1],3)) for a in g['animations']])
