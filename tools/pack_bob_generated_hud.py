#!/usr/bin/env python3
"""Pack image-generated artwork. Crop alpha/resize only; no drawn substitutes."""
from pathlib import Path
import hashlib
import json
import sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

root=Path(__file__).resolve().parents[1]
art=root/'crates/horizon-189-client/art'
if len(sys.argv) != 2:
    raise SystemExit('Usage: python3 tools/pack_bob_generated_hud.py /path/to/hud-generated-v2')
source=Path(sys.argv[1]).expanduser()
metadata=art/'hud-generated'
order=['keystrokes','cps','fps','armor','potions','coordinates','ping','clock','direction','items','resources','saturation','held','server','pack','memory','day','combo','bridge','lyrics']

def component(im):
    im=im.convert('RGBA'); a=np.asarray(im.getchannel('A'))
    labels,n=ndimage.label(a>128)
    counts=np.bincount(labels.ravel()); counts[0]=0
    mask=labels==counts.argmax()
    # Retain the original antialias fringe, discard detached generator specks.
    support=ndimage.binary_dilation(mask,iterations=2)
    rgba=np.asarray(im).copy();rgba[~support]=0
    clean=Image.fromarray(rgba)
    ys,xs=np.where(mask)
    box=(max(0,int(xs.min())-2),max(0,int(ys.min())-2),min(im.width,int(xs.max())+3),min(im.height,int(ys.max())+3))
    return clean.crop(box),box

def fitted(im,w,h):
    im=im.copy();im.thumbnail((w,h),Image.Resampling.LANCZOS);return im

plates=Image.new('RGBA',(1024,1024)); stock=Image.new('RGBA',(1024,1024)); records={}; preview=Image.new('RGB',(1024,1040),(59,65,70));draw=ImageDraw.Draw(preview)
for i,name in enumerate(order):
    if name=='keystrokes':continue
    raw=Image.open(source/(name+'-source.png'))
    cut,box=component(raw); cut.save(source/(name+'.png'))
    if name=='armor':
        sprite=fitted(cut,80,256);layer=6;x,y=528,0;stock.alpha_composite(sprite,(x,y))
    else:
        sprite=fitted(cut,248,116);layer=5;x,y=(i%4)*256,(i//4)*128;plates.alpha_composite(sprite,(x,y))
    records[name]={'layer':layer,'rect':[x,y,*sprite.size],'source_crop':box,'sha256':hashlib.sha256((source/(name+'-source.png')).read_bytes()).hexdigest()}
    thumb=fitted(cut,490,83);px=(i%2)*512;py=(i//2)*104;preview.paste(thumb,(px,py+18),thumb);draw.text((px+2,py+2),name,fill='white')
# The source sheet has deliberately varied vertical spacing. Extract components,
# rather than cutting an assumed equal grid through their paper edges.
raw=Image.open(source/'keystrokes-source.png').convert('RGBA');a=np.asarray(raw.getchannel('A'));labs,n=ndimage.label(a>128);counts=np.bincount(labs.ravel());counts[0]=0
indices=np.argsort(counts)[-16:];boxes=[]
for idx in indices:
    ys,xs=np.where(labs==idx);boxes.append((int(xs.min()),int(ys.min()),int(xs.max())+1,int(ys.max())+1))
boxes.sort(key=lambda b:(b[1]+b[3])/2)
keys=[]
for row in range(4):
    for col,box in enumerate(sorted(boxes[row*4:(row+1)*4])):
        cut,_=component(raw.crop(box));(source/'keycaps').mkdir(exist_ok=True);cut.save(source/'keycaps'/f'{row*4+col:02}.png');sprite=fitted(cut,120,120);x,y=col*128,row*128;stock.alpha_composite(sprite,(x,y));keys.append([x,y,*sprite.size])
bar,box=component(Image.open(source/'topbar-source.png'));bar.save(source/'topbar.png');bar=fitted(bar,1024,100);stock.alpha_composite(bar,(0,640));records['topbar']={'layer':6,'rect':[0,640,*bar.size],'source_crop':box}
# Full-size quiet stock for shared panels; do not magnify tiny HUD keycaps.
raw=Image.open(source/'shell-source.png').convert('RGBA');a=np.asarray(raw.getchannel('A'));labs,n=ndimage.label(a>128);counts=np.bincount(labs.ravel());counts[0]=0
boxes=[]
for idx in np.argsort(counts)[-4:]:
    ys,xs=np.where(labs==idx);boxes.append((int(xs.min()),int(ys.min()),int(xs.max())+1,int(ys.max())+1))
boxes.sort(key=lambda b:(b[1]+b[3])/2)
shell=Image.new('RGBA',(1024,1024));shell_rects=[]
for row in range(2):
    for col,box in enumerate(sorted(boxes[row*2:(row+1)*2])):
        cut,_=component(raw.crop(box));cut.save(source/f'shell-{row*2+col}.png');sprite=fitted(cut,512,512);x,y=col*512,row*512;shell.alpha_composite(sprite,(x,y));shell_rects.append([x,y,*sprite.size])
shell.save(art/'poster-shell-stock.png',optimize=True)
plates.save(art/'hud-poster-plates.png',optimize=True);stock.save(art/'hud-poster-stock.png',optimize=True)
preview.save(source/'all-hud-artwork.png')
(metadata/'atlas.json').write_text(json.dumps({'plates':records,'keycaps':keys,'shell':shell_rects},indent=2)+'\n')
module=root/'crates/horizon-189-client/src/art';module.mkdir(exist_ok=True)
lines=['//! Image-generated source crops, packed by tools/pack_bob_generated_hud.py.','use crate::settings::HudKind;','pub(super) fn plate(kind: HudKind) -> (u32, [u32; 4]) {','    match kind {']
for name,kind in zip(order,['Keystrokes','Cps','Fps','Armor','Potions','Coordinates','Ping','Clock','Direction','Items','Resources','Saturation','Held','Server','Pack','Memory','Day','Combo','Bridge','Lyrics']):
    r=records.get(name,records['fps']);lines.append(f'        HudKind::{kind} => ({r["layer"]}, {r["rect"]}),')
lines+=['    }','}',f'pub const KEYS: [[u32; 4]; 16] = {keys};',f'#[cfg(test)]\npub const TOPBAR: [u32; 4] = {records["topbar"]["rect"]};',f'pub const SHELL: [[u32; 4]; 4] = {shell_rects};']
(module/'generated.rs').write_text('\n'.join(lines)+'\n')
(source/'atlas.json').write_text((metadata/'atlas.json').read_text())
print('Packed 20 bespoke HUD kits and top bar and shared stocks into three 1024px atlases')
