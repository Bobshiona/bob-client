#!/usr/bin/env python3
"""Pack generated handoff-154 art by alpha cropping/resizing; never repaint it."""
from pathlib import Path
import sys,json,hashlib
import numpy as np
from scipy import ndimage
from PIL import Image
root=Path(__file__).resolve().parents[1];art=root/'crates/horizon-189-client/art';src=Path(sys.argv[1]);meta=art/'refinements'
def clean(im):
 im=im.convert('RGBA');a=np.asarray(im.getchannel('A'));labs,n=ndimage.label(a>128);count=np.bincount(labs.ravel());count[0]=0;mask=labs==count.argmax();support=ndimage.binary_dilation(mask,iterations=2);rgba=np.asarray(im).copy();rgba[~support]=0;out=Image.fromarray(rgba);return out.crop(out.getbbox())
def pieces(name,n,cols):
 im=Image.open(src/(name+'-source.png')).convert('RGBA');a=np.asarray(im.getchannel('A'));labs,_=ndimage.label(a>128);counts=np.bincount(labs.ravel());counts[0]=0;boxes=[]
 for idx in np.argsort(counts)[-n:]:
  ys,xs=np.where(labs==idx);boxes.append((int(xs.min()),int(ys.min()),int(xs.max())+1,int(ys.max())+1))
 boxes.sort(key=lambda b:(b[1]+b[3])/2);ordered=[]
 for row in range(n//cols):
  for box in sorted(boxes[row*cols:(row+1)*cols]):ordered.append(clean(im.crop(box)))
 return ordered
atlas=Image.new('RGBA',(1024,1024));rects={}
def put(name,im,x,y,w,h):
 im=im.copy();im.thumbnail((w,h),Image.Resampling.LANCZOS);atlas.alpha_composite(im,(x,y));rects[name]=[x,y,*im.size];im.save(src/(name+'.png'))
put('header',clean(Image.open(src/'header-source.png')),0,0,1024,96)
put('liner',clean(Image.open(src/'lyrics-liner-source.png')),0,128,1024,340)
keys=[]
for i,im in enumerate(pieces('keys',4,2)):
 put('key-'+str(i),im,i*128,512,120,120);keys.append(rects['key-'+str(i)])
tabs=[]
for i,im in enumerate(pieces('status-tabs',8,4)):
 # Low-res native samples use the authored silhouette without smoothing it away.
 im=im.resize((32,32),Image.Resampling.NEAREST);x,y=512+i%4*40,512+i//4*40;atlas.alpha_composite(im,(x,y));tabs.append([x,y,32,32]);im.save(src/f'tab-{i}-32.png');im.resize((16,16),Image.Resampling.NEAREST).save(src/f'tab-{i}-16.png')
fade=Image.open(src/'armor-fade-source.png').convert('RGBA');fade=fade.crop(fade.getbbox());peak=fade.getchannel('A').getextrema()[1];fade.putalpha(fade.getchannel('A').point(lambda a:round(a*255/max(peak,1))));put('armor-fade',fade,768,512,192,256)
atlas.save(art/'poster-refinements.png',optimize=True)
covers=Image.new('RGBA',(1024,1024));cover_rects=[]
for i,name in enumerate(['servers','news','mods','settings']):
 im=clean(Image.open(src/('page-'+name+'-source.png')));im.thumbnail((500,500),Image.Resampling.LANCZOS);x,y=i%2*512,i//2*512;covers.alpha_composite(im,(x,y));cover_rects.append([x,y,*im.size])
covers.save(art/'library-covers.png',optimize=True)
im=Image.open(src/'sample-cover-source.png').convert('RGBA');im=im.resize((1024,1024),Image.Resampling.LANCZOS);im.save(src/'sample-cover-1024.png');im.save(art/'sample-cover-1024.png');im.resize((512,512),Image.Resampling.LANCZOS).save(art/'sample-cover.png');im.resize((32,32),Image.Resampling.LANCZOS).save(src/'sample-cover-32.png')
module=root/'crates/horizon-189-client/src/art/refinements.rs'
module.write_text('//! Authored image-generation crops; tools/pack_bob_refinements.py.\n'+''.join(f'pub const {k.upper().replace("-","_")}: [u32;4] = {rects[k]};\n' for k in ['header','liner','armor-fade'])+f'pub const KEYS: [[u32;4];4] = {keys};\npub const TABS: [[u32;4];8] = {tabs};\npub const COVERS: [[u32;4];4] = {cover_rects};\n')
(meta/'atlas.json').write_text(json.dumps({'rects':rects,'keys':keys,'tabs':tabs,'covers':cover_rects,'source_hashes':{p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in src.glob('*-source.png')}},indent=2)+'\n')
print('Packed refinements, four library covers and 1024/512/32 sample covers')

manifest=art/'poster-manifest.json'
if manifest.exists():
 data=json.loads(manifest.read_text());data['sample_cover']=hashlib.sha256((art/'sample-cover.png').read_bytes()).hexdigest();data['sample_cover_master']='sample-cover-1024.png';manifest.write_text(json.dumps(data,indent=2)+'\n')
