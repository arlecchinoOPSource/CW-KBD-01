import bpy, json, shutil
from pathlib import Path
S=bpy.context.scene
O=bpy.data.objects
D=Path(__file__).resolve().parent
data=json.loads((D/'timeline.json').read_text())
moving=[O[n] for n in data['actions']]
nt=O['Display • 66 x 18'].active_material.node_tree.nodes
nodes=[O[n].active_material.node_tree.nodes['Principled BSDF'] for n in ('Indicator','Display • 66 x 18')]
def fingerprint():
    v=[f for obj in moving for row in obj.matrix_world for f in row]
    v+=list(nt['LED frame'].inputs[2].default_value)
    for n in nodes:
        v.extend(n.inputs['Base Color'].default_value)
        v.append(n.inputs['Emission Strength'].default_value)
    return tuple(round(x,6) for x in v)
S.render.resolution_x=960
S.render.resolution_y=768
S.render.resolution_percentage=100
S.render.use_persistent_data=True
S.cycles.samples=2
S.cycles.max_bounces=2
S.cycles.transparent_max_bounces=16
S.cycles.use_adaptive_sampling=False
S.cycles.use_denoising=True
S.cycles.use_animated_seed=False
S.render.image_settings.file_format='JPEG'
S.render.image_settings.quality=96
dest=D/'frames'
dest.mkdir(exist_ok=True)
cache={}
for idx,f in enumerate(range(1,901,2),1):
    S.frame_set(f)
    p=dest/f'{idx:04d}.jpg'
    k=fingerprint()
    if not p.exists() or p.stat().st_size<2000 or p.read_bytes()[-2:]!=b'\xff\xd9':
        if k in cache:
            shutil.copyfile(cache[k],p)
        else:
            S.render.filepath=str(p)
            bpy.ops.render.render(write_still=True)
    cache[k]=p
    if idx%10==0: print('MOVIE',idx,f,len(cache),flush=True)

