# Pixel-accurate screen assets, generated from the CW-01 Phase 4 glyphs.
# Writes CW-01-LED.png to the current directory. Default: Blender master labels.
# `python3 ../motion/matrix.py viewer` from viewer/ writes the desktop labels (LV, OUTPUT) used by atlas.py.
import struct,zlib,math,json,sys
from pathlib import Path
from glyphs import FONT,save
N=8;W=132;H=36
pale=(167,246,182);lime=(126,242,49);dim=(26,45,26);orange=(255,109,25)
rainbow=[(249,45,32),(255,113,12),(249,205,19),(30,207,87),(31,137,246),(154,74,228)]
names=['TERMINAL','MINT','VELVET']
VIEWER=sys.argv[1:]==['viewer']
def state(key):
 led={}
 def text(x,y,msg,c,step=7):
  for i,ch in enumerate(msg):
   for j,row in enumerate(FONT[ch]):
    for k in range(5):
     if row&(16>>k):led[(x+i*step+k,y+j)]=c
 if key=='off':return led
 boot=int(key[-1]) if key.startswith('boot') else 6
 if not key.startswith('boot'):text(7,7,'CANDID WONDER',pale)
 for i,c in enumerate(rainbow[:boot]):
  for j in range(8):
   for k in range(3):led[(98+i*4+k+(7-j)//2,7+j)]=c
 if key.startswith('gain'):
  for j in range(7):
   for i in range(1+(3-abs(3-j))*2):led[(8+i,22+j)]=lime
  for i in range(16):
   for j in range(6):
    for k in range(3):led[(21+i*5+k,22+j)]=lime if i<int(key[4:]) else dim
  if VIEWER:text(109,21,'LV',pale)
  else:text(111,21,'01',pale)
 if key=='mute':
  text(7,21,'MUTED',orange);text(52,21,'OUTPUT',dim) if VIEWER else text(52,21,'01 TERMINAL',pale)
 if key.startswith('cart'):
  i=int(key[4])-1;signal=int(key[5])
  text(7,21,'0'+str(i+1)+' / '+names[i],[orange,(64,239,153),(190,127,255)][i])
  levels=[[3,6,4,7,5,3,4,6],[6,4,7,5,8,7,5,3],[4,2,4,6,3,5,3,1],[2,1,2,2,1,2,1,1]][signal]
  for k,h in enumerate(levels):
   for a in range(2):
    for j in range(h):led[(94+k*4+a,27-j)]=lime
 if key=='eject':
  text(7,21,'EJECT',orange)
  for y in range(5):
   for x in range(2*y+1):led[(117+x-y,20+y)]=orange
  for x in range(9):led[(113+x,26)]=orange
 if key=='empty':text(7,21,'- - -',dim)
 return led
states=['off']+['boot'+str(i) for i in range(1,7)]+['wordmark','eject','empty','mute']+['gain'+str(i) for i in range(17)]+['cart'+str(i)+str(j) for i in range(1,4) for j in range(4)]
tiles={};width=5;height=8;assert len(states)==width*height
def dot(c,row):
 if (c,row) not in tiles:
  vals=[];v=(row+.5)/N-.5
  for col in range(N):
   u=(col+.5)/N-.5; f=.124+.875*max(0,min(1,(.426-(u**4+v**4)**.25)*16))
   vals.extend(int(t*f*.978) for t in c)
  tiles[(c,row)]=bytes(vals)
 return tiles[(c,row)]
buf=bytearray()
for j in range(height):
 line=[]
 for key in states[j*width:j*width+width]:
  pixels=state(key)
  line.append([[pixels.get((x,y),(7,12,8) if key!='off' else (0,0,0)) for x in range(W)] for y in range(H)])
 for y in range(H):
  for r in range(N):
   buf.append(0)
   for tile in line:buf.extend(b''.join(dot(v,r) for v in tile[y]))
save('CW-01-LED.png',width*W*N,height*H*N,buf)
if not VIEWER:Path('matrix.json').write_text(json.dumps(dict(cols=width,rows=height,states=states),indent=2))
