import gzip,base64,json,pathlib
P=pathlib.Path
def enc(b):return base64.b64encode(b).decode()
d=dict(model=enc(gzip.compress(P('CW-01.glb').read_bytes(),compresslevel=6)),atlas=enc(P('atlas.png').read_bytes()),events=json.load(open('../motion/timeline.json'))['display'],states=json.load(open('../motion/matrix.json'))['states'])
P('CW-01-Oak.html').write_text(P('base.html').read_text().replace('DATA','window.cw='+json.dumps(d)).replace('CODE',P('dist.js').read_text().replace('</script','<\\/script')))
