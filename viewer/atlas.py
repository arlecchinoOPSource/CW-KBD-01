from PIL import Image
im=Image.open('CW-01-LED.png')
im.crop((1056,1152,2112,1440)).save('ready.png')
im.resize((2640,1152),Image.Resampling.LANCZOS).save('atlas.png')
