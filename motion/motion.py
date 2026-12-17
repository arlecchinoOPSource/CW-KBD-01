"""Run with a clean CW-01-Clean.blend as the input."""
import bpy as b,math,json,os
from math import radians as rad
from pathlib import Path
assert b.app.version[:2]==(5,4),'Masters are Blender 5.4 files. Older Blender loses data; see README.'
s=b.context.scene;O=b.data.objects
assert not any(n in O for n in ['Print • K16','Print • OUT','Print • VOL','Print • ON','Up'])
assert 'Print • ON.001' in O
s.name='CW-01   /   05    Mechanical study'
s.frame_start=1;s.frame_end=900;s.render.fps=60;s.render.fps_base=1.0
s.render.resolution_x=1440;s.render.resolution_y=1152;s.render.resolution_percentage=100
s.render.filepath='//frames/CW-01-';s.render.image_settings.file_format='PNG';s.render.image_settings.color_mode='RGB'
s.render.use_persistent_data=True
s.cycles.samples=16
s.camera=O['03 • Family'];s.camera.data.ortho_scale=232
s['Stage']='05 / mechanical animation • 60 fps • 15 seconds'
s['Display']='The LED data texture uses 40 states. Its node tree keys match the controls.'
s['Notes']='Start at frame 1 to watch the loop. The saved frame displays Terminal. Use the timeline markers to jump to each event.'
b.context.preferences.filepaths.save_version=0
groups=sorted([c for c in s.collection.children if c.name.startswith('05')],key=lambda c:c.name)
T,M,V=[next(o for o in c.objects if o.parent is None) for c in groups]
roots=[T,M,V]
slide=O['Power slider'];dial=O['Volume'];eject=O['Eject'];light=O['Indicator']
names=['Previous','Next','Mute','Preview']
keys=[O[n] for n in names]
ctrl=keys+[slide,dial,eject]+roots
def key(obj,prop,index,t,value):
 arr=getattr(obj,prop);arr[index]=value
 obj.keyframe_insert(data_path=prop,index=index,frame=t)
def curves(a):
 for layer in a.layers:
  for st in layer.strips:
   for bank in st.channelbags:
    yield from bank.fcurves
def name_action(id,name,mode='BEZIER'):
 a=id.animation_data.action;a.name=name
 for c in curves(a):
  for k in c.keyframe_points:
   k.interpolation=mode
   if mode=='BEZIER':k.handle_left_type='AUTO_CLAMPED';k.handle_right_type='AUTO_CLAMPED'
  c.update()
 return a
markers=[]
def mark(t,name):
 markers.append((t,name));s.timeline_markers.new(name,frame=t)
