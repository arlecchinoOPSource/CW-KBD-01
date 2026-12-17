import bpy as b,os,json
b.ops.wm.read_factory_settings(use_empty=True)
b.ops.import_scene.gltf(filepath=os.path.abspath('CW-01.glb'))
s=b.context.scene
r={'triangles':sum(len(o.data.loop_triangles) for o in s.objects if o.type=='MESH'),'objects':[o.name for o in s.objects],'actions':[a.name for a in b.data.actions]}
print(r)
assert r['triangles']==json.load(open('stats.json'))['triangles'] and len(r['objects'])==13
