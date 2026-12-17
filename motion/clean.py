import bpy as b,os
s=b.context.scene
O=b.data.objects
names=['Print • VOL','Print • K16','Print • OUT','Print • ON','Up']
assert all(O[n].users_collection[0].name.startswith('16 ') for n in names)
for name in names:b.data.objects.remove(O[name],do_unlink=True)
s['Front panel']='VOL, K16, OUT, triangle and ON removed. Edge legends, scale and indicator retained.'
s.name='CW-01   /   Clean fascia'
b.context.preferences.filepaths.save_version=0
b.ops.wm.save_as_mainfile(filepath=os.path.abspath('CW-01-Clean.blend'))
