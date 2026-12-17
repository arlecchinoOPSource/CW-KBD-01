"""Render the five close-ups for the mechanical review sheet."""
import bpy
from pathlib import Path
s=bpy.context.scene
O=bpy.data.objects
dest=Path('details').resolve()
dest.mkdir(exist_ok=True)
s.render.resolution_percentage=100
s.render.use_persistent_data=True
s.render.image_settings.file_format='PNG'
s.cycles.samples=6
s.cycles.max_bounces=3
s.cycles.transparent_max_bounces=16
s.cycles.use_denoising=True
def detail(name,cam,f,w,h):
    s.camera=O[cam]
    s.frame_set(f)
    s.render.resolution_x=w
    s.render.resolution_y=h
    s.render.filepath=str(dest/(name+'.png'))
    bpy.ops.render.render(write_still=True)
others=[o for c in s.collection.children if c.name.startswith(('05B','05C')) for o in c.objects]
for o in others:o.hide_render=True
detail('player','04 • Player',102,1040,1300)
detail('keys','04 • Controls',116,760,508)
from mathutils import Vector
def aim(x,y,z,scale):
    cam=O['03 • Dock']
    target=Vector((6,9,18))
    cam.location=target+Vector((x,y,z))
    cam.rotation_euler=(target-cam.location).to_track_quat('-Z','Y').to_euler()
    cam.data.ortho_scale=scale
s.cycles.samples=5
aim(162,-355,180,115)
detail('lift','03 • Dock',336,760,508)
s.cycles.samples=6
for o in others:o.hide_render=False
detail('mint','04 • Display',413,760,308)
detail('velvet','04 • Display',685,760,308)
