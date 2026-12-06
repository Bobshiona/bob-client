#!/usr/bin/env python3
"""Extract the generated launcher sleeve; preserve its original printed pixels."""
from pathlib import Path
import hashlib,json,sys
from PIL import Image,ImageDraw
import numpy as np
from scipy import ndimage
root=Path(__file__).resolve().parents[1];art=root/'crates/horizon-189-client/art';source=Path(sys.argv[1])
p=source/'launcher-design-v2.png';im=Image.open(p).convert('RGBA')
assert im.size==(1671,941)
mask=Image.new('L',im.size)
ImageDraw.Draw(mask).polygon([(333,194),(826,219),(845,224),(851,250),(880,815),(881,835),(868,846),(309,864),(294,859),(286,847),(305,220),(312,203)],fill=255)
im.putalpha(mask)
quad=(307,193,286,863,882,848,848,224)
cover=im.transform((720,1040),Image.Transform.QUAD,quad,Image.Resampling.BICUBIC);cover.save(source/'launcher-play.png')
atlas=Image.new('RGBA',(1024,1024));atlas.alpha_composite(cover.resize((709,1024),Image.Resampling.LANCZOS),(0,0))
for name,y in [('hud_keystrokes',0),('hud_potions',400)]:
 side=Image.open(art/'posters'/(name+'.png')).convert('RGBA').resize((256,370),Image.Resampling.LANCZOS);atlas.alpha_composite(side,(768,y))
atlas.save(art/'launcher-sleeves.png',optimize=True)
(art/'hud-generated'/'launcher-extraction.json').write_text(json.dumps({'source':'launcher-design-v2.png','sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'front_quad':[list(quad[i:i+2]) for i in range(0,8,2)],'method':'Original pixel extraction and unwarping; no recreated illustration'},indent=2)+'\n')
print('Packed the new Play sleeve and two original neighboring covers')

# The fixed PLAY label and arrow are authored artwork too. Isolate the complete
# ticket instead of recreating its lettering or stretching a square panel.
raw=Image.open(p).convert('RGBA').crop((1124,449,1620,590))
a=np.asarray(raw);rgb=a[:,:,:3].astype(int)
warm=(rgb[:,:,0]>60)&(rgb[:,:,0]>rgb[:,:,1]+2)&(rgb[:,:,1]>rgb[:,:,2]+3)
labels,n=ndimage.label(warm);sizes=np.bincount(labels.ravel());sizes[0]=0
mask=ndimage.binary_fill_holes(labels==sizes.argmax())
rgba=a.copy();rgba[:,:,3]=mask.astype('uint8')*255;rgba[~mask]=0
ticket=Image.fromarray(rgba);ticket=ticket.crop(ticket.getbbox())
ticket.save(art/'launcher-play-ticket.png');ticket.save(source/'launcher-play-ticket.png')
(root/'crates/horizon-189-client/src/art/launcher.rs').write_text(
    '//! Isolated original image-generated PLAY ticket; see tools/pack_bob_launcher_art.py.\n'
    +f'pub(super) const PLAY_TICKET: [u32; 4] = [0, 0, {ticket.width}, {ticket.height}];\n')
