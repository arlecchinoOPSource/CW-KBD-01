"""Typeset the motion plate from unmodified Blender renders. Requires Pillow."""
from PIL import Image,ImageDraw,ImageFont
from pathlib import Path
import os
base=Path('details')
ink='#222528';muted='#575957';bg='#f4f2eb'
rainbow=['#e24c32','#f48136','#e7b432','#62a87c','#4386bf','#976ba6']
W,H=2768,1666
im=Image.new('RGB',(W,H),bg)
d=ImageDraw.Draw(im)
def txt(x,y,v,s=26,face=0,anchor='lt',color=ink):
    key='CW_MONO' if not face else 'CW_SANS'
    path=os.environ.get(key,'/System/Library/Fonts/'+('Menlo.ttc' if not face else 'HelveticaNeue.ttc'))
    font=ImageFont.truetype(path,s)
    d.text((x,y),v,anchor=anchor,font=font,fill=color)
def rule(x,x1,y):d.line((x,y,x1,y),fill='#a7a59d',width=2)
for i,c in enumerate(rainbow):
    x=64+i*21;d.polygon([(x,82),(x+12,52),(x+30,52),(x+18,82)],fill=c)
txt(224,56,'CANDID WONDER DEVELOPMENT LABS',28)
txt(W-64,56,'CW-01    /    05.01',28,anchor='rt')
txt(64,118,'Mechanical animation',70,1)
txt(W-64,151,'KEYBOARD SOUND SYSTEM    /    PHASE 05',28,anchor='rt')
rule(64,W-64,214)
def view(name,x,y,n,cap):
    a=Image.open(base/(name+'.png')).convert('RGB')
    im.paste(a,(x,y))
    txt(x,y+a.height+24,'F %03d'%n,24,color=muted)
    txt(x+112,y+a.height+20,cap,32,1)
view('player',64,250,102,'Terminal seated')
view('keys',1144,250,116,'Preview key at full travel')
view('lift',1944,250,336,'Cartridge clear of the rails')
view('mint',1144,862,413,'Mint playback indicator')
view('velvet',1944,862,685,'Velvet playback indicator')
rule(1144,2704,1272)
txt(1144,1313,'CARTRIDGE SEQUENCE',25)
txt(2704,1313,'900 FRAMES    /    60 FPS',25,anchor='rt',color=muted)
# Gaps mark intervals in which neither cartridge is fully seated.
def at(t):return round(1144+1560*t/900)
for a,b,c in [(0,312,1),(398,448,3),(534,584,1),(670,720,5),(806,900,1)]:
    d.rectangle((at(a),1392,at(b)-1,1430),fill=rainbow[c])
for a,b in [(312,398),(448,534),(584,670),(720,806)]:
    d.rectangle((at(a),1392,at(b)-1,1430),fill='#dfdcd1')
    for x in range(at(a),at(b)-16,13):
        d.line((x,1430,x+16,1392),width=2,fill='#aaa89d')
for t in range(0,901,60):
    x=at(t)
    d.line((x,1442,x,1458 if t%180==0 else 1450),width=2,fill=muted)
    if t%180==0:txt(x,1474,str(t//60)+' s',23,anchor='lt' if t==0 else ('rt' if t==900 else 'mt'),color=muted)
for x,t,c in [(1144,'01   Terminal',1),(1544,'02   Mint',3),(1890,'03   Velvet',5),(2290,'Exchange',None)]:
    d.rectangle((x,1572,x+33,1599),fill=rainbow[c] if c else '#dfdcd1')
    if not c:
        for xx in (x,x+10,x+20):d.line((xx,1599,xx+12,1572),fill='#99978d',width=2)
    txt(x+54,1575,t,25)
im.save('CW-01-Motion-Study.jpg',quality=95,subsampling=0)
im.thumbnail((1100,670),Image.Resampling.LANCZOS)
im.save('review-proof.jpg',quality=91)

