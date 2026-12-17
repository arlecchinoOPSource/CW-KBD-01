"""Verify contents and consistency, then print a concise summary. Run from motion/."""
import hashlib, json, struct, subprocess, sys, tempfile
from pathlib import Path
require=('../models/CW-01-Clean.blend','CW-01-LED.png','matrix.json','timeline.json','checks.json','controls.json','validation.json','sweep.json','clip_samples.json')
assert all(Path(p).is_file() and Path(p).stat().st_size>0 for p in require)
def read(p): return json.loads(Path(p+'.json').read_text())
matrix=read('matrix')
# The committed LED atlas must match matrix.py exactly, so the two cannot drift apart.
with tempfile.TemporaryDirectory() as tmp:
    subprocess.run([sys.executable,str(Path('matrix.py').resolve())],cwd=tmp,check=True)
    assert (Path(tmp)/'CW-01-LED.png').read_bytes()==Path('CW-01-LED.png').read_bytes(),'CW-01-LED.png is stale: rerun matrix.py'
    assert json.loads((Path(tmp)/'matrix.json').read_text())==read('matrix'),'matrix.json is stale: rerun matrix.py'
assert tuple(struct.unpack('>II',Path('CW-01-LED.png').read_bytes()[16:24]))==(5280,2304)
assert len(matrix['states'])==len(set(matrix['states']))==matrix['cols']*matrix['rows']==40
m=read('timeline')
c=read('checks')
assert m['fps']==60 and m['frame_range']==[1,900] and len(m['markers'])==c['markers']==25
assert len(m['swaps'])==4 and [x['incoming'] for x in m['swaps']]==[2,1,3,1]
assert c['loop_closed'] and c['display_matches_timeline'] and c['min_cart_box_separation_mm']>0
assert c['min_camera_edge_fraction']>0 and c['outside_safe_corridor']==0
assert not c['unpacked_dependencies'] and not read('sweep')['mesh_crossings']
clips=read('clip_samples')['clips']
assert [x['action'] for x in clips]==m['clips']
for f,x in m['display']:assert x in matrix['states']
for obj in read('validation')['cartridges'].values():
    assert len(obj['pin_to_pad_gap_mm'])==16 and all(0<=v<.01 for v in obj['pin_to_pad_gap_mm'])
    assert not any(obj[k] for k in ['board_to_shell_crossings','shell_or_PCB_edge_issues','intersections_with_player'])
controller=read('controls')
assert not controller['mesh_issues']
assert all(not o['surface_intersections'] for o in controller['sampled_motion'].values())
print('Pass. %d actions, %d clips, %d motion samples, %d mesh pairs.'%(c['actions'],c['clips'],c['poses'],read('sweep')['component_mesh_pair_tests']))