for f,name in [(1,'Standby'),(19,'Power on'),(30,'Spectrum boot'),(102,'Ready'),(112,'Audition'),(149,'Volume'),(231,'Mute'),(269,'Unmute'),(855,'Power off')]:mark(f,name)
# 5 x 8 atlas, a discrete UV transform avoids frame callbacks or image sequence paths.
display=O['Display • 66 x 18']
nt=display.active_material.node_tree;tex=nt.nodes['LED data']
tex.image.use_fake_user=True
atlas=b.data.images.load(str(Path('CW-01-LED.png').resolve()));atlas.name='CW-01 / LED atlas';atlas.pack();atlas.filepath='//CW-01-LED.png'
tex.image=atlas;tex.label='132 × 36 • 40 states';tex.extension='CLIP'
source=tex.inputs['Vector'].links[0].from_socket;source.node.location.x=-1095
uv=nt.nodes.new('ShaderNodeVectorMath');uv.name='LED frame';uv.label='Display state   /   stepped UV';uv.operation='MULTIPLY_ADD';uv.location=(-720,1020)
uv.inputs[1].default_value=(.19998,.12498,1)
nt.links.new(source,uv.inputs[0]);nt.links.new(uv.outputs[0],tex.inputs['Vector'])
states=json.loads(Path('matrix.json').read_text())['states']
def stateuv(name):
 q=states.index(name);return (.2*(q%5)+.00001,.125*(7-q//5)+.00001,0)
pr=nt.nodes['Principled BSDF'];bright=pr.inputs['Emission Strength']
lednode=light.active_material.node_tree
led=lednode.nodes['Principled BSDF']
events={1:'off',78:'wordmark',102:'gain10',142:'gain10',234:'mute',272:'gain10',865:'off'}
levels={1:0,28:0,30:1,39:2.95,858:2.95,865:0}
bulb={1:0,24:0,28:1,230:1,235:.08,268:.08,274:1,858:1,864:0}
for i in range(6):events[30+8*i]='boot'+str(i+1)
def play(t,idx):
 for d,h in [(0,1),(4,0),(8,2),(12,1),(17,2),(22,3),(26,0)]:events[t+d]='cart'+str(idx)+str(h)
play(115,1)
wheel=[(1,-.47),(149,-.47),(176,-1.96),(203,.84),(223,-.47),(900,-.47)]
for (f0,theta0),(f1,theta1) in zip(wheel,wheel[1:]):
 if theta1==theta0:continue
 for f in range(f0,f1+1):
  r=(f-f0)/(f1-f0);a=theta0+(theta1-theta0)*r*r*(3-2*r)
  key(dial,'rotation_euler',2,f,a);events[f]='gain'+str(round(8-a/rad(130)*8))
key(dial,'rotation_euler',2,1,-.47);key(dial,'rotation_euler',2,900,-.47)
for f,y in [(1,40.7),(19,40.7),(28,47.3),(855,47.3),(864,40.7),(900,40.7)]:key(slide,'location',1,f,y)
presses={n:[] for n in names}
def press(n,t):
 presses[n].append(t)
 for dt,d in [(0,0),(3,3.5),(7,3.5),(12,0),(14,.12),(17,0)]:
  key(O[n],'location',2,t+dt,16.8-d)
press('Preview',112);press('Mute',231);press('Mute',269)
# Each path starts / ends with a straight lift or seat. Separate flight heights keep both shells clear.
def pose(o,f,pos,tilt):
 for i,q in enumerate(pos):key(o,'location',i,f,q)
 for i,q in enumerate(tilt):key(o,'rotation_euler',i,f,q)
dock=(6,9,10);zero=(0,0,0)
slot={1:(100,32,-13.16),-1:(100,-32,-13.16)}
angle={1:(0,0,-.044),-1:(0,0,.039)}
for o in roots:pose(o,1,tuple(o.location),tuple(o.rotation_euler))
exchanges=[]
def swap(start,outgoing,incoming,side,cmd):
 end=start+92
 si=roots.index(incoming)+1;so=roots.index(outgoing)+1
 exchanges.append(dict(start=start,stop=end,outgoing=so,incoming=si,slot=side,trigger=cmd))
 mark(start-7,cmd+' / '+incoming['Series'].split(' ',1)[1])
 mark(start+24,'Lift '+str(so));mark(start+74,'Insert '+str(si));mark(end,'Seated '+str(si))
 if cmd!='Eject':press(cmd,start-7)
 for dt,z in [(-2,0),(4,1),(9,1),(15,0)]:key(eject,'location',2,start+dt,13.4-z)
 events[start+5]='eject';events[start+22]='empty';events[end]='cart'+str(si)+'0'
 levels.update({start+8:2.95,start+22:.56,start+89:.56,end+5:2.95})
 bulb.update({start+3:1,start+10:0,end-2:0,end+5:1})
 sx,sy,sz=slot[side];turn=angle[side]
 def a(x,y,z):return (rad(x)*side,rad(y),rad(z)*side)
 def pt(x,y,z):return (x,9+side*y,z)
 # Outer lane. A 250 ms release, a short pop above the rails, then the transfer.
 for dt,pos,rot in [
  (0,dock,zero),(6,dock,zero),(16,(6,9,16.6),zero),(21,(6,9,16),zero),
  (30,(6,9,32),zero),(38,pt(16,13,47),a(6,-7,4)),
  (50,pt(54,32,54),a(8,-8,7)),(62,(90,sy+side*6,48),a(4,-3,2)),
  (70,(sx,sy,32),turn),(85,(sx,sy,-12.99),turn),(88,slot[side],turn),(92,slot[side],turn)]:
  pose(outgoing,start+dt,pos,rot)
 # Inner lane. Rise from the table before crossing the chassis.
 for dt,pos,rot in [
  (0,slot[side],turn),(19,slot[side],turn),(34,(sx,sy,30),turn),
  (41,pt(91,-5,32),a(-3,4,-4)),(51,pt(54,-29,33),a(-4,5,-5)),
  (63,pt(15,-12,32),a(-3,3,-3)),(70,(6,9,30),zero),
  (74,(6,9,25.2),zero),(87,dock,zero),(89,(6,9,10.36),zero),(92,dock,zero)]:
  pose(incoming,start+dt,pos,rot)
swap(306,T,M,1,'Next')
swap(442,M,T,1,'Previous')
swap(578,T,V,-1,'Eject')
swap(714,V,T,-1,'Next')
press('Preview',408);play(411,2)
press('Preview',680);play(683,3)
events[835]='gain10'
for o in roots:pose(o,900,dock if o==T else slot[1 if o==M else -1],zero if o==T else angle[1 if o==M else -1])
for name in names:
 for f in [1,900]:key(O[name],'location',2,f,16.8)
for f in [1,900]:key(eject,'location',2,f,13.4)
for o in ctrl:
 label=o.get('Series') or o.name
 a=name_action(o,'05  /  '+label,'LINEAR' if o==dial else 'BEZIER')
 a['Control']=label
# Discrete state keys and smooth intensity curves can be edited separately in the Shader Editor.
last=None
for frame,tag in sorted(events.items()):
 if tag==last:continue
 last=tag
 uv.inputs[2].default_value=stateuv(tag)
 uv.inputs[2].keyframe_insert(data_path='default_value',frame=frame)
for frame,level in sorted(levels.items()):
 bright.default_value=level;bright.keyframe_insert(data_path='default_value',frame=frame)
for frame,v in sorted(bulb.items()):
 led.inputs['Emission Strength'].default_value=2.35*v;led.inputs['Emission Strength'].keyframe_insert(data_path='default_value',frame=frame)
 led.inputs['Base Color'].default_value=(.074+.27*v,.109+.681*v,.019+.026*v,1)
 led.inputs['Base Color'].keyframe_insert(data_path='default_value',frame=frame)
name_action(lednode,'05  /  Status lamp')
a=name_action(nt,'05  /  Matrix')
for c in curves(a):
 if 'LED frame' in c.data_path:
  for k in c.keyframe_points:k.interpolation='CONSTANT'
  c.update()
# Short reusable local actions. The demo actions stay assigned. These extras are available from the Action Editor.
def clip(o,name,prop,index,steps):
 old=o.animation_data.action
 o.animation_data.action=None
 for f,v in steps:key(o,prop,index,f,v)
 a=name_action(o,'Clip  /  '+name);a.use_fake_user=True;a['Control']=o.name;a['Units']='mm or radians • 60 fps';o.animation_data.action=old
 return a.name
clips=[]
for o in keys:clips.append(clip(o,o.name+' press','location',2,[(1,16.8),(4,13.3),(8,13.3),(13,16.8),(15,16.68),(18,16.8)]))
for o,label,prop,index,data in [(eject,'Eject','location',2,[(1,13.4),(7,12.4),(12,12.4),(18,13.4)]),(slide,'On','location',1,[(1,40.7),(10,47.3)]),(slide,'Off','location',1,[(1,47.3),(10,40.7)]),(dial,'Volume sweep','rotation_euler',2,[(1,rad(130)),(61,rad(-130))]),(T,'Lift','location',2,[(1,10),(11,16.6),(16,16),(25,30)]),(T,'Seat','location',2,[(1,30),(18,10),(20,10.36),(23,10)])]:
 clips.append(clip(o,label,prop,index,data))
s.frame_set(102);b.context.view_layer.update()
manifest={'fps':60,'frame_range':[1,900],'swaps':exchanges,'markers':sorted(markers),'keys':presses,'clips':clips,'display':sorted(events.items()),'actions':{o.name:o.animation_data.action.name for o in ctrl}}
Path('timeline.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=2))
doc=b.data.texts.new('START HERE • CW-01')
doc.write('CW-01   /   PHASE 05\n\n60 fps   •   frames 1–900   •   start at frame 1\nUse the Family camera for the complete exchange. The file opens on frame 102, ready.\nUse Cycles rendered mode to see the LED atlas, lamp and translucent materials.\nSolid shading is intended for mechanical review.\nThe actions named Clip are unassigned reusable takes. The 05 actions drive this demo.\nLocal +Z lifts cartridges. The dock centre is (6, 9, 10) mm.\nAll timing markers are on the timeline. No scripts or connected services are needed for playback.\n')
s.render.fps=60;s.render.fps_base=1.0
b.ops.wm.save_as_mainfile(filepath=os.path.abspath('CW-01-Phase-5.blend'))
print('Written',len(b.data.actions),'actions.',len(markers),'markers.')
