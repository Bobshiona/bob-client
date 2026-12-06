#!/usr/bin/env python3
"""Extract the owner-approved HUD pixels; never redraw the artwork.
Usage: python3 tools/extract_bob_reference.py /path/to/01-armor-appearance.png
The original kit is untouched. Only the reserved chrome atlas tail is written.
"""
import hashlib
import json
from pathlib import Path
import sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

root = Path(__file__).resolve().parents[1]
out = root / 'crates/horizon-189-client/art'
source = Path(sys.argv[1])
im = Image.open(source).convert('RGB')
assert im.size == (1671, 941)
# Each crop includes the complete outline and a small antialias fringe.
rects = [(16, 12, 48, 41), (12, 44, 51, 79),
         (16, 78, 48, 111), (12, 111, 51, 141)]
atlas = Image.open(out / 'poster-chrome.png').convert('RGBA')
records = []
for i, rect in enumerate(rects):
    rgb = np.asarray(im.crop(rect), dtype=float)
    h, w = rgb.shape[:2]
    yy, xx = np.mgrid[:h, :w]
    # Fit the smooth sky/backing from the crop boundary. A quadratic captures
    # the diffuse backing without copying its blue pixels into the sprite.
    basis = np.stack([np.ones_like(xx), xx, yy, xx*xx, xx*yy, yy*yy], axis=-1)
    border = (xx < 2) | (xx >= w-2) | (yy < 2) | (yy >= h-2)
    coeff = np.linalg.lstsq(basis[border], rgb[border], rcond=None)[0]
    bg = basis @ coeff
    # The print has two ink families. Solve alpha against each, selecting the
    # one which best explains the source RGB. Opaque interiors stay unchanged.
    choices = []
    for ink in ([248., 232., 190.], [23., 27., 27.]):
        direction = np.array(ink) - bg
        alpha = np.clip(np.sum((rgb-bg)*direction, axis=-1) /
                        np.maximum(np.sum(direction*direction, axis=-1), 1), 0, 1)
        residual = np.sum((bg + alpha[..., None]*direction-rgb)**2, axis=-1)
        choices.append((alpha, residual))
    use_dark = choices[1][1] < choices[0][1]
    a = np.where(use_dark, choices[1][0], choices[0][0])
    # Border residuals are background, not artwork. Suppress only the faint
    # matte noise; retain antialiasing at the actual outline.
    a[a < .075] = 0
    a[a > .94] = 1
    labels, count = ndimage.label(a > .15)
    sizes = np.bincount(labels.ravel())
    keep = sizes >= 8
    keep[0] = False
    support = ndimage.binary_dilation(keep[labels], iterations=1)
    a[~support] = 0
    fg = np.clip((rgb-bg*(1-a[..., None])) / np.maximum(a[..., None], .001), 0, 255)
    rgba = np.dstack([fg, a*255]).round().astype('uint8')
    rgba[a == 0] = 0
    sprite = Image.fromarray(rgba)
    path = out / 'reference' / f'armor-{i}.png'
    sprite.save(path)
    x, y = i*48, 896
    atlas.paste((0, 0, 0, 0), (x, y, x+48, y+48))
    atlas.alpha_composite(sprite, (x, y))
    records.append({'source_rect': list(rect), 'atlas_rect': [x,y,w,h],
                    'file': path.name})
# Original header lettering and action icons, separated from the dark stock.
for name, rect, at in [
    ('wordmark', (343,89,603,129), (208,896)),
    ('search', (1229,93,1259,123), (480,896)),
    ('close', (1302,96,1326,120), (528,896)),
]:
    rgb = np.asarray(im.crop(rect), dtype=float)
    bg = np.array([29.,28.,25.])
    ink = np.array([244.,226.,188.]) if name == 'wordmark' else np.array([245.,238.,215.])
    d = ink-bg
    a = np.clip(np.sum((rgb-bg)*d, axis=-1)/np.sum(d*d),0,1)
    a[a < .12] = 0
    a[a > .94] = 1
    fg = np.clip((rgb-bg*(1-a[...,None]))/np.maximum(a[...,None],.001),0,255)
    rgba = np.dstack([fg,a*255]).round().astype('uint8')
    rgba[a == 0] = 0
    sprite = Image.fromarray(rgba)
    sprite.save(out / 'reference' / (name+'.png'))
    atlas.paste((0,0,0,0), (at[0],at[1],at[0]+sprite.width,at[1]+sprite.height))
    atlas.alpha_composite(sprite, at)
atlas.save(out / 'poster-chrome.png', optimize=True)
# The selected sleeve is fully visible: unwarp those original pixels to an
# upright card. This is a reference override; all 53 supplied files stay intact.
mask = Image.new('L', im.size)
ImageDraw.Draw(mask).polygon([(393,184),(713,184),(733,186),(730,213),
    (727,330),(724,460),(720,590),(718,679),(722,700),(703,706),
    (385,702),(370,698),(366,684),(372,213),(376,198),(383,190)], fill=255)
original = im.convert('RGBA')
original.putalpha(mask)
original.transform((720,1040), Image.Transform.QUAD,
    (372,184,366,700,722,706,733,186), Image.Resampling.BICUBIC).save(
        out / 'reference' / 'hud_armor.png')

(out / 'reference' / 'extraction.json').write_text(json.dumps({
    'source': source.name, 'sha256': hashlib.sha256(source.read_bytes()).hexdigest(),
    'method': 'Original RGB with two-ink alpha matting against fitted local background',
    'armor_sleeve_quad': [[372,184],[733,186],[722,706],[366,700]],
    'armor_icons': records}, indent=2)+'\n')
preview = Image.new('RGBA', (208, 48), (100,155,245,255))
for i in range(4):
    preview.alpha_composite(Image.open(out / 'reference' / f'armor-{i}.png'), (i*52, 4))
preview.resize((832,192)).save('/tmp/bob-extracted-icons.png')
print('Extracted four original HUD sprites into reserved chrome atlas tail')
